# Записи 1550001–1551000

[По модулям](README.md) · [Предыдущий том](symbols-1550.md) · [Следующий том](symbols-1552.md)

<a id="sym-1550001"></a>

## IStructDeserializerBackend::~IStructDeserializerBackend

Source/Runtime/Serialization/Public/IStructDeserializerBackend.h, строка 110 · prototype

```
IStructDeserializerBackend::~IStructDeserializerBackend()
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550002"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 52 · prototype

```
ENUM_CLASS_FLAGS(EStructSerializerBackendFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1550003"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 70 · prototype

```
ENUM_CLASS_FLAGS(EStructSerializerStateFlags)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1550004"></a>

## FStructSerializerState::FStructSerializerState

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 77 · prototype

```
FStructSerializerState::FStructSerializerState()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550005"></a>

## FStructSerializerState::FStructSerializerState

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 79 · function

```
FStructSerializerState::FStructSerializerState(void * InValuePtr,FProperty * InProperty,EStructSerializerStateFlags InFlags)
```

AST · строки 79–85

```
80 Инициализирует — : ValueData(InValuePtr) , ValueProperty(InProperty) , FieldType(InProperty->GetClass()) , StateFlags(InFlags)
84 Пустое тело функции.
```

<a id="sym-1550006"></a>

## IStructSerializerBackend::BeginArray

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 131 · prototype

```
void IStructSerializerBackend::BeginArray(const FStructSerializerState & State)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550007"></a>

## IStructSerializerBackend::BeginStructure

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 141 · prototype

```
void IStructSerializerBackend::BeginStructure(const FStructSerializerState & State)
```

Явное объявление · строки 141–141

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550008"></a>

## IStructSerializerBackend::EndArray

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 151 · prototype

```
void IStructSerializerBackend::EndArray(const FStructSerializerState & State)
```

Явное объявление · строки 151–151

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550009"></a>

## IStructSerializerBackend::EndStructure

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 161 · prototype

```
void IStructSerializerBackend::EndStructure(const FStructSerializerState & State)
```

Явное объявление · строки 161–161

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550010"></a>

## IStructSerializerBackend::WriteComment

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 169 · prototype

```
void IStructSerializerBackend::WriteComment(const FString & Comment)
```

Явное объявление · строки 169–169

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550011"></a>

## IStructSerializerBackend::WriteProperty

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 186 · prototype

```
void IStructSerializerBackend::WriteProperty(const FStructSerializerState & State,int32 ArrayIndex=0)
```

Явное объявление · строки 186–186

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550012"></a>

## IStructSerializerBackend::WritePODArray

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 200 · function

```
bool IStructSerializerBackend::WritePODArray(const FStructSerializerState & State)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 200–200

```
200 Возвращает false
```

<a id="sym-1550013"></a>

## IStructSerializerBackend::~IStructSerializerBackend

Source/Runtime/Serialization/Public/IStructSerializerBackend.h, строка 205 · prototype

```
IStructSerializerBackend::~IStructSerializerBackend()
```

Явное объявление · строки 205–205

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550014"></a>

## FStructDeserializerPolicies::FStructDeserializerPolicies

Source/Runtime/Serialization/Public/StructDeserializer.h, строка 59 · function

```
FStructDeserializerPolicies::FStructDeserializerPolicies()
```

AST · строки 59–63

```
60 Инициализирует — : MissingFields(EStructDeserializerErrorPolicies::Ignore) , MapPolicies(EStructDeserializerMapPolicies::KeyValuePair) , PropertyFilter()
63 Пустое тело функции.
```

<a id="sym-1550015"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Public/StructDeserializer.h, строка 88 · prototype

```
bool FStructDeserializer::Deserialize(void * OutStruct,UStruct & TypeInfo,IStructDeserializerBackend & Backend,const FStructDeserializerPolicies & Policies)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549831)

Комментарий исходника

```
Deserializes a data structure from an archive using the specified policy.

@param OutStruct A pointer to the data structure to deserialize into.
@param TypeInfo The data structure's type information.
@param Backend The de-serialization backend to use.
@param Policies The de-serialization policies to use.
@return true if deserialization was successful, false otherwise.
```

<a id="sym-1550016"></a>

## FStructDeserializer::DeserializeElement

Source/Runtime/Serialization/Public/StructDeserializer.h, строка 100 · prototype

```
bool FStructDeserializer::DeserializeElement(void * OutStruct,UStruct & TypeInfo,int32 ElementIndex,IStructDeserializerBackend & Backend,const FStructDeserializerPolicies & Policies)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549832)

Комментарий исходника

```
Deserializes a data structure element from an archive using the specified policy.

@param OutStruct A pointer to the data structure to deserialize into.
@param TypeInfo The data structure's type information.
@param ElementIndex The element index to deserialize in case of a container property.
@param Backend The de-serialization backend to use.
@param Policies The de-serialization policies to use.
@return true if deserialization was successful, false otherwise.
```

<a id="sym-1550017"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Public/StructDeserializer.h, строка 110 · function

```
bool FStructDeserializer::Deserialize(void * OutStruct,UStruct & TypeInfo,IStructDeserializerBackend & Backend)
```

AST · строки 110–113

```
112 Возвращает Deserialize(OutStruct, TypeInfo, Backend, FStructDeserializerPolicies())
```

<a id="sym-1550018"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Public/StructDeserializer.h, строка 125 · function

```
bool FStructDeserializer::Deserialize(StructType & OutStruct,IStructDeserializerBackend & Backend)
```

AST · строки 125–128

```
127 Возвращает Deserialize(&OutStruct, *StructType::StaticStruct(), Backend)
```

<a id="sym-1550019"></a>

## FStructDeserializer::Deserialize

Source/Runtime/Serialization/Public/StructDeserializer.h, строка 139 · function

```
bool FStructDeserializer::Deserialize(StructType & OutStruct,IStructDeserializerBackend & Backend,const FStructDeserializerPolicies & Policies)
```

AST · строки 139–142

```
141 Возвращает Deserialize(&OutStruct, *StructType::StaticStruct(), Backend, Policies)
```

<a id="sym-1550020"></a>

## FStructSerializerPolicies::FStructSerializerPolicies

Source/Runtime/Serialization/Public/StructSerializer.h, строка 75 · function

```
FStructSerializerPolicies::FStructSerializerPolicies()
```

AST · строки 75–80

```
76 Инициализирует — : NullValues(EStructSerializerNullValuePolicies::Serialize) , ReferenceLoops(EStructSerializerReferenceLoopPolicies::Ignore) , MapSerialization(EStructSerializerMapPolicies::KeyValuePair) , PropertyFilter()
80 Пустое тело функции.
```

<a id="sym-1550021"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Public/StructSerializer.h, строка 108 · prototype

```
void FStructSerializer::Serialize(const void * Struct,UStruct & TypeInfo,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549850)

Комментарий исходника

```
Serializes a given data structure of the specified type using the specified policy.

@param Struct The data structure to serialize.
@param TypeInfo The structure's type information.
@param Backend The serialization backend to use.
@param Policies The serialization policies to use.
@see Deserialize
```

<a id="sym-1550022"></a>

## FStructSerializer::SerializeElement

Source/Runtime/Serialization/Public/StructSerializer.h, строка 120 · prototype

```
void FStructSerializer::SerializeElement(const void * Address,FProperty * Property,int32 ElementIndex,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

[Разбор связанной реализации](symbols-1550.md#sym-1549851)

Комментарий исходника

```
Serializes a given element of a data structure of the specified type using the specified policy.

@param Address The address of the container of the property to serialize.
@param Property The property to serialize.
@param ElementIndex The index of the element to serialize if property is a container.
@param Backend The serialization backend to use.
@param Policies The serialization policies to use.
@see Deserialize
```

<a id="sym-1550023"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Public/StructSerializer.h, строка 131 · function

```
void FStructSerializer::Serialize(const void * Struct,UStruct & TypeInfo,IStructSerializerBackend & Backend)
```

AST · строки 131–134

```
133 Вызывает Serialize(Struct, TypeInfo, Backend, FStructSerializerPolicies())
```

<a id="sym-1550024"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Public/StructSerializer.h, строка 147 · function

```
void FStructSerializer::Serialize(const StructType & Struct,IStructSerializerBackend & Backend)
```

AST · строки 147–150

```
149 Вызывает Serialize(&Struct, *Struct.StaticStruct(), Backend, FStructSerializerPolicies())
```

<a id="sym-1550025"></a>

## FStructSerializer::Serialize

Source/Runtime/Serialization/Public/StructSerializer.h, строка 162 · function

```
void FStructSerializer::Serialize(const StructType & Struct,IStructSerializerBackend & Backend,const FStructSerializerPolicies & Policies)
```

AST · строки 162–165

```
164 Вызывает Serialize(&Struct, *Struct.StaticStruct(), Backend, Policies)
```

<a id="sym-1550026"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/SerializedRecorderInterface/Private/MovieSceneSectionSerialization.cpp, строка 24 · prototype

```
DEFINE_LOG_CATEGORY(MovieSceneSerialization)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1550027"></a>

## FSerializedRecorderInterfaceModule::StartupModule

Source/Runtime/SerializedRecorderInterface/Private/SerializedRecorderInterfaceModule.cpp, строка 16 · function

```
void FSerializedRecorderInterfaceModule::StartupModule()
```

AST · строки 16–19

```
17 Пустое тело функции.
```

<a id="sym-1550028"></a>

## FSerializedRecorderInterfaceModule::SupportsDynamicReloading

Source/Runtime/SerializedRecorderInterface/Private/SerializedRecorderInterfaceModule.cpp, строка 21 · function

```
bool FSerializedRecorderInterfaceModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 21–24

```
23 Возвращает false
```

<a id="sym-1550029"></a>

## IMPLEMENT_MODULE

Source/Runtime/SerializedRecorderInterface/Private/SerializedRecorderInterfaceModule.cpp, строка 30 · prototype

```
IMPLEMENT_MODULE(FSerializedRecorderInterfaceModule,SerializedRecorderInterface)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1550030"></a>

## ISerializedRecorder::~ISerializedRecorder

Source/Runtime/SerializedRecorderInterface/Public/ISerializedRecorder.h, строка 16 · prototype

```
ISerializedRecorder::~ISerializedRecorder()
```

Явное объявление · строки 16–16

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550031"></a>

## ISerializedRecorder::LoadRecordedSequencerFile

Source/Runtime/SerializedRecorderInterface/Public/ISerializedRecorder.h, строка 19 · prototype

```
bool ISerializedRecorder::LoadRecordedSequencerFile(UMovieSceneSequence * InMovieSceneSequence,UWorld * PlaybackContext,const FString & InFileName,TFunction<void ()> InCompletionCallback)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550032"></a>

## ISerializedRecorderInterfaceModule::Get

Source/Runtime/SerializedRecorderInterface/Public/ISerializedRecorderInterfaceModule.h, строка 14 · function

```
ISerializedRecorderInterfaceModule & ISerializedRecorderInterfaceModule::Get()
```

Границы Ctags · строки 14–22

```
16 Ветка препроцессора — #if PLATFORM_IOS
17   Объявляет — static ISerializedRecorderInterfaceModule& LiveLinkInterfaceModule = FModuleManager::LoadModuleChecked<ISerializedRecorderInterfaceModule>("LiveLinkInterface");
18   Возвращает LiveLinkInterfaceModule
19   Ветка препроцессора — #else
20     Возвращает FModuleManager::LoadModuleChecked<ISerializedRecorderInterfaceModule>("Interface")
```

<a id="sym-1550033"></a>

## ISerializedRecorderInterfaceModule::~ISerializedRecorderInterfaceModule

Source/Runtime/SerializedRecorderInterface/Public/ISerializedRecorderInterfaceModule.h, строка 27 · prototype

```
ISerializedRecorderInterfaceModule::~ISerializedRecorderInterfaceModule()
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550034"></a>

## FActorFileHeader::FActorFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneActorSerialization.h, строка 14 · function

```
FActorFileHeader::FActorFileHeader()
```

AST · строки 14–16

```
14 Инициализирует — : Version(cVersion)
15 Пустое тело функции.
```

<a id="sym-1550035"></a>

## FActorFileHeader::FActorFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneActorSerialization.h, строка 19 · function

```
FActorFileHeader::FActorFileHeader(const FString & InName,const FString & InLabel,const FName & InSerializedType,const FString & InClassName,bool SpawnedPost)
```

AST · строки 19–29

```
20 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , UObjectName(InName) , Label(InLabel) , bRecordToPossessable(false) , bWasSpawnedPostRecord(SpawnedPost) , ClassName(InClassName) , TemplateName("None")
28 Пустое тело функции.
```

<a id="sym-1550036"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneActorSerialization.h, строка 31 · function

```
FArchive & operator <<(FArchive & Ar,FActorFileHeader & Header)
```

Границы Ctags · строки 31–45

```
33 Операция — Ar << Header.Version
34 Операция — Ar << Header.SerializedType
35 Операция — Ar << Header.Guid
36 Операция — Ar << Header.UObjectName
37 Операция — Ar << Header.Label
38 Операция — Ar << Header.bRecordToPossessable
39 Операция — Ar << Header.bWasSpawnedPostRecord
40 Операция — Ar << Header.ClassName
41 Операция — Ar << Header.TemplateName
42 Операция — Ar << Header.FolderName
44 Возвращает Ar
```

<a id="sym-1550037"></a>

## FActorProperty::FActorProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneActorSerialization.h, строка 71 · prototype

```
FActorProperty::FActorProperty()
```

Явное объявление · строки 71–71

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550038"></a>

## FActorProperty::FActorProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneActorSerialization.h, строка 72 · function

```
FActorProperty::FActorProperty(const FString & InObjectName,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 72–77

```
72 Инициализирует — : UObjectName(InObjectName) , SerializedType(InSerializedType) , Guid(InGuid) , Type(EActoryPropertyType::OtherType)
77 Пустое тело функции.
```

<a id="sym-1550039"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneActorSerialization.h, строка 78 · function

```
FArchive & operator <<(FArchive & Ar,FActorProperty & Property)
```

Границы Ctags · строки 78–96

```
81 Операция — Ar << Property.SerializedType
82 Операция — Ar << Property.Guid
83 Операция — Ar << Property.UObjectName
84 Операция — Ar << Property.Type
85 Если (Property.Type == EActoryPropertyType::ComponentType)
87   Операция — Ar << Property.BindingName
88   Операция — Ar << Property.ClassName
90 Иначе
90   Если (Property.Type == EActoryPropertyType::PropertyType)
92     Операция — Ar << Property.PropertyName
95 Возвращает Ar
```

<a id="sym-1550040"></a>

## FAnimationFileHeader::FAnimationFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 14 · function

```
FAnimationFileHeader::FAnimationFileHeader()
```

AST · строки 14–16

```
14 Инициализирует — : Version(cVersion)
15 Пустое тело функции.
```

<a id="sym-1550041"></a>

## FAnimationFileHeader::FAnimationFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 19 · function

```
FAnimationFileHeader::FAnimationFileHeader(const FName & InSerializedType,FGuid & InGuid,float InIntervalTime)
```

AST · строки 19–24

```
20 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , Guid(InGuid) , IntervalTime(InIntervalTime)
24 Пустое тело функции.
```

<a id="sym-1550042"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 27 · function

```
FArchive & operator <<(FArchive & Ar,FAnimationFileHeader & Header)
```

Границы Ctags · строки 27–37

```
29 Операция — Ar << Header.Version
30 Операция — Ar << Header.SerializedType
31 Операция — Ar << Header.Guid
32 Операция — Ar << Header.ActorGuid
33 Операция — Ar << Header.IntervalTime
34 Операция — Ar << Header.StartTime
35 Операция — Ar << Header.AnimationTrackNames
36 Возвращает Ar
```

<a id="sym-1550043"></a>

## FAnimationFileHeader::AddNewRawTrack

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 39 · function

```
void FAnimationFileHeader::AddNewRawTrack(const FName & BoneTreeName)
```

Передаёт управление AnimationTrackNames.Add с аргументами BoneTreeName. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает AnimationTrackNames.Add(BoneTreeName)
```

<a id="sym-1550044"></a>

## FSerializedAnimationPerFrame::FSerializedAnimationPerFrame

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 56 · prototype

```
FSerializedAnimationPerFrame::FSerializedAnimationPerFrame()
```

Явное объявление · строки 56–56

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550045"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 58 · function

```
FArchive & operator <<(FArchive & Ar,FSerializedAnimationPerFrame & Animation)
```

Границы Ctags · строки 58–65

```
60 Операция — Ar << Animation.BoneIndex
61 Операция — Ar << Animation.PosKey
62 Операция — Ar << Animation.RotKey
63 Операция — Ar << Animation.ScaleKey
64 Возвращает Ar
```

<a id="sym-1550046"></a>

## FSerializedAnimation::FSerializedAnimation

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 76 · prototype

```
FSerializedAnimation::FSerializedAnimation()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550047"></a>

## FSerializedAnimation::AddTransform

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 78 · function

```
void FSerializedAnimation::AddTransform(int32 BoneIndex,const FTransform & InTransform)
```

AST · строки 78–86

```
80 Объявляет — FSerializedAnimationPerFrame Frame;
81 Записывает в Frame.BoneIndex значение BoneIndex
82 Записывает в Frame.PosKey значение InTransform.GetTranslation()
83 Записывает в Frame.RotKey значение InTransform.GetRotation()
84 Записывает в Frame.ScaleKey значение InTransform.GetScale3D()
85 Вызывает AnimationData.Emplace(Frame)
```

<a id="sym-1550048"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneAnimationSerialization.h, строка 88 · function

```
FArchive & operator <<(FArchive & Ar,FSerializedAnimation & Animation)
```

Границы Ctags · строки 88–92

```
90 Операция — Ar << Animation.AnimationData
91 Возвращает Ar
```

<a id="sym-1550049"></a>

## FLiveLinkManifestHeader::FLiveLinkManifestHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneLiveLinkSerialization.h, строка 21 · function

```
FLiveLinkManifestHeader::FLiveLinkManifestHeader()
```

AST · строки 21–23

```
21 Инициализирует — : Version(cVersion)
22 Пустое тело функции.
```

<a id="sym-1550050"></a>

## FLiveLinkManifestHeader::FLiveLinkManifestHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneLiveLinkSerialization.h, строка 26 · function

```
FLiveLinkManifestHeader::FLiveLinkManifestHeader(const FName & InSerializedType)
```

AST · строки 26–31

```
27 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , bIsManifest(true)
30 Пустое тело функции.
```

<a id="sym-1550051"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneLiveLinkSerialization.h, строка 33 · function

```
FArchive & operator <<(FArchive & Ar,FLiveLinkManifestHeader & Header)
```

Границы Ctags · строки 33–41

```
35 Операция — Ar << Header.Version
36 Операция — Ar << Header.SerializedType
37 Операция — Ar << Header.bIsManifest
38 Операция — Ar << Header.SubjectNames
40 Возвращает Ar
```

<a id="sym-1550052"></a>

## FLiveLinkFileHeader::FLiveLinkFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneLiveLinkSerialization.h, строка 55 · prototype

```
FLiveLinkFileHeader::FLiveLinkFileHeader()
```

Явное объявление · строки 55–55

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550053"></a>

## FLiveLinkFileHeader::FLiveLinkFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneLiveLinkSerialization.h, строка 57 · function

```
FLiveLinkFileHeader::FLiveLinkFileHeader(const FName & InSubjectName,double InSecondsDiff,TSubclassOf<ULiveLinkRole> InSubjectRole,const TSharedPtr<FLiveLinkStaticDataStruct> & InStaticData,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 57–64

```
58 Инициализирует — : bIsManifest(false) , SecondsDiff(InSecondsDiff) , SubjectName(InSubjectName) , SerializedType(InSerializedType) , Guid(InGuid)
63 Пустое тело функции.
```

<a id="sym-1550054"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneLiveLinkSerialization.h, строка 66 · function

```
FArchive & operator <<(FArchive & Ar,FLiveLinkFileHeader & Header)
```

Границы Ctags · строки 66–86

```
68 Вызывает Ar.UsingCustomVersion(FLiveLinkCustomVersion::GUID)
70 Операция — Ar << Header.SerializedType
71 Операция — Ar << Header.bIsManifest
72 Операция — Ar << Header.Guid
73 Операция — Ar << Header.SecondsDiff
74 Операция — Ar << Header.SubjectName
76 Если (Ar.IsLoading())
78   Если (Ar.CustomVer(FLiveLinkCustomVersion::GUID) < FLiveLinkCustomVersion::NewLiveLinkRoleSystem)
80     Операция — Ar << Header.CurveNames
81     Вызывает FLiveLinkRefSkeleton::StaticStruct()->SerializeItem(Ar, (void*)& Header.RefSkeleton, nullptr)
85 Возвращает Ar
```

<a id="sym-1550055"></a>

## FManifestFileHeader::FManifestFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneManifestSerialization.h, строка 14 · function

```
FManifestFileHeader::FManifestFileHeader()
```

AST · строки 14–16

```
14 Инициализирует — : Version(cVersion)
15 Пустое тело функции.
```

<a id="sym-1550056"></a>

## FManifestFileHeader::FManifestFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneManifestSerialization.h, строка 18 · function

```
FManifestFileHeader::FManifestFileHeader(const FString & InName,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 18–25

```
19 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , Guid(InGuid) , Name(InName)
24 Пустое тело функции.
```

<a id="sym-1550057"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneManifestSerialization.h, строка 27 · function

```
FArchive & operator <<(FArchive & Ar,FManifestFileHeader & Header)
```

Границы Ctags · строки 27–35

```
29 Операция — Ar << Header.Version
30 Операция — Ar << Header.SerializedType
31 Операция — Ar << Header.Guid
32 Операция — Ar << Header.Name
34 Возвращает Ar
```

<a id="sym-1550058"></a>

## FManifestProperty::FManifestProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneManifestSerialization.h, строка 47 · prototype

```
FManifestProperty::FManifestProperty()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550059"></a>

## FManifestProperty::FManifestProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneManifestSerialization.h, строка 48 · function

```
FManifestProperty::FManifestProperty(const FString & InObjectName,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 48–52

```
48 Инициализирует — : UObjectName(InObjectName) , SerializedType(InSerializedType) , Guid(InGuid)
52 Пустое тело функции.
```

<a id="sym-1550060"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneManifestSerialization.h, строка 53 · function

```
FArchive & operator <<(FArchive & Ar,FManifestProperty & Property)
```

Границы Ctags · строки 53–60

```
56 Операция — Ar << Property.SerializedType
57 Операция — Ar << Property.Guid
58 Операция — Ar << Property.UObjectName
59 Возвращает Ar
```

<a id="sym-1550061"></a>

## FPropertyFileHeader::FPropertyFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieScenePropertySerialization.h, строка 31 · function

```
FPropertyFileHeader::FPropertyFileHeader()
```

AST · строки 31–33

```
31 Инициализирует — : Version(cVersion)
32 Пустое тело функции.
```

<a id="sym-1550062"></a>

## FPropertyFileHeader::FPropertyFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieScenePropertySerialization.h, строка 36 · function

```
FPropertyFileHeader::FPropertyFileHeader(const FFrameRate & InFrameRate,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 36–43

```
37 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , Guid(InGuid) , TickResolution(InFrameRate)
42 Пустое тело функции.
```

<a id="sym-1550063"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieScenePropertySerialization.h, строка 45 · function

```
FArchive & operator <<(FArchive & Ar,FPropertyFileHeader & Header)
```

Границы Ctags · строки 45–57

```
47 Операция — Ar << Header.Version
48 Операция — Ar << Header.SerializedType
49 Операция — Ar << Header.Guid
50 Операция — Ar << Header.TickResolution.Numerator
51 Операция — Ar << Header.TickResolution.Denominator
52 Операция — Ar << Header.PropertyName
53 Операция — Ar << Header.PropertyType
54 Операция — Ar << Header.TrackDisplayName
56 Возвращает Ar
```

<a id="sym-1550064"></a>

## FPropertyFileHeader::SetProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieScenePropertySerialization.h, строка 59 · function

```
void FPropertyFileHeader::SetProperty(const FProperty * Property,const FName & InPropertyName)
```

AST · строки 59–120

```
61 Если (Property != nullptr)
63   Записывает в PropertyName значение InPropertyName
65   Ветка препроцессора — #if WITH_EDITOR
66     Записывает в TrackDisplayName значение *Property->GetDisplayNameText().ToString()
69   Если (Property->IsA<FBoolProperty>())
71     Записывает в PropertyType значение (ESerializedPropertyType::BoolType)
73   Иначе
73     Если (Property->IsA<FByteProperty>())
75       Записывает в PropertyType значение (ESerializedPropertyType::ByteType)
77     Иначе
77       Если (Property->IsA<FEnumProperty>())
79         Записывает в PropertyType значение (ESerializedPropertyType::EnumType)
81       Иначе
81         Если (Property->IsA<FFloatProperty>())
83           Записывает в PropertyType значение (ESerializedPropertyType::FloatType)
85         Иначе
85           Если (Property->IsA<FDoubleProperty>())
87             Записывает в PropertyType значение (ESerializedPropertyType::DoubleType)
89           Иначе
89             Если (const FStructProperty* StructProperty = CastField<const FStructProperty>(Property))
92               Если (StructProperty->Struct->GetFName() == NAME_Vector3f)
94                 Записывает в PropertyType значение (ESerializedPropertyType::Vector3fType)
96               Иначе
96                 Если (StructProperty->Struct->GetFName() == NAME_Vector3d || StructProperty->Struct->GetFName() == NAME_Vector )
100                   Записывает в PropertyType значение (ESerializedPropertyType::Vector3dType)
102                 Иначе
102                   Если (StructProperty->Struct->GetFName() == NAME_Color)
104                     Записывает в PropertyType значение (ESerializedPropertyType::ColorType)
106                   Иначе
106                     Если (StructProperty->Struct->GetFName() == NAME_LinearColor)
108                       Записывает в PropertyType значение (ESerializedPropertyType::LinearColorType)
111             Иначе
111               Если (Property->IsA<FIntProperty>())
113                 Записывает в PropertyType значение (ESerializedPropertyType::IntegerType)
115               Иначе
115                 Если (Property->IsA<FStrProperty>())
117                   Записывает в PropertyType значение (ESerializedPropertyType::StringType)
```

<a id="sym-1550065"></a>

## FSerializedProperty::FSerializedProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieScenePropertySerialization.h, строка 137 · prototype

```
FSerializedProperty::FSerializedProperty()
```

Явное объявление · строки 137–137

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550066"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieScenePropertySerialization.h, строка 139 · function

```
FArchive & operator <<(FArchive & Ar,FSerializedProperty & Property)
```

Границы Ctags · строки 139–144

```
141 Операция — Ar << Property.Time
142 Операция — Ar << Property.Value
143 Возвращает Ar
```

<a id="sym-1550067"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 48 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(MovieSceneSerialization,Verbose,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-1550068"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 63 · function

```
FArchive & operator <<(FArchive & Ar,TMovieSceneSerializedFrame & InFrame)
```

Границы Ctags · строки 63–68

```
65 Операция — Ar << InFrame.FrameId
66 Операция — Ar << InFrame.Frame
67 Возвращает Ar
```

<a id="sym-1550069"></a>

## FMovieSceneSerializedFrameHeader::FMovieSceneSerializedFrameHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 75 · function

```
FMovieSceneSerializedFrameHeader::FMovieSceneSerializedFrameHeader()
```

AST · строки 75–79

```
76 Инициализирует — : NextFrameOffset(MovieSceneSerializationNamespace::InvalidOffset) , PrevFrameOffset(MovieSceneSerializationNamespace::InvalidOffset) , FrameId(0)
79 Пустое тело функции.
```

<a id="sym-1550070"></a>

## FMovieSceneSerializedFrameHeader::FMovieSceneSerializedFrameHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 81 · function

```
FMovieSceneSerializedFrameHeader::FMovieSceneSerializedFrameHeader(int64 InNextFrameOffset,int64 InPrevFrameOffset,uint64 InFrameId)
```

AST · строки 81–85

```
82 Инициализирует — : NextFrameOffset(InNextFrameOffset) , PrevFrameOffset(InPrevFrameOffset) , FrameId(InFrameId)
85 Пустое тело функции.
```

<a id="sym-1550071"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 97 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneSerializedFrameHeader & Header)
```

Границы Ctags · строки 97–104

```
99 Операция — Ar << Header.NextFrameOffset
100 Операция — Ar << Header.PrevFrameOffset
101 Операция — Ar << Header.FrameId
103 Возвращает Ar
```

<a id="sym-1550072"></a>

## FMovieSceneArchiveFileReader::FMovieSceneArchiveFileReader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 110 · function

```
FMovieSceneArchiveFileReader::FMovieSceneArchiveFileReader(IFileHandle * InHandle,const TCHAR * InFilename)
```

AST · строки 110–112

```
111 Инициализирует — : FArchiveFileReaderGeneric(InHandle, InFilename, InHandle->Size())
112 Пустое тело функции.
```

<a id="sym-1550073"></a>

## FMovieSceneArchiveFileReader::BeginArchiving

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 114 · function

```
void FMovieSceneArchiveFileReader::BeginArchiving()
```

AST · строки 114–120

```
116 Записывает в Size значение Handle->Size()
117 Записывает в Pos значение Handle->Tell()
118 Записывает в BufferBase значение 0
119 Вызывает BufferArray.Reset()
```

<a id="sym-1550074"></a>

## FMovieSceneArchiveFileReader::CloseLowLevel

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 123 · function

```
void FMovieSceneArchiveFileReader::CloseLowLevel()
```

AST · строки 123–127

```
126 Операция — (void)Handle.Release()
```

<a id="sym-1550075"></a>

## FMovieSceneArchiveFileWriter::FMovieSceneArchiveFileWriter

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 133 · function

```
FMovieSceneArchiveFileWriter::FMovieSceneArchiveFileWriter(IFileHandle * InHandle,const TCHAR * InFilename)
```

AST · строки 133–135

```
134 Инициализирует — : FArchiveFileWriterGeneric(InHandle, InFilename, InHandle->Tell())
135 Пустое тело функции.
```

<a id="sym-1550076"></a>

## FMovieSceneArchiveFileWriter::BeginArchiving

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 137 · function

```
void FMovieSceneArchiveFileWriter::BeginArchiving()
```

AST · строки 137–141

```
139 Записывает в Pos значение Handle->Tell()
140 Вызывает BufferArray.Reset()
```

<a id="sym-1550077"></a>

## FMovieSceneArchiveFileWriter::CloseLowLevel

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 144 · function

```
bool FMovieSceneArchiveFileWriter::CloseLowLevel()
```

AST · строки 144–149

```
147 Операция — (void)Handle.Release()
148 Возвращает true
```

<a id="sym-1550078"></a>

## FMovieSceneSessionInfo::FMovieSceneSessionInfo

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 158 · function

```
FMovieSceneSessionInfo::FMovieSceneSessionInfo()
```

AST · строки 158–160

```
159 Инициализирует — : BuildVersion(0)
160 Пустое тело функции.
```

<a id="sym-1550079"></a>

## FMovieSceneSessionInfo::FMovieSceneSessionInfo

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 162 · function

```
FMovieSceneSessionInfo::FMovieSceneSessionInfo(const FGuid & InInstanceId,FDateTime InTimeStamp,int32 InBuildVersion,const FString & InDeviceName,const FString & InPlatformName,const FString & InInstanceName,const FString & InBuildDate)
```

AST · строки 162–170

```
163 Инициализирует — : InstanceId(InInstanceId) , TimeStamp(InTimeStamp) , BuildVersion(InBuildVersion) , DeviceName(InDeviceName) , PlatformName(InPlatformName) , InstanceName(InInstanceName) , BuildDate(InBuildDate)
170 Пустое тело функции.
```

<a id="sym-1550080"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 193 · function

```
FArchive & operator <<(FArchive & Ar,FMovieSceneSessionInfo & InOutSessionInfo)
```

Границы Ctags · строки 193–204

```
195 Операция — Ar << InOutSessionInfo.InstanceId
196 Операция — Ar << InOutSessionInfo.TimeStamp
197 Операция — Ar << InOutSessionInfo.BuildVersion
198 Операция — Ar << InOutSessionInfo.DeviceName
199 Операция — Ar << InOutSessionInfo.PlatformName
200 Операция — Ar << InOutSessionInfo.InstanceName
201 Операция — Ar << InOutSessionInfo.BuildDate
203 Возвращает Ar
```

<a id="sym-1550081"></a>

## FMovieSceneSerializerContext::FMovieSceneSerializerContext

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 215 · function

```
FMovieSceneSerializerContext::FMovieSceneSerializerContext(IFileHandle * InHandle,const FString & InFilename)
```

AST · строки 215–225

```
216 Инициализирует — : Filename(InFilename) , Handle(InHandle) , ArReaderInner(InHandle, *Filename) , ArWriterInner(InHandle, *Filename) , ArReader(ArReaderInner) , ArWriter(ArWriterInner) , LastFrameWritePos(MovieSceneSerializationNamespace::InvalidOffset) , MinFrameId(0xffffffffffffffff) , MaxFrameId(0)
225 Пустое тело функции.
```

<a id="sym-1550082"></a>

## FMovieSceneSerializerContext::~FMovieSceneSerializerContext

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 227 · prototype

```
FMovieSceneSerializerContext::~FMovieSceneSerializerContext()
```

Явное объявление · строки 227–227

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550083"></a>

## FMovieSceneSerializerContext::Close

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 229 · function

```
void FMovieSceneSerializerContext::Close()
```

AST · строки 229–235

```
231 Вызывает ArReader.Close()
232 Вызывает ArWriter.Close()
233 Операция — delete Handle
234 Записывает в Handle значение nullptr
```

<a id="sym-1550084"></a>

## FTempCustomVersion::FTempCustomVersion

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 286 · function

```
FTempCustomVersion::FTempCustomVersion()
```

AST · строки 286–286

```
286 Пустое тело функции.
```

<a id="sym-1550085"></a>

## FContextAndCommands::FContextAndCommands

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 293 · function

```
FContextAndCommands::FContextAndCommands(IFileHandle * InHandle,const FString & InFilename)
```

AST · строки 293–297

```
294 Инициализирует — : Context(InHandle, InFilename)
295 Пустое тело функции.
```

<a id="sym-1550086"></a>

## FContextAndCommands::~FContextAndCommands

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 298 · function

```
FContextAndCommands::~FContextAndCommands()
```

AST · строки 298–314

```
300 Цикл с условием — while (FSerializerCommand* Command = ReadCommands.Pop())
302   Операция — delete Command
305 Цикл с условием — while (FSerializerCommand* Command = WriteCommands.Pop())
307   Операция — delete Command
310 Цикл с условием — while (FSerializerCommand* Command = FreeCommands.Pop())
312   Операция — delete Command
```

<a id="sym-1550087"></a>

## FContextAndCommands::Close

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 329 · function

```
void FContextAndCommands::Close()
```

Передаёт управление Context.Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 329–332

```
331 Вызывает Context.Close()
```

<a id="sym-1550088"></a>

## FContextAndCommands::Run

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 334 · function

```
void FContextAndCommands::Run()
```

AST · строки 334–374

```
337 Объявляет — TArray<FSerializerCommand*> LocalReadCommands;
338 Вызывает ReadCommands.PopAll(LocalReadCommands)
340 Объявляет — TArray<FSerializerCommand*> LocalWriteCommands;
341 Вызывает WriteCommands.PopAll(LocalWriteCommands)
343 Если (LocalReadCommands.Num() > 0)
345   Вызывает Context.ArReaderInner.BeginArchiving()
347   Перебор — for (FSerializerCommand* Command : LocalReadCommands)
349     Если (Command != nullptr)
351       Вызывает (*Command)(Context)
352       Вызывает FreeCommands.Push(Command)
356   Вызывает Context.ArReader.Flush()
359 Если (LocalWriteCommands.Num() > 0)
361   Вызывает Context.ArWriterInner.BeginArchiving()
363   Перебор — for (FSerializerCommand* Command : LocalWriteCommands)
365     Если (Command != nullptr)
367       Вызывает (*Command)(Context)
368       Вызывает FreeCommands.Push(Command)
372   Вызывает Context.ArWriter.Flush()
```

<a id="sym-1550089"></a>

## FContextAndCommands::CheckHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 377 · function

```
bool FContextAndCommands::CheckHeader(bool bInFileExisted,TArray<FMovieSceneSessionInfo> & SessionInfos,HeaderData & InOutHeader,int64 & ReadHeaderPos,FText & OutFailReason)
```

AST · строки 377–434

```
380 Вызывает Context.ArReader.UsingCustomVersion(FTempCustomVersion::GUID)
381 Вызывает Context.ArWriter.UsingCustomVersion(FTempCustomVersion::GUID)
383 Если (bInFileExisted)
386   Объявляет — int32 ArchiveVer = INT_MAX;
387   Операция — Context.ArReader << ArchiveVer
389   Если (ArchiveVer > FTempCustomVersion::LatestVersion)
391     Записывает в OutFailReason значение FText::Format(NSLOCTEXT("MovieSceneSerializer", "FileOpenFailedIncorrectVersion", "Cannot open file.\nFile version: {0}.\nMax supported version: {1}."), FText::AsNumber(ArchiveVer), FText::AsNumber((int32)FTempCustomVersion::LatestVersion))
392     Вызывает UE_LOGF(MovieSceneSerialization, Error, "Cannot open Movie Scene Serialization cache %ls. File version: %d. Max supported version: %d", *Context.Filename, ArchiveVer, FTempCustomVersion::LatestVersion)
393     Вызывает Context.Close()
394     Возвращает false
398   Объявляет — int32 NumSessions = SessionInfos.Num();
399   Операция — Context.ArReader << NumSessions
401   Если (Context.ArReader.IsLoading())
403     Вызывает SessionInfos.SetNum(NumSessions)
406   Цикл — for (int32 SessionIndex = 0; SessionIndex < NumSessions; ++SessionIndex)
408     Операция — Context.ArReader << SessionInfos[SessionIndex]
411   Операция — Context.ArReader << InOutHeader
413   Вызывает Context.ArReader.Flush()
415 Иначе
417   Объявляет — int32 ArchiveVer = Context.ArWriter.CustomVer(FTempCustomVersion::GUID);
418   Операция — Context.ArWriter << ArchiveVer
421   Объявляет — int32 NumSessions = SessionInfos.Num();
422   Операция — Context.ArWriter << NumSessions
423   Цикл — for (int32 SessionIndex = 0; SessionIndex < NumSessions; ++SessionIndex)
425     Операция — Context.ArWriter << SessionInfos[SessionIndex]
428   Операция — Context.ArWriter << InOutHeader
429   Вызывает Context.ArWriter.Flush()
431 Записывает в ReadHeaderPos значение Context.ArReader.Tell()
433 Возвращает true
```

<a id="sym-1550090"></a>

## FContextAndCommands::GetFreeCommand

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 442 · function

```
FSerializerCommand * FContextAndCommands::GetFreeCommand(ArgsType &&...Args)
```

Границы Ctags · строки 442–455

```
444 Объявляет — FSerializerCommand* Command = FreeCommands.Pop();
445 Если (Command == nullptr)
447   Записывает в Command значение new FSerializerCommand(Forward<ArgsType>(Args)...)
449 Иначе
451   Записывает в *Command значение FSerializerCommand(Forward<ArgsType>(Args)...)
454 Возвращает Command
```

<a id="sym-1550091"></a>

## FContextAndCommands::AddReadCommand

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 458 · function

```
void FContextAndCommands::AddReadCommand(ArgsType &&...Args)
```

AST · строки 458–461

```
460 Вызывает ReadCommands.Push(GetFreeCommand(Forward<ArgsType>(Args)...))
```

<a id="sym-1550092"></a>

## FContextAndCommands::AddWriteCommand

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 464 · function

```
void FContextAndCommands::AddWriteCommand(ArgsType &&...Args)
```

AST · строки 464–467

```
466 Вызывает WriteCommands.Push(GetFreeCommand(Forward<ArgsType>(Args)...))
```

<a id="sym-1550093"></a>

## FMovieSceneSerializerRunnable::FMovieSceneSerializerRunnable

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 475 · function

```
FMovieSceneSerializerRunnable::FMovieSceneSerializerRunnable()
```

AST · строки 475–477

```
476 Инициализирует — : bRunning(true), bStopping(false)
477 Пустое тело функции.
```

<a id="sym-1550094"></a>

## FMovieSceneSerializerRunnable::~FMovieSceneSerializerRunnable

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 479 · function

```
FMovieSceneSerializerRunnable::~FMovieSceneSerializerRunnable()
```

Передаёт управление check с аргументами !bRunning. Сам вызов записан как отдельная инструкция.

AST · строки 479–484

```
481 Вызывает check(!bRunning)
```

<a id="sym-1550095"></a>

## FMovieSceneSerializerRunnable::AddContext

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 486 · function

```
void FMovieSceneSerializerRunnable::AddContext(const FGuid & InGuid,IFileHandle * InHandle,const FString & InFileName)
```

AST · строки 486–491

```
488 Объявляет — FScopeLock Lock(&ContextMapCriticalSection);
489 Объявляет — TSharedPtr<FContextAndCommands<HeaderData, FrameData>> Context = MakeShared<FContextAndCommands<HeaderData, FrameData>>(InHandle, InFileName);
490 Вызывает ContextMap.Add(InGuid, Context)
```

<a id="sym-1550096"></a>

## FMovieSceneSerializerRunnable::Run

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 494 · function

```
uint32 FMovieSceneSerializerRunnable::Run()
```

AST · строки 494–517

```
496 Цикл с условием — while (bRunning)
499   Объявляет — FScopeLock Lock(&ContextMapCriticalSection);
501   Перебор — for (auto& Entry : ContextMap)
503     Объявляет — TSharedPtr <FContextAndCommands<HeaderData, FrameData>> & Context = Entry.Value;
504     Вызывает Context->Run()
508   Если (bStopping)
510     Записывает в bRunning значение false
512   Вызывает FPlatformProcess::Sleep(MovieSceneSerializationNamespace::SerializerSleepTime)
515 Вызывает CloseContexts()
516 Возвращает 0
```

<a id="sym-1550097"></a>

## FMovieSceneSerializerRunnable::Stop

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 519 · function

```
void FMovieSceneSerializerRunnable::Stop()
```

Выполняет присваивание bStopping из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 519–523

```
521 Записывает в bStopping значение true
```

<a id="sym-1550098"></a>

## FMovieSceneSerializerRunnable::CheckHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 525 · function

```
bool FMovieSceneSerializerRunnable::CheckHeader(const FGuid & InGuid,bool bInFileExisted,TArray<FMovieSceneSessionInfo> & SessionInfos,HeaderData & InOutHeader,int64 & ReadHeaderPos,FText & OutFailReason)
```

AST · строки 525–535

```
527 Объявляет — FScopeLock Lock(&ContextMapCriticalSection);
528 Объявляет — TSharedPtr<FContextAndCommands<HeaderData, FrameData >>* Context = ContextMap.Find(InGuid);
529 Если (Context)
531   Возвращает (*Context)->CheckHeader(bInFileExisted, SessionInfos, InOutHeader, ReadHeaderPos, OutFailReason)
534 Возвращает false
```

<a id="sym-1550099"></a>

## FMovieSceneSerializerRunnable::GetContext

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 537 · function

```
FContextAndCommands<HeaderData,FrameData> & FMovieSceneSerializerRunnable::GetContext(const FGuid & InGuid)
```

Границы Ctags · строки 537–542

```
539 Объявляет — FScopeLock Lock(&ContextMapCriticalSection);
540 Объявляет — TSharedPtr<FContextAndCommands<HeaderData, FrameData >>* Context = ContextMap.Find(InGuid);
541 Возвращает *(Context->Get())
```

<a id="sym-1550100"></a>

## FMovieSceneSerializerRunnable::Close

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 544 · function

```
void FMovieSceneSerializerRunnable::Close(const FGuid & InGuid)
```

AST · строки 544–553

```
546 Объявляет — FScopeLock Lock(&ContextMapCriticalSection);
547 Объявляет — TSharedPtr<FContextAndCommands<HeaderData, FrameData >>* Context = ContextMap.Find(InGuid);
548 Если (Context)
550   Вызывает (*Context)->Close()
551   Вызывает ContextMap.Remove(InGuid)
```

<a id="sym-1550101"></a>

## FMovieSceneSerializerRunnable::CloseContexts

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 555 · function

```
void FMovieSceneSerializerRunnable::CloseContexts()
```

AST · строки 555–566

```
557 Объявляет — FScopeLock Lock(&ContextMapCriticalSection);
559 Перебор — for (auto& Entry : ContextMap)
561   Объявляет — TSharedPtr <FContextAndCommands<HeaderData, FrameData>> & Context = Entry.Value;
562   Вызывает Context->Close()
564 Вызывает ContextMap.Empty()
```

<a id="sym-1550102"></a>

## TMovieSceneSerializer::TMovieSceneSerializer

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 591 · prototype

```
TMovieSceneSerializer::TMovieSceneSerializer()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550121)

<a id="sym-1550103"></a>

## TMovieSceneSerializer::DoesFileExist

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 594 · prototype

```
bool TMovieSceneSerializer::DoesFileExist(const FString & InFileName)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550124)

Комментарий исходника

```
Get whether file exists
```

<a id="sym-1550104"></a>

## TMovieSceneSerializer::GetLocalCaptureDir

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 597 · prototype

```
FString TMovieSceneSerializer::GetLocalCaptureDir()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550122)

Комментарий исходника

```
Get the local capture directory
```

<a id="sym-1550105"></a>

## TMovieSceneSerializer::SetLocalCaptureDir

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 600 · prototype

```
void TMovieSceneSerializer::SetLocalCaptureDir(const FString & PathIn)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550123)

Комментарий исходника

```
Set the local capture directory
```

<a id="sym-1550106"></a>

## TMovieSceneSerializer::OpenForWrite

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 606 · prototype

```
bool TMovieSceneSerializer::OpenForWrite(const FString & InFilename,HeaderData & Header,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550125)

Комментарий исходника

```
Open the serializer for writing
@return false if the operation was not successful with regards to opening the file, if we have saving turned off it will still return true.
```

<a id="sym-1550107"></a>

## TMovieSceneSerializer::OpenForRead

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 612 · prototype

```
bool TMovieSceneSerializer::OpenForRead(const FString & InFileName,HeaderData & OutHeader,FText & OutFailReason)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550126)

<a id="sym-1550108"></a>

## TMovieSceneSerializer::Close

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 615 · prototype

```
void TMovieSceneSerializer::Close()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550128)

Комментарий исходника

```
Close the serializer, flushes any commands and shuts down threads
```

<a id="sym-1550109"></a>

## TMovieSceneSerializer::IsOpen

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 618 · prototype

```
bool TMovieSceneSerializer::IsOpen() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550129)

Комментарий исходника

```
Check whether this serializer is currently open
```

<a id="sym-1550110"></a>

## TMovieSceneSerializer::WriteFrameData

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 621 · prototype

```
void TMovieSceneSerializer::WriteFrameData(uint64 InFrameId,const FrameData & InFrame)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550138)

Комментарий исходника

```
Write one frame data out to disk
```

<a id="sym-1550111"></a>

## TMovieSceneSerializer::WriteFrameData

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 624 · prototype

```
void TMovieSceneSerializer::WriteFrameData(uint64 InFrameId,const TArray<FrameData> & InFrames)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550140)

Комментарий исходника

```
Write array of frame data out to disk
```

<a id="sym-1550112"></a>

## TMovieSceneSerializer::ReadFramesAtFrameRange

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 627 · prototype

```
void TMovieSceneSerializer::ReadFramesAtFrameRange(uint64 InStartFrameId,uint64 InEndFrameId,TFunction<void ()> InCompletionCallback)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550133)

Комментарий исходника

```
Read a frame range. Completion callback will be called on the game thread.
```

<a id="sym-1550113"></a>

## TMovieSceneSerializer::GetDataRanges

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 630 · prototype

```
void TMovieSceneSerializer::GetDataRanges(TFunction<void (uint64,uint64)> InCompletionCallback)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550130)

Комментарий исходника

```
Query the range of data in the file. Completion callback will be called on the game thread.
```

<a id="sym-1550114"></a>

## TMovieSceneSerializer::GetNumSessions

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 633 · function

```
int32 TMovieSceneSerializer::GetNumSessions()
```

Возвращает результат SessionInfos.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 633–633

```
633 Возвращает SessionInfos.Num()
```

<a id="sym-1550115"></a>

## TMovieSceneSerializer::GetSessionId

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 636 · function

```
FGuid TMovieSceneSerializer::GetSessionId(int32 InSessionIndex) const
```

AST · строки 636–636

```
636 Возвращает SessionInfos[InSessionIndex].InstanceId
```

<a id="sym-1550116"></a>

## TMovieSceneSerializer::GetBuildVersion

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 639 · function

```
int32 TMovieSceneSerializer::GetBuildVersion(int32 InSessionIndex) const
```

AST · строки 639–639

```
639 Возвращает SessionInfos[InSessionIndex].BuildVersion
```

<a id="sym-1550117"></a>

## TMovieSceneSerializer::GetDeviceName

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 642 · function

```
FString TMovieSceneSerializer::GetDeviceName(int32 InSessionIndex) const
```

AST · строки 642–642

```
642 Возвращает SessionInfos[InSessionIndex].DeviceName
```

<a id="sym-1550118"></a>

## TMovieSceneSerializer::GetPlatformName

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 645 · function

```
FString TMovieSceneSerializer::GetPlatformName(int32 InSessionIndex) const
```

AST · строки 645–645

```
645 Возвращает SessionInfos[InSessionIndex].PlatformName
```

<a id="sym-1550119"></a>

## TMovieSceneSerializer::GetInstanceName

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 648 · function

```
FString TMovieSceneSerializer::GetInstanceName(int32 InSessionIndex) const
```

AST · строки 648–648

```
648 Возвращает SessionInfos[InSessionIndex].InstanceName
```

<a id="sym-1550120"></a>

## TMovieSceneSerializer::GetBuildDate

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 651 · function

```
FString TMovieSceneSerializer::GetBuildDate(int32 InSessionIndex) const
```

AST · строки 651–651

```
651 Возвращает SessionInfos[InSessionIndex].BuildDate
```

<a id="sym-1550121"></a>

## TMovieSceneSerializer::TMovieSceneSerializer

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 680 · function

```
TMovieSceneSerializer::TMovieSceneSerializer()
```

AST · строки 680–686

```
681 Инициализирует — : FramesWritten(0) , LocalCaptureDir(FPaths::ProjectSavedDir()) , Guid(FGuid::NewGuid())
684 Пустое тело функции.
```

<a id="sym-1550122"></a>

## TMovieSceneSerializer::GetLocalCaptureDir

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 688 · function

```
FString TMovieSceneSerializer::GetLocalCaptureDir()
```

AST · строки 688–691

```
690 Возвращает LocalCaptureDir
```

<a id="sym-1550123"></a>

## TMovieSceneSerializer::SetLocalCaptureDir

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 693 · function

```
void TMovieSceneSerializer::SetLocalCaptureDir(const FString & PathIn)
```

Выполняет присваивание LocalCaptureDir из PathIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 693–696

```
695 Записывает в LocalCaptureDir значение PathIn
```

<a id="sym-1550124"></a>

## TMovieSceneSerializer::DoesFileExist

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 698 · function

```
bool TMovieSceneSerializer::DoesFileExist(const FString & AbsoluteFilePath)
```

AST · строки 698–702

```
701 Возвращает IFileManager::Get().FileExists(*AbsoluteFilePath)
```

<a id="sym-1550125"></a>

## TMovieSceneSerializer::OpenForWrite

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 705 · function

```
bool TMovieSceneSerializer::OpenForWrite(const FString & InFilename,HeaderData & Header,FText & OutFailReason)
```

AST · строки 705–771

```
707 Если (MovieSceneSerializationNamespace::bAutoSerialize)
710   Объявляет — FString SaveDirectory = GetLocalCaptureDir();
711   Объявляет — FString AbsoluteFilePath = SaveDirectory + "/" + InFilename;
712   Записывает в FramesWritten значение 0
714   Объявляет — IFileHandle* Handle = FPlatformFileManager::Get().GetPlatformFile().OpenWrite(*AbsoluteFilePath, false, true);
715   Если (Handle != nullptr)
717     Вызывает UE_LOGF(MovieSceneSerialization, Display, "Opened Data cache: %ls", *AbsoluteFilePath)
720     Если (!Runnable)
722       Записывает в Runnable значение new FMovieSceneSerializerRunnable<HeaderData, FrameData>()
724     Вызывает Runnable->AddContext(Guid, Handle, AbsoluteFilePath)
725     Записывает в Runnable->bOpenForRead значение true
726     Записывает в Runnable->bOpenForWrite значение true
727     Объявляет — FMovieSceneSessionInfo SessionInfo(FApp::GetInstanceId(), FDateTime::UtcNow(), FNetworkVersion::GetNetworkCompatibleChangelist(), FPlatformProcess::ComputerName(), FPlatformProperties::PlatformName(), FApp::GetInstanceName(), FApp::GetBuildDate());
729     Вызывает SessionInfos.Emplace(SessionInfo)
730     Объявляет — int64 ReadHeaderPos;
732     Если (Runnable->CheckHeader(Guid, false, SessionInfos, Header, ReadHeaderPos, OutFailReason))
735       Если (!Thread)
737         Объявляет — FString ThreadName = (Header.SerializedType.ToString());
738         Записывает в Thread значение FRunnableThread::Create(Runnable, *ThreadName)
739         Вызывает UE_LOGF(MovieSceneSerialization, Display, "Created Thread For Type: %ls", *ThreadName)
742       Возвращает true
744     Иначе
746       Вызывает Runnable->Close(Guid)
752       Возвращает false
755   Иначе
757     Записывает в OutFailReason значение NSLOCTEXT("MovieSceneSerializer", "FileOpenFailedToCreateArchive", "Cannot open file.\nFailed to create archive.")
759     Вызывает UE_LOGF(MovieSceneSerialization, Error, "Cannot open Movie Scene Serialization cache %ls. Failed to create archive.", *InFilename)
760     Возвращает false
763 Иначе
765   Если (Runnable)
767     Записывает в Runnable->bOpenForWrite значение false
769   Возвращает true
```

<a id="sym-1550126"></a>

## TMovieSceneSerializer::OpenForRead

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 774 · function

```
bool TMovieSceneSerializer::OpenForRead(const FString & AbsoluteFilePath,HeaderData & OutHeader,FText & OutFailReason)
```

AST · строки 774–861

```
777 Объявляет — const bool bFileExists = IFileManager::Get().FileExists(*AbsoluteFilePath);
780 Объявляет — IFileHandle* Handle = bFileExists ? FPlatformFileManager::Get().GetPlatformFile().OpenRead(*AbsoluteFilePath) : nullptr;
781 Если (Handle != nullptr)
783   Вызывает UE_LOGF(MovieSceneSerialization, Display, "Opened Movie Scene Serialization cache: %ls", *AbsoluteFilePath)
786   Если (!Runnable)
788     Записывает в Runnable значение new FMovieSceneSerializerRunnable<HeaderData, FrameData>()
790   Вызывает Runnable->AddContext(Guid, Handle, AbsoluteFilePath)
792   Записывает в Runnable->bOpenForRead значение true
793   Записывает в Runnable->bOpenForWrite значение false
794   Объявляет — int64 ReadHeaderPos;
796   Если (Runnable->CheckHeader(Guid,bFileExists, SessionInfos, OutHeader, ReadHeaderPos,OutFailReason))
798     Объявляет — HeaderData Header = OutHeader;
801     Если (!Thread)
803       Объявляет — FString ThreadName = (Header.SerializedType.ToString());
804       Записывает в Thread значение FRunnableThread::Create(Runnable, *ThreadName)
805       Вызывает UE_LOGF(MovieSceneSerialization, Display, "Created Thread For Type: %ls", *ThreadName)
809     Объявляет — FContextAndCommands<HeaderData,FrameData>& Context = Runnable->GetContext(Guid);
810     Вызывает Context.AddReadCommand([ReadHeaderPos](FMovieSceneSerializerContext& InContext) { InContext.FrameIdToFrameOffset.Reset(); InContext.MinFrameId = 0xffffffffffffffff; InContext.MaxFrameId = 0; InContext.ArReader.Seek(ReadHeaderPos); while (true) { int64 FrameHeaderPos = InContext.ArReader.Tell(); FMovieSceneSerializedFrameHeader Header; InContext.ArReader << Header; InContext.FrameIdToFrameOffset.Emplace(Header.FrameId, FrameHeaderPos); InContext.MinFrameId = FMath::Min(InContext.MinFrameId, Header.FrameId); InContext.MaxFrameId = FMath::Max(InContext.MaxFrameId, Header.FrameId); if (Header.NextFrameOffset != MovieSceneSerializationNamespace::InvalidOffset && Header.NextFrameOffset < InContext.ArReader.TotalSize()) { InContext.ArReader.Seek(Header.NextFrameOffset); } else { break; } } InContext.ArReader.Seek(ReadHeaderPos); })
842     Возвращает true
844   Иначе
851     Возвращает false
854 Иначе
856   Записывает в OutFailReason значение NSLOCTEXT("MovieSceneSerializer", "FileOpenFailedToCreateArchive", "Cannot open file.\nFailed to create archive.")
858   Вызывает UE_LOGF(MovieSceneSerialization, Error, "Cannot open Movie Scene Serialization cache %ls. Failed to create archive.", *AbsoluteFilePath)
859   Возвращает false
```

<a id="sym-1550127"></a>

## TMovieSceneSerializer::OpenForRead::__anon340f4d7b0102

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 811 · function

```
TMovieSceneSerializer::OpenForRead::__anon340f4d7b0102(FMovieSceneSerializerContext& InContext)
```

Лямбда AST · строки 811–840

```
810 Захват лямбды — [ReadHeaderPos]
812 Вызывает InContext.FrameIdToFrameOffset.Reset()
813 Записывает в InContext.MinFrameId значение 0xffffffffffffffff
814 Записывает в InContext.MaxFrameId значение 0
816 Вызывает InContext.ArReader.Seek(ReadHeaderPos)
818 Цикл с условием — while (true)
820   Объявляет — int64 FrameHeaderPos = InContext.ArReader.Tell();
822   Объявляет — FMovieSceneSerializedFrameHeader Header;
823   Операция — InContext.ArReader << Header
825   Вызывает InContext.FrameIdToFrameOffset.Emplace(Header.FrameId, FrameHeaderPos)
826   Записывает в InContext.MinFrameId значение FMath::Min(InContext.MinFrameId, Header.FrameId)
827   Записывает в InContext.MaxFrameId значение FMath::Max(InContext.MaxFrameId, Header.FrameId)
829   Если (Header.NextFrameOffset != MovieSceneSerializationNamespace::InvalidOffset && Header.NextFrameOffset < InContext.ArReader.TotalSize())
831     Вызывает InContext.ArReader.Seek(Header.NextFrameOffset)
833   Иначе
835     Выходит из ближайшего цикла или switch — break;
839 Вызывает InContext.ArReader.Seek(ReadHeaderPos)
```

<a id="sym-1550128"></a>

## TMovieSceneSerializer::Close

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 863 · function

```
void TMovieSceneSerializer::Close()
```

AST · строки 863–882

```
866 Если (Thread && Runnable)
868   Вызывает Runnable->Close(Guid)
```

<a id="sym-1550129"></a>

## TMovieSceneSerializer::IsOpen

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 884 · function

```
bool TMovieSceneSerializer::IsOpen() const
```

AST · строки 884–887

```
886 Возвращает Thread && Runnable
```

<a id="sym-1550130"></a>

## TMovieSceneSerializer::GetDataRanges

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 890 · function

```
void TMovieSceneSerializer::GetDataRanges(TFunction<void (uint64,uint64)> InCompletionCallback)
```

AST · строки 890–907

```
892 Если (Runnable != nullptr && Runnable->bOpenForRead)
894   Объявляет — FContextAndCommands<HeaderData,FrameData>& Context = Runnable->GetContext(Guid);
895   Вызывает Context.AddReadCommand([InCompletionCallback](FMovieSceneSerializerContext& InContext) { uint64 MinFrameId = 0, MaxFrameId = 0; MinFrameId = InContext.MinFrameId; MaxFrameId = InContext.MaxFrameId; AsyncTask(ENamedThreads::GameThread, [MinFrameId, MaxFrameId, InCompletionCallback]() mutable { InCompletionCallback(MinFrameId, MaxFrameId); }); })
```

<a id="sym-1550131"></a>

## TMovieSceneSerializer::GetDataRanges::__anon340f4d7b0202

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 896 · function

```
TMovieSceneSerializer::GetDataRanges::__anon340f4d7b0202(FMovieSceneSerializerContext& InContext)
```

Лямбда AST · строки 896–905

```
895 Захват лямбды — [InCompletionCallback]
897 Объявляет — uint64 MinFrameId = 0, MaxFrameId = 0;
898 Записывает в MinFrameId значение InContext.MinFrameId
899 Записывает в MaxFrameId значение InContext.MaxFrameId
901 Вызывает AsyncTask(ENamedThreads::GameThread, [MinFrameId, MaxFrameId, InCompletionCallback]() mutable { InCompletionCallback(MinFrameId, MaxFrameId); })
```

<a id="sym-1550132"></a>

## TMovieSceneSerializer::GetDataRanges::__anon340f4d7b0202::__anon340f4d7b0302

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 902 · function

```
TMovieSceneSerializer::GetDataRanges::__anon340f4d7b0202::__anon340f4d7b0302()
```

Лямбда AST · строки 902–904

```
901 Захват лямбды — [MinFrameId, MaxFrameId, InCompletionCallback]
903 Вызывает InCompletionCallback(MinFrameId, MaxFrameId)
```

<a id="sym-1550133"></a>

## TMovieSceneSerializer::ReadFramesAtFrameRange

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 910 · function

```
void TMovieSceneSerializer::ReadFramesAtFrameRange(uint64 InStartFrameId,uint64 InEndFrameId,TFunction<void ()> InCompletionCallback)
```

AST · строки 910–964

```
912 Вызывает check(InStartFrameId <= InEndFrameId)
914 Если (Runnable != nullptr && Runnable->bOpenForRead)
916   Объявляет — FContextAndCommands<HeaderData,FrameData>& Context = Runnable->GetContext(Guid);
917   Вызывает Context.AddReadCommand([this,InStartFrameId, InEndFrameId, InCompletionCallback](FMovieSceneSerializerContext& InContext) { // First we need to skip to our frame int32 FoundFirstFramePos = Algo::LowerBoundBy(InContext.FrameIdToFrameOffset, InStartFrameId, [](const TPair<uint64, int64>& InItem) { return InItem.Key; }, TLess<>()); if (InContext.FrameIdToFrameOffset.IsValidIndex(FoundFirstFramePos)) { int64 ReturnPos = InContext.ArReader.Tell(); TArray<TMovieSceneSerializedFrame<FrameData>> TempFrames; InContext.ArReader.Seek(InContext.FrameIdToFrameOffset[FoundFirstFramePos].Value); while (true) { FMovieSceneSerializedFrameHeader Header; InContext.ArReader << Header; TMovieSceneSerializedFrame<FrameData>& TempFrame = TempFrames.Emplace_GetRef(); InContext.ArReader << TempFrame; if (Header.NextFrameOffset != MovieSceneSerializationNamespace::InvalidOffset && Header.NextFrameOffset < InContext.ArReader.TotalSize() && Header.FrameId <= InEndFrameId) { InContext.ArReader.Seek(Header.NextFrameOffset); } else { break; } } InContext.ArReader.Seek(ReturnPos); AsyncTask(ENamedThreads::GameThread, [this, InCompletionCallback, TempFrames = MoveTemp(TempFrames)]() mutable { ResultData = MoveTemp(TempFrames); InCompletionCallback(); }); } else { AsyncTask(ENamedThreads::GameThread, [this,InCompletionCallback]() { TArray<TMovieSceneSerializedFrame<FrameData>> DummyFrames; ResultData = MoveTemp(DummyFrames); InCompletionCallback(); }); } })
```

<a id="sym-1550134"></a>

## TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 918 · function

```
TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402(FMovieSceneSerializerContext& InContext)
```

Лямбда AST · строки 918–962

```
917 Захват лямбды — [this,InStartFrameId, InEndFrameId, InCompletionCallback]
920 Объявляет — int32 FoundFirstFramePos = Algo::LowerBoundBy(InContext.FrameIdToFrameOffset, InStartFrameId, [](const TPair<uint64, int64>& InItem) { return InItem.Key; }, TLess<>());
921 Если (InContext.FrameIdToFrameOffset.IsValidIndex(FoundFirstFramePos))
923   Объявляет — int64 ReturnPos = InContext.ArReader.Tell();
925   Объявляет — TArray<TMovieSceneSerializedFrame<FrameData>> TempFrames;
927   Вызывает InContext.ArReader.Seek(InContext.FrameIdToFrameOffset[FoundFirstFramePos].Value)
928   Цикл с условием — while (true)
930     Объявляет — FMovieSceneSerializedFrameHeader Header;
931     Операция — InContext.ArReader << Header
933     Объявляет — TMovieSceneSerializedFrame<FrameData>& TempFrame = TempFrames.Emplace_GetRef();
934     Операция — InContext.ArReader << TempFrame
935     Если (Header.NextFrameOffset != MovieSceneSerializationNamespace::InvalidOffset && Header.NextFrameOffset < InContext.ArReader.TotalSize() && Header.FrameId <= InEndFrameId)
937       Вызывает InContext.ArReader.Seek(Header.NextFrameOffset)
939     Иначе
941       Выходит из ближайшего цикла или switch — break;
945   Вызывает InContext.ArReader.Seek(ReturnPos)
947   Вызывает AsyncTask(ENamedThreads::GameThread, [this, InCompletionCallback, TempFrames = MoveTemp(TempFrames)]() mutable { ResultData = MoveTemp(TempFrames); InCompletionCallback(); })
953 Иначе
955   Вызывает AsyncTask(ENamedThreads::GameThread, [this,InCompletionCallback]() { TArray<TMovieSceneSerializedFrame<FrameData>> DummyFrames; ResultData = MoveTemp(DummyFrames); InCompletionCallback(); })
```

<a id="sym-1550135"></a>

## TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402::__anon340f4d7b0502

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 920 · function

```
TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402::__anon340f4d7b0502(const TPair<uint64, int64>& InItem)
```

Лямбда AST · строки 920–920

```
920 Захват лямбды — []
920 Возвращает InItem.Key
```

<a id="sym-1550136"></a>

## TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402::__anon340f4d7b0602

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 948 · function

```
TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402::__anon340f4d7b0602()
```

Лямбда AST · строки 948–951

```
947 Захват лямбды — [this, InCompletionCallback, TempFrames = MoveTemp(TempFrames)]
949 Записывает в ResultData значение MoveTemp(TempFrames)
950 Вызывает InCompletionCallback()
```

<a id="sym-1550137"></a>

## TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402::__anon340f4d7b0702

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 956 · function

```
TMovieSceneSerializer::ReadFramesAtFrameRange::__anon340f4d7b0402::__anon340f4d7b0702()
```

Лямбда AST · строки 956–960

```
955 Захват лямбды — [this,InCompletionCallback]
957 Объявляет — TArray<TMovieSceneSerializedFrame<FrameData>> DummyFrames;
958 Записывает в ResultData значение MoveTemp(DummyFrames)
959 Вызывает InCompletionCallback()
```

<a id="sym-1550138"></a>

## TMovieSceneSerializer::WriteFrameData

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 967 · function

```
void TMovieSceneSerializer::WriteFrameData(uint64 InFrameId,const FrameData & InFrame)
```

AST · строки 967–1007

```
969 Если (Runnable != nullptr && Runnable->bOpenForWrite)
971   Обновляет FramesWritten операцией += с 1
972   Объявляет — FContextAndCommands<HeaderData,FrameData>& Context = Runnable->GetContext(Guid);
973   Вызывает Context.AddWriteCommand([InFrameId, InFrame](FMovieSceneSerializerContext& InContext) { FrameData CurrentBufferedWriteFrame = InFrame; // Seek to the end of the archive InContext.ArWriter.Seek(InContext.ArWriter.TotalSize()); // Find our current offset int64 ThisFramePos = InContext.ArWriter.Tell(); // Serialize out the next frame offset (currently invalid) and previous frame offset in a new header FMovieSceneSerializedFrameHeader Header(MovieSceneSerializationNamespace::InvalidOffset, InContext.LastFrameWritePos, InFrameId); InContext.ArWriter << Header; int64 FrameId = InFrameId; InContext.ArWriter << FrameId; // Serialize the buffered frame's body InContext.ArWriter << CurrentBufferedWriteFrame; // update caches InContext.FrameIdToFrameOffset.Emplace(InFrameId, ThisFramePos); InContext.MinFrameId = FMath::Min(InContext.MinFrameId, InFrameId); InContext.MaxFrameId = FMath::Max(InContext.MaxFrameId, InFrameId); // Serialize next frame pos to prev frame if (InContext.LastFrameWritePos != MovieSceneSerializationNamespace::InvalidOffset) { int64 ReturnPos = InContext.ArWriter.Tell(); InContext.ArWriter.Seek(InContext.LastFrameWritePos + STRUCT_OFFSET(FMovieSceneSerializedFrameHeader, NextFrameOffset)); InContext.ArWriter << ThisFramePos; InContext.ArWriter.Seek(ReturnPos); } InContext.LastFrameWritePos = ThisFramePos; })
```

<a id="sym-1550139"></a>

## TMovieSceneSerializer::WriteFrameData::__anon340f4d7b0802

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 974 · function

```
TMovieSceneSerializer::WriteFrameData::__anon340f4d7b0802(FMovieSceneSerializerContext& InContext)
```

Лямбда AST · строки 974–1005

```
973 Захват лямбды — [InFrameId, InFrame]
975 Объявляет — FrameData CurrentBufferedWriteFrame = InFrame;
977 Вызывает InContext.ArWriter.Seek(InContext.ArWriter.TotalSize())
980 Объявляет — int64 ThisFramePos = InContext.ArWriter.Tell();
983 Объявляет — FMovieSceneSerializedFrameHeader Header(MovieSceneSerializationNamespace::InvalidOffset, InContext.LastFrameWritePos, InFrameId);
984 Операция — InContext.ArWriter << Header
986 Объявляет — int64 FrameId = InFrameId;
987 Операция — InContext.ArWriter << FrameId
989 Операция — InContext.ArWriter << CurrentBufferedWriteFrame
991 Вызывает InContext.FrameIdToFrameOffset.Emplace(InFrameId, ThisFramePos)
992 Записывает в InContext.MinFrameId значение FMath::Min(InContext.MinFrameId, InFrameId)
993 Записывает в InContext.MaxFrameId значение FMath::Max(InContext.MaxFrameId, InFrameId)
996 Если (InContext.LastFrameWritePos != MovieSceneSerializationNamespace::InvalidOffset)
998   Объявляет — int64 ReturnPos = InContext.ArWriter.Tell();
999   Вызывает InContext.ArWriter.Seek(InContext.LastFrameWritePos + STRUCT_OFFSET(FMovieSceneSerializedFrameHeader, NextFrameOffset))
1000   Операция — InContext.ArWriter << ThisFramePos
1001   Вызывает InContext.ArWriter.Seek(ReturnPos)
1004 Записывает в InContext.LastFrameWritePos значение ThisFramePos
```

<a id="sym-1550140"></a>

## TMovieSceneSerializer::WriteFrameData

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 1011 · function

```
void TMovieSceneSerializer::WriteFrameData(uint64 InFrameId,const TArray<FrameData> & InFrames)
```

AST · строки 1011–1055

```
1013 Если (Runnable != nullptr && Runnable->bOpenForWrite)
1015   Обновляет FramesWritten операцией += с InFrames.Num()
1016   Объявляет — FContextAndCommands<HeaderData,FrameData>& Context = Runnable->GetContext(Guid);
1017   Вызывает Context.AddWriteCommand([InFrameId, InFrames](FMovieSceneSerializerContext& InContext) { uint64 FrameId = InFrameId; for (const FrameData& InFrame : InFrames) { FrameData CurrentBufferedWriteFrame = InFrame; // Seek to the end of the archive InContext.ArWriter.Seek(InContext.ArWriter.TotalSize()); // Find our current offset int64 ThisFramePos = InContext.ArWriter.Tell(); // Serialize out the next frame offset (currently invalid) and previous frame offset in a new header FMovieSceneSerializedFrameHeader Header(MovieSceneSerializationNamespace::InvalidOffset, InContext.LastFrameWritePos, FrameId); InContext.ArWriter << Header; InContext.ArWriter << FrameId; // Serialize the buffered frame's body InContext.ArWriter << CurrentBufferedWriteFrame; // update caches InContext.FrameIdToFrameOffset.Emplace(FrameId, ThisFramePos); InContext.MinFrameId = FMath::Min(InContext.MinFrameId, FrameId); InContext.MaxFrameId = FMath::Max(InContext.MaxFrameId, FrameId); // Serialize next frame pos to prev frame if (InContext.LastFrameWritePos != MovieSceneSerializationNamespace::InvalidOffset) { int64 ReturnPos = InContext.ArWriter.Tell(); InContext.ArWriter.Seek(InContext.LastFrameWritePos + STRUCT_OFFSET(FMovieSceneSerializedFrameHeader, NextFrameOffset)); InContext.ArWriter << ThisFramePos; InContext.ArWriter.Seek(ReturnPos); } ++FrameId; InContext.LastFrameWritePos = ThisFramePos; } })
```

<a id="sym-1550141"></a>

## TMovieSceneSerializer::WriteFrameData::__anon340f4d7b0902

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSectionSerialization.h, строка 1018 · function

```
TMovieSceneSerializer::WriteFrameData::__anon340f4d7b0902(FMovieSceneSerializerContext& InContext)
```

Лямбда AST · строки 1018–1053

```
1017 Захват лямбды — [InFrameId, InFrames]
1019 Объявляет — uint64 FrameId = InFrameId;
1021 Перебор — for (const FrameData& InFrame : InFrames)
1023   Объявляет — FrameData CurrentBufferedWriteFrame = InFrame;
1025   Вызывает InContext.ArWriter.Seek(InContext.ArWriter.TotalSize())
1028   Объявляет — int64 ThisFramePos = InContext.ArWriter.Tell();
1031   Объявляет — FMovieSceneSerializedFrameHeader Header(MovieSceneSerializationNamespace::InvalidOffset, InContext.LastFrameWritePos, FrameId);
1032   Операция — InContext.ArWriter << Header
1034   Операция — InContext.ArWriter << FrameId
1036   Операция — InContext.ArWriter << CurrentBufferedWriteFrame
1038   Вызывает InContext.FrameIdToFrameOffset.Emplace(FrameId, ThisFramePos)
1039   Записывает в InContext.MinFrameId значение FMath::Min(InContext.MinFrameId, FrameId)
1040   Записывает в InContext.MaxFrameId значение FMath::Max(InContext.MaxFrameId, FrameId)
1043   Если (InContext.LastFrameWritePos != MovieSceneSerializationNamespace::InvalidOffset)
1045     Объявляет — int64 ReturnPos = InContext.ArWriter.Tell();
1046     Вызывает InContext.ArWriter.Seek(InContext.LastFrameWritePos + STRUCT_OFFSET(FMovieSceneSerializedFrameHeader, NextFrameOffset))
1047     Операция — InContext.ArWriter << ThisFramePos
1048     Вызывает InContext.ArWriter.Seek(ReturnPos)
1050   Операция — ++FrameId
1051   Записывает в InContext.LastFrameWritePos значение ThisFramePos
```

<a id="sym-1550142"></a>

## FSerializedTypeFileHeader::FSerializedTypeFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSerializedType.h, строка 15 · function

```
FSerializedTypeFileHeader::FSerializedTypeFileHeader()
```

AST · строки 15–17

```
15 Инициализирует — : Version(cVersion)
16 Пустое тело функции.
```

<a id="sym-1550143"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSerializedType.h, строка 20 · function

```
FArchive & operator <<(FArchive & Ar,FSerializedTypeFileHeader & Header)
```

Границы Ctags · строки 20–26

```
22 Операция — Ar << Header.Version
23 Операция — Ar << Header.SerializedType
25 Возвращает Ar
```

<a id="sym-1550144"></a>

## FSpawnFileHeader::FSpawnFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSpawnSerialization.h, строка 14 · function

```
FSpawnFileHeader::FSpawnFileHeader()
```

AST · строки 14–16

```
14 Инициализирует — : Version(cVersion)
15 Пустое тело функции.
```

<a id="sym-1550145"></a>

## FSpawnFileHeader::FSpawnFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSpawnSerialization.h, строка 19 · function

```
FSpawnFileHeader::FSpawnFileHeader(FFrameRate & InTickResolution,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 19–25

```
20 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , Guid(InGuid) , TickResolution(InTickResolution)
25 Пустое тело функции.
```

<a id="sym-1550146"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSpawnSerialization.h, строка 28 · function

```
FArchive & operator <<(FArchive & Ar,FSpawnFileHeader & Header)
```

Границы Ctags · строки 28–36

```
30 Операция — Ar << Header.Version
31 Операция — Ar << Header.SerializedType
32 Операция — Ar << Header.Guid
33 Операция — Ar << Header.TickResolution.Numerator
34 Операция — Ar << Header.TickResolution.Denominator
35 Возвращает Ar
```

<a id="sym-1550147"></a>

## FSpawnProperty::FSpawnProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSpawnSerialization.h, строка 49 · prototype

```
FSpawnProperty::FSpawnProperty()
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550148"></a>

## FSpawnProperty::FSpawnProperty

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSpawnSerialization.h, строка 50 · function

```
FSpawnProperty::FSpawnProperty(FFrameNumber InKeyTime,bool InVal)
```

AST · строки 50–54

```
52 Записывает в Time значение InKeyTime
53 Записывает в bVal значение InVal
```

<a id="sym-1550149"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneSpawnSerialization.h, строка 55 · function

```
FArchive & operator <<(FArchive & Ar,FSpawnProperty & Property)
```

Границы Ctags · строки 55–60

```
57 Операция — Ar << Property.Time
58 Операция — Ar << Property.bVal
59 Возвращает Ar
```

<a id="sym-1550150"></a>

## FTransformFileHeader::FTransformFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 14 · function

```
FTransformFileHeader::FTransformFileHeader()
```

AST · строки 14–16

```
14 Инициализирует — : Version(cVersion)
15 Пустое тело функции.
```

<a id="sym-1550151"></a>

## FTransformFileHeader::FTransformFileHeader

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 18 · function

```
FTransformFileHeader::FTransformFileHeader(FFrameRate & InTickResolution,const FName & InSerializedType,const FGuid & InGuid)
```

AST · строки 18–24

```
19 Инициализирует — : Version(cVersion) , SerializedType(InSerializedType) , Guid(InGuid) , TickResolution(InTickResolution)
24 Пустое тело функции.
```

<a id="sym-1550152"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 27 · function

```
FArchive & operator <<(FArchive & Ar,FTransformFileHeader & Header)
```

Границы Ctags · строки 27–36

```
29 Операция — Ar << Header.Version
30 Операция — Ar << Header.SerializedType
31 Операция — Ar << Header.Guid
32 Операция — Ar << Header.TickResolution.Numerator
33 Операция — Ar << Header.TickResolution.Denominator
35 Возвращает Ar
```

<a id="sym-1550153"></a>

## FSerializedTransform::FSerializedTransform

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 48 · prototype

```
FSerializedTransform::FSerializedTransform()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550154"></a>

## FSerializedTransform::FSerializedTransform

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 50 · function

```
FSerializedTransform::FSerializedTransform(const FTransform & InTransform,FFrameNumber InKeyTime)
```

Передаёт управление Set с аргументами InTransform, InKeyTime. Сам вызов записан как отдельная инструкция.

AST · строки 50–53

```
52 Вызывает Set(InTransform, InKeyTime)
```

<a id="sym-1550155"></a>

## FSerializedTransform::Set

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 54 · function

```
void FSerializedTransform::Set(const FTransform & InTransform,FFrameNumber InKeyTime)
```

AST · строки 54–69

```
56 Записывает в Time значение InKeyTime
57 Записывает в Values[0] значение InTransform.GetTranslation().X
58 Записывает в Values[1] значение InTransform.GetTranslation().Y
59 Записывает в Values[2] значение InTransform.GetTranslation().Z
61 Объявляет — FRotator WoundRoation = InTransform.Rotator();
62 Записывает в Values[3] значение WoundRoation.Roll
63 Записывает в Values[4] значение WoundRoation.Pitch
64 Записывает в Values[5] значение WoundRoation.Yaw
66 Записывает в Values[6] значение InTransform.GetScale3D().X
67 Записывает в Values[7] значение InTransform.GetScale3D().Y
68 Записывает в Values[8] значение InTransform.GetScale3D().Z
```

<a id="sym-1550156"></a>

## operator <<

Source/Runtime/SerializedRecorderInterface/Public/Serializers/MovieSceneTransformSerialization.h, строка 71 · function

```
FArchive & operator <<(FArchive & Ar,FSerializedTransform & Transform)
```

Границы Ctags · строки 71–84

```
73 Операция — Ar << Transform.Time
74 Операция — Ar << Transform.Values[0]
75 Операция — Ar << Transform.Values[1]
76 Операция — Ar << Transform.Values[2]
77 Операция — Ar << Transform.Values[3]
78 Операция — Ar << Transform.Values[4]
79 Операция — Ar << Transform.Values[5]
80 Операция — Ar << Transform.Values[6]
81 Операция — Ar << Transform.Values[7]
82 Операция — Ar << Transform.Values[8]
83 Возвращает Ar
```

<a id="sym-1550157"></a>

## FSessionMessagesModule::StartupModule

Source/Runtime/SessionMessages/Private/SessionMessagesModule.cpp, строка 17 · function

```
void FSessionMessagesModule::StartupModule()
```

AST · строки 17–17

```
17 Пустое тело функции.
```

<a id="sym-1550158"></a>

## FSessionMessagesModule::ShutdownModule

Source/Runtime/SessionMessages/Private/SessionMessagesModule.cpp, строка 18 · function

```
void FSessionMessagesModule::ShutdownModule()
```

AST · строки 18–18

```
18 Пустое тело функции.
```

<a id="sym-1550159"></a>

## FSessionMessagesModule::SupportsDynamicReloading

Source/Runtime/SessionMessages/Private/SessionMessagesModule.cpp, строка 20 · function

```
bool FSessionMessagesModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 20–23

```
22 Возвращает true
```

<a id="sym-1550160"></a>

## IMPLEMENT_MODULE

Source/Runtime/SessionMessages/Private/SessionMessagesModule.cpp, строка 27 · prototype

```
IMPLEMENT_MODULE(FSessionMessagesModule,SessionMessages)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1550161"></a>

## FSessionServicePing::GENERATED_USTRUCT_BODY

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 20 · prototype

```
FSessionServicePing::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1550162"></a>

## FSessionServicePing::FSessionServicePing

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 27 · function

```
FSessionServicePing::FSessionServicePing()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-1550163"></a>

## FSessionServicePing::FSessionServicePing

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 30 · function

```
FSessionServicePing::FSessionServicePing(const FString & InUserName)
```

AST · строки 30–32

```
31 Инициализирует — : UserName(InUserName)
32 Пустое тело функции.
```

<a id="sym-1550164"></a>

## FSessionServicePong::GENERATED_USTRUCT_BODY

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 42 · prototype

```
FSessionServicePong::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1550165"></a>

## FSessionServiceLog::GENERATED_USTRUCT_BODY

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 95 · prototype

```
FSessionServiceLog::GENERATED_USTRUCT_BODY()
```

[Одноимённые определения макроса](macros.md#macro-576)

<a id="sym-1550166"></a>

## FSessionServiceLog::FSessionServiceLog

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 120 · function

```
FSessionServiceLog::FSessionServiceLog()
```

AST · строки 120–120

```
120 Инициализирует — : TimeSeconds(0.0), Verbosity(0)
120 Пустое тело функции.
```

<a id="sym-1550167"></a>

## FSessionServiceLog::FSessionServiceLog

Source/Runtime/SessionMessages/Public/SessionServiceMessages.h, строка 125 · function

```
FSessionServiceLog::FSessionServiceLog(const FName & InCategory,const FString & InData,const FGuid & InInstanceId,double InTimeSeconds,uint8 InVerbosity)
```

AST · строки 125–131

```
126 Инициализирует — : Category(InCategory) , Data(InData) , InstanceId(InInstanceId) , TimeSeconds(InTimeSeconds) , Verbosity(InVerbosity)
131 Пустое тело функции.
```

<a id="sym-1550168"></a>

## FSessionInfo::FSessionInfo

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 12 · function

```
FSessionInfo::FSessionInfo(const FGuid & InSessionId,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 12–15

```
13 Инициализирует — : MessageBusPtr(InMessageBus) , SessionId(InSessionId)
15 Пустое тело функции.
```

<a id="sym-1550169"></a>

## FSessionInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 21 · function

```
void FSessionInfo::UpdateFromMessage(const FEngineServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 21–44

```
23 Если (Message.SessionId != SessionId)
25   Завершает вызов без значения
36 Цикл — for (TMap<FMessageAddress, TSharedPtr<FSessionInstanceInfo> >::TIterator It(Instances); It; ++It)
38   Если (It.Value()->GetInstanceId() == Message.InstanceId)
40     Вызывает It.Value()->UpdateFromMessage(Message, Context)
41     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550170"></a>

## FSessionInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 47 · function

```
void FSessionInfo::UpdateFromMessage(const FSessionServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 47–81

```
49 Если (Message.SessionId != SessionId)
51   Завершает вызов без значения
55 Записывает в Standalone значение Message.Standalone
56 Записывает в SessionOwner значение Message.SessionOwner
57 Записывает в SessionName значение Message.SessionName
60 Объявляет — TSharedPtr<FSessionInstanceInfo>& Instance = Instances.FindOrAdd(Context->GetSender());
62 Если (Instance.IsValid())
64   Вызывает Instance->UpdateFromMessage(Message, Context)
66 Иначе
68   Объявляет — auto MessageBus = MessageBusPtr.Pin();
70   Если (MessageBus.IsValid())
72     Записывает в Instance значение MakeShareable(new FSessionInstanceInfo(Message.InstanceId, AsShared(), MessageBus.ToSharedRef()))
73     Вызывает Instance->OnLogReceived().AddSP(this, &FSessionInfo::HandleLogReceived)
74     Вызывает Instance->UpdateFromMessage(Message, Context)
76     Вызывает InstanceDiscoveredEvent.Broadcast(AsShared(), Instance.ToSharedRef())
80 Записывает в LastUpdateTime значение FDateTime::UtcNow()
```

<a id="sym-1550171"></a>

## FSessionInfo::GetInstances

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 87 · function

```
void FSessionInfo::GetInstances(TArray<TSharedPtr<ISessionInstanceInfo>> & OutInstances) const
```

AST · строки 87–95

```
89 Вызывает OutInstances.Empty()
91 Цикл — for (TMap<FMessageAddress, TSharedPtr<FSessionInstanceInfo> >::TConstIterator It(Instances); It; ++It)
93   Вызывает OutInstances.Add(It.Value())
```

<a id="sym-1550172"></a>

## FSessionInfo::GetLastUpdateTime

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 98 · function

```
const FDateTime & FSessionInfo::GetLastUpdateTime() const
```

Границы Ctags · строки 98–101

```
100 Возвращает LastUpdateTime
```

<a id="sym-1550173"></a>

## FSessionInfo::GetNumInstances

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 104 · function

```
const int32 FSessionInfo::GetNumInstances() const
```

Возвращает результат Instances.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 104–107

```
106 Возвращает Instances.Num()
```

<a id="sym-1550174"></a>

## FSessionInfo::GetSessionId

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 110 · function

```
const FGuid & FSessionInfo::GetSessionId() const
```

Границы Ctags · строки 110–113

```
112 Возвращает SessionId
```

<a id="sym-1550175"></a>

## FSessionInfo::GetSessionName

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 116 · function

```
const FString & FSessionInfo::GetSessionName() const
```

Границы Ctags · строки 116–119

```
118 Возвращает SessionName
```

<a id="sym-1550176"></a>

## FSessionInfo::GetSessionOwner

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 122 · function

```
const FString & FSessionInfo::GetSessionOwner() const
```

Границы Ctags · строки 122–125

```
124 Возвращает SessionOwner
```

<a id="sym-1550177"></a>

## FSessionInfo::IsStandalone

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 128 · function

```
const bool FSessionInfo::IsStandalone() const
```

AST · строки 128–131

```
130 Возвращает Standalone
```

<a id="sym-1550178"></a>

## FSessionInfo::Terminate

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 134 · function

```
void FSessionInfo::Terminate()
```

AST · строки 134–140

```
136 Цикл — for (TMap<FMessageAddress, TSharedPtr<FSessionInstanceInfo> >::TIterator It(Instances); It; ++It)
138   Вызывает It.Value()->Terminate()
```

<a id="sym-1550179"></a>

## FSessionInfo::HandleLogReceived

Source/Runtime/SessionServices/Private/SessionInfo.cpp, строка 146 · function

```
void FSessionInfo::HandleLogReceived(const TSharedRef<ISessionInstanceInfo> & Instance,const TSharedRef<FSessionLogMessage> & LogMessage)
```

AST · строки 146–149

```
148 Вызывает LogReceivedEvent.Broadcast(AsShared(), Instance, LogMessage)
```

<a id="sym-1550180"></a>

## FSessionInfo::FSessionInfo

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 32 · prototype

```
FSessionInfo::FSessionInfo(const FGuid & InSessionId,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550168)

Комментарий исходника

```
Creates and initializes a new instance.

@param InSessionId The session's identifier.
@param InMessageBus The message bus to use.
```

<a id="sym-1550181"></a>

## FSessionInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 42 · prototype

```
void FSessionInfo::UpdateFromMessage(const FEngineServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550169)

Комментарий исходника

```
Updates this session info with the data in the specified message.

@param Message The message containing engine information.
@param Context The message context.
```

<a id="sym-1550182"></a>

## FSessionInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 50 · prototype

```
void FSessionInfo::UpdateFromMessage(const FSessionServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550170)

Комментарий исходника

```
Updates this session info with the data in the specified message.

@param Message The message containing session information.
@param Context The message context.
```

<a id="sym-1550183"></a>

## FSessionInfo::GetInstances

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 56 · prototype

```
void FSessionInfo::GetInstances(TArray<TSharedPtr<ISessionInstanceInfo>> & OutInstances) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550171)

<a id="sym-1550184"></a>

## FSessionInfo::GetLastUpdateTime

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 57 · prototype

```
const FDateTime & FSessionInfo::GetLastUpdateTime() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550172)

<a id="sym-1550185"></a>

## FSessionInfo::GetNumInstances

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 58 · prototype

```
const int32 FSessionInfo::GetNumInstances() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550173)

<a id="sym-1550186"></a>

## FSessionInfo::GetSessionId

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 59 · prototype

```
const FGuid & FSessionInfo::GetSessionId() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550174)

<a id="sym-1550187"></a>

## FSessionInfo::GetSessionName

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 60 · prototype

```
const FString & FSessionInfo::GetSessionName() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550175)

<a id="sym-1550188"></a>

## FSessionInfo::GetSessionOwner

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 61 · prototype

```
const FString & FSessionInfo::GetSessionOwner() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550176)

<a id="sym-1550189"></a>

## FSessionInfo::IsStandalone

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 62 · prototype

```
const bool FSessionInfo::IsStandalone() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550177)

<a id="sym-1550190"></a>

## FSessionInfo::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 64 · function

```
FSessionInfo::DECLARE_DERIVED_EVENT(FSessionInfo,ISessionInfo::FInstanceDiscoveredEvent,FInstanceDiscoveredEvent)
```

Границы Ctags · строки 64–68

```
67 Возвращает InstanceDiscoveredEvent
```

<a id="sym-1550191"></a>

## FSessionInfo::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 70 · function

```
FSessionInfo::DECLARE_DERIVED_EVENT(FSessionInfo,ISessionInfo::FLogReceivedEvent,FLogReceivedEvent)
```

Границы Ctags · строки 70–74

```
73 Возвращает LogReceivedEvent
```

<a id="sym-1550192"></a>

## FSessionInfo::Terminate

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 76 · prototype

```
void FSessionInfo::Terminate()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550178)

<a id="sym-1550193"></a>

## FSessionInfo::HandleLogReceived

Source/Runtime/SessionServices/Private/SessionInfo.h, строка 81 · prototype

```
void FSessionInfo::HandleLogReceived(const TSharedRef<ISessionInstanceInfo> & Instance,const TSharedRef<FSessionLogMessage> & LogMessage)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550179)

Комментарий исходника

```
Handles received log messages.
```

<a id="sym-1550194"></a>

## FSessionInstanceInfo::FSessionInstanceInfo

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 16 · function

```
FSessionInstanceInfo::FSessionInstanceInfo(const FGuid & InInstanceId,const TSharedRef<ISessionInfo> & InOwner,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 16–24

```
17 Инициализирует — : Authorized(false) , EngineVersion(0) , InstanceId(InInstanceId) , Owner(InOwner)
22 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FSessionInstanceInfo", InMessageBus) .Handling<FSessionServiceLog>(this, &FSessionInstanceInfo::HandleSessionLogMessage)
```

<a id="sym-1550195"></a>

## FSessionInstanceInfo::~FSessionInstanceInfo

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 26 · function

```
FSessionInstanceInfo::~FSessionInstanceInfo()
```

Передаёт управление FMessageEndpoint::SafeRelease с аргументами MessageEndpoint. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
```

<a id="sym-1550196"></a>

## FSessionInstanceInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 34 · function

```
void FSessionInstanceInfo::UpdateFromMessage(const FEngineServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 34–47

```
36 Если (Message.InstanceId != InstanceId)
38   Завершает вызов без значения
41 Записывает в CurrentLevel значение Message.CurrentLevel
42 Записывает в EngineAddress значение Context->GetSender()
43 Записывает в EngineVersion значение Message.EngineVersion
44 Записывает в HasBegunPlay значение Message.HasBegunPlay
45 Записывает в WorldTimeSeconds значение Message.WorldTimeSeconds
46 Записывает в InstanceType значение Message.InstanceType
```

<a id="sym-1550197"></a>

## FSessionInstanceInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 50 · function

```
void FSessionInstanceInfo::UpdateFromMessage(const FSessionServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 50–70

```
52 Если (Message.InstanceId != InstanceId)
54   Завершает вызов без значения
57 Если (MessageEndpoint.IsValid() && (ApplicationAddress != Context->GetSender()))
59   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FSessionServiceLogSubscribe>(), Context->GetSender())
62 Записывает в Authorized значение Message.Authorized
63 Записывает в ApplicationAddress значение Context->GetSender()
64 Записывает в BuildDate значение Message.BuildDate
65 Записывает в DeviceName значение Message.DeviceName
66 Записывает в InstanceName значение Message.InstanceName
67 Записывает в PlatformName значение Message.PlatformName
69 Записывает в LastUpdateTime значение FDateTime::UtcNow()
```

<a id="sym-1550198"></a>

## FSessionInstanceInfo::ExecuteCommand

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 76 · function

```
void FSessionInstanceInfo::ExecuteCommand(const FString & CommandString)
```

AST · строки 76–82

```
78 Если (MessageEndpoint.IsValid() && EngineAddress.IsValid())
80   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FEngineServiceExecuteCommand>(CommandString, FPlatformProcess::UserName(false)), EngineAddress)
```

<a id="sym-1550199"></a>

## FSessionInstanceInfo::Terminate

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 85 · function

```
void FSessionInstanceInfo::Terminate()
```

AST · строки 85–91

```
87 Если (MessageEndpoint.IsValid() && EngineAddress.IsValid())
89   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FEngineServiceTerminate>(FPlatformProcess::UserName(false)), EngineAddress)
```

<a id="sym-1550200"></a>

## FSessionInstanceInfo::HandleSessionLogMessage

Source/Runtime/SessionServices/Private/SessionInstanceInfo.cpp, строка 97 · function

```
void FSessionInstanceInfo::HandleSessionLogMessage(const FSessionServiceLog & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 97–112

```
99 Объявляет — TSharedRef<FSessionLogMessage> LogMessage = MakeShareable( new FSessionLogMessage( InstanceId, InstanceName, Message.TimeSeconds, Message.Data, (ELogVerbosity::Type)Message.Verbosity, Message.Category ) );
110 Вызывает LogMessages.Add(LogMessage)
111 Вызывает LogReceivedEvent.Broadcast(AsShared(), LogMessage)
```

<a id="sym-1550201"></a>

## FSessionInstanceInfo::FSessionInstanceInfo

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 28 · function

```
FSessionInstanceInfo::FSessionInstanceInfo()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1550202"></a>

## FSessionInstanceInfo::~FSessionInstanceInfo

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 31 · prototype

```
FSessionInstanceInfo::~FSessionInstanceInfo()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550195)

Комментарий исходника

```
Destructor.
```

<a id="sym-1550203"></a>

## FSessionInstanceInfo::FSessionInstanceInfo

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 40 · prototype

```
FSessionInstanceInfo::FSessionInstanceInfo(const FGuid & InInstanceId,const TSharedRef<ISessionInfo> & InOwner,const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550194)

Комментарий исходника

```
Creates and initializes a new instance.

@param InInstanceId The instance's identifier.
@param InOwner The session that owns this instance.
@param InMessageBus The message bus to use.
```

<a id="sym-1550204"></a>

## FSessionInstanceInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 50 · prototype

```
void FSessionInstanceInfo::UpdateFromMessage(const FEngineServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550196)

Комментарий исходника

```
Updates this instance info with the data in the specified message.

@param Message The message containing engine information.
@param Context The message context.
```

<a id="sym-1550205"></a>

## FSessionInstanceInfo::UpdateFromMessage

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 58 · prototype

```
void FSessionInstanceInfo::UpdateFromMessage(const FSessionServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550197)

Комментарий исходника

```
Updates this instance info with the data in the specified message.

@param Message The message containing instance information.
@param Context The message context.
```

<a id="sym-1550206"></a>

## FSessionInstanceInfo::ExecuteCommand

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 64 · prototype

```
void FSessionInstanceInfo::ExecuteCommand(const FString & CommandString)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550198)

<a id="sym-1550207"></a>

## FSessionInstanceInfo::GetBuildDate

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 66 · function

```
const FString & FSessionInstanceInfo::GetBuildDate() const
```

Границы Ctags · строки 66–69

```
68 Возвращает BuildDate
```

<a id="sym-1550208"></a>

## FSessionInstanceInfo::GetCurrentLevel

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 71 · function

```
const FString & FSessionInstanceInfo::GetCurrentLevel() const
```

Границы Ctags · строки 71–74

```
73 Возвращает CurrentLevel
```

<a id="sym-1550209"></a>

## FSessionInstanceInfo::GetDeviceName

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 76 · function

```
const FString & FSessionInstanceInfo::GetDeviceName() const
```

Границы Ctags · строки 76–79

```
78 Возвращает DeviceName
```

<a id="sym-1550210"></a>

## FSessionInstanceInfo::GetEngineVersion

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 81 · function

```
int32 FSessionInstanceInfo::GetEngineVersion() const
```

AST · строки 81–84

```
83 Возвращает EngineVersion
```

<a id="sym-1550211"></a>

## FSessionInstanceInfo::GetInstanceId

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 86 · function

```
const FGuid & FSessionInstanceInfo::GetInstanceId() const
```

Границы Ctags · строки 86–89

```
88 Возвращает InstanceId
```

<a id="sym-1550212"></a>

## FSessionInstanceInfo::GetInstanceName

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 91 · function

```
const FString & FSessionInstanceInfo::GetInstanceName() const
```

Границы Ctags · строки 91–94

```
93 Возвращает InstanceName
```

<a id="sym-1550213"></a>

## FSessionInstanceInfo::GetInstanceType

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 96 · function

```
const FString & FSessionInstanceInfo::GetInstanceType() const
```

Границы Ctags · строки 96–99

```
98 Возвращает InstanceType
```

<a id="sym-1550214"></a>

## FSessionInstanceInfo::GetLastUpdateTime

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 101 · function

```
const FDateTime & FSessionInstanceInfo::GetLastUpdateTime() const
```

Границы Ctags · строки 101–104

```
103 Возвращает LastUpdateTime
```

<a id="sym-1550215"></a>

## FSessionInstanceInfo::GetLog

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 106 · function

```
const TArray<TSharedPtr<FSessionLogMessage>> & FSessionInstanceInfo::GetLog()
```

Границы Ctags · строки 106–109

```
108 Возвращает LogMessages
```

<a id="sym-1550216"></a>

## FSessionInstanceInfo::GetOwnerSession

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 111 · function

```
TSharedPtr<ISessionInfo> FSessionInstanceInfo::GetOwnerSession()
```

Возвращает результат Owner.Pin без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 111–114

```
113 Возвращает Owner.Pin()
```

<a id="sym-1550217"></a>

## FSessionInstanceInfo::GetPlatformName

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 116 · function

```
const FString & FSessionInstanceInfo::GetPlatformName() const
```

Границы Ctags · строки 116–119

```
118 Возвращает PlatformName
```

<a id="sym-1550218"></a>

## FSessionInstanceInfo::GetWorldTimeSeconds

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 121 · function

```
float FSessionInstanceInfo::GetWorldTimeSeconds() const
```

AST · строки 121–124

```
123 Возвращает WorldTimeSeconds
```

<a id="sym-1550219"></a>

## FSessionInstanceInfo::IsAuthorized

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 126 · function

```
bool FSessionInstanceInfo::IsAuthorized() const
```

AST · строки 126–129

```
128 Возвращает Authorized
```

<a id="sym-1550220"></a>

## FSessionInstanceInfo::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 131 · prototype

```
FSessionInstanceInfo::DECLARE_DERIVED_EVENT(FSessionInstanceInfo,ISessionInstanceInfo::FLogReceivedEvent,FLogReceivedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1550221"></a>

## FSessionInstanceInfo::OnLogReceived

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 132 · function

```
FLogReceivedEvent & FSessionInstanceInfo::OnLogReceived()
```

Границы Ctags · строки 132–135

```
134 Возвращает LogReceivedEvent
```

<a id="sym-1550222"></a>

## FSessionInstanceInfo::PlayHasBegun

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 137 · function

```
bool FSessionInstanceInfo::PlayHasBegun() const
```

AST · строки 137–140

```
139 Возвращает HasBegunPlay
```

<a id="sym-1550223"></a>

## FSessionInstanceInfo::Terminate

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 142 · prototype

```
void FSessionInstanceInfo::Terminate()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550199)

<a id="sym-1550224"></a>

## FSessionInstanceInfo::HandleSessionLogMessage

Source/Runtime/SessionServices/Private/SessionInstanceInfo.h, строка 147 · prototype

```
void FSessionInstanceInfo::HandleSessionLogMessage(const FSessionServiceLog & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550200)

Комментарий исходника

```
Handles FSessionServiceLog messages.
```

<a id="sym-1550225"></a>

## FSessionManager::FSessionManager

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 18 · function

```
FSessionManager::FSessionManager(const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 18–54

```
19 Инициализирует — : MessageBusPtr(InMessageBus)
22 Объявляет — FString Filter;
24 Если (FParse::Value(FCommandLine::Get(), TEXT("SessionFilter="), Filter))
27   Объявляет — int32 PlusIdx = Filter.Find(TEXT("+"), ESearchCase::CaseSensitive);
29   Цикл с условием — while (PlusIdx != INDEX_NONE)
31     Объявляет — FString Owner = Filter.Left(PlusIdx);
32     Вызывает FilteredOwners.Add(Owner)
33     Вызывает Filter.RightInline(Filter.Len() - (PlusIdx + 1), EAllowShrinking::No)
34     Записывает в PlusIdx значение Filter.Find(TEXT("+"), ESearchCase::CaseSensitive)
37   Вызывает FilteredOwners.Add(Filter)
40 Если (!FParse::Value(FCommandLine::Get(), TEXT("SessionPingInterval="), PingInterval))
42   Записывает в PingInterval значение SESSION_MANAGER_PING_INTERVAL
46 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FSessionManager", InMessageBus) .Handling<FEngineServicePong>(this, &FSessionManager::HandleEnginePongMessage) .Handling<FSessionServicePong>(this, &FSessionManager::HandleSessionPongMessage)
51 Записывает в TickDelegateHandle значение FTSTicker::GetCoreTicker().AddTicker(FTickerDelegate::CreateRaw(this, &FSessionManager::HandleTicker), PingInterval)
53 Вызывает SendPing()
```

<a id="sym-1550226"></a>

## FSessionManager::~FSessionManager

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 57 · function

```
FSessionManager::~FSessionManager()
```

AST · строки 57–61

```
59 Вызывает FTSTicker::RemoveTicker(TickDelegateHandle)
60 Вызывает FMessageEndpoint::SafeRelease(MessageEndpoint)
```

<a id="sym-1550227"></a>

## FSessionManager::AddOwner

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 67 · function

```
void FSessionManager::AddOwner(const FString & InOwner)
```

Передаёт управление FilteredOwners.Add с аргументами InOwner. Сам вызов записан как отдельная инструкция.

AST · строки 67–70

```
69 Вызывает FilteredOwners.Add(InOwner)
```

<a id="sym-1550228"></a>

## FSessionManager::GetSelectedInstances

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 73 · function

```
const TArray<TSharedPtr<ISessionInstanceInfo>> & FSessionManager::GetSelectedInstances() const
```

Границы Ctags · строки 73–76

```
75 Возвращает SelectedInstances
```

<a id="sym-1550229"></a>

## FSessionManager::GetSelectedSession

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 79 · function

```
const TSharedPtr<ISessionInfo> & FSessionManager::GetSelectedSession() const
```

Границы Ctags · строки 79–82

```
81 Возвращает SelectedSession
```

<a id="sym-1550230"></a>

## FSessionManager::GetSessions

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 85 · function

```
void FSessionManager::GetSessions(TArray<TSharedPtr<ISessionInfo>> & OutSessions) const
```

AST · строки 85–93

```
87 Вызывает OutSessions.Empty(Sessions.Num())
89 Цикл — for (TMap<FGuid, TSharedPtr<FSessionInfo> >::TConstIterator It(Sessions); It; ++It)
91   Вызывает OutSessions.Add(It.Value())
```

<a id="sym-1550231"></a>

## FSessionManager::IsInstanceSelected

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 96 · function

```
bool FSessionManager::IsInstanceSelected(const TSharedRef<ISessionInstanceInfo> & Instance) const
```

AST · строки 96–99

```
98 Возвращает ((Instance->GetOwnerSession() == SelectedSession) && SelectedInstances.Contains(Instance))
```

<a id="sym-1550232"></a>

## FSessionManager::OnSessionsUpdated

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 102 · function

```
FSimpleMulticastDelegate & FSessionManager::OnSessionsUpdated()
```

Границы Ctags · строки 102–105

```
104 Возвращает SessionsUpdatedDelegate
```

<a id="sym-1550233"></a>

## FSessionManager::OnSessionInstanceUpdated

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 108 · function

```
FSimpleMulticastDelegate & FSessionManager::OnSessionInstanceUpdated()
```

Границы Ctags · строки 108–111

```
110 Возвращает SessionInstanceUpdatedDelegate
```

<a id="sym-1550234"></a>

## FSessionManager::RemoveOwner

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 114 · function

```
void FSessionManager::RemoveOwner(const FString & InOwner)
```

AST · строки 114–118

```
116 Вызывает FilteredOwners.Remove(InOwner)
117 Вызывает RefreshSessions()
```

<a id="sym-1550235"></a>

## FSessionManager::SelectSession

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 121 · function

```
bool FSessionManager::SelectSession(const TSharedPtr<ISessionInfo> & Session)
```

AST · строки 121–156

```
124 Если (Session == SelectedSession)
126   Возвращает true
130 Если (Session.IsValid() && !Sessions.Contains(Session->GetSessionId()))
132   Возвращает false
136 Объявляет — bool CanSelect = true;
137 Вызывает CanSelectSessionDelegate.Broadcast(Session, CanSelect)
139 Если (!CanSelect)
141   Возвращает false
145 Перебор — for (TSharedPtr<ISessionInstanceInfo> Instance : SelectedInstances)
147   Вызывает InstanceSelectionChangedDelegate.Broadcast(Instance, false)
151 Вызывает SelectedInstances.Empty()
152 Записывает в SelectedSession значение Session
153 Вызывает SelectedSessionChangedEvent.Broadcast(Session)
155 Возвращает true
```

<a id="sym-1550236"></a>

## FSessionManager::SetInstanceSelected

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 159 · function

```
bool FSessionManager::SetInstanceSelected(const TSharedRef<ISessionInstanceInfo> & Instance,bool Selected)
```

AST · строки 159–183

```
161 Если (Instance->GetOwnerSession() != SelectedSession)
163   Возвращает false
166 Если (Selected)
168   Если (!SelectedInstances.Contains(Instance))
170     Вызывает SelectedInstances.Add(Instance)
171     Вызывает InstanceSelectionChangedDelegate.Broadcast(Instance, true)
174 Иначе
176   Если (SelectedInstances.Remove(Instance) > 0)
178     Вызывает InstanceSelectionChangedDelegate.Broadcast(Instance, false)
182 Возвращает true
```

<a id="sym-1550237"></a>

## FSessionManager::FindExpiredSessions

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 189 · function

```
void FSessionManager::FindExpiredSessions(const FDateTime & Now)
```

AST · строки 189–206

```
191 Объявляет — bool Dirty = false;
193 Цикл — for (TMap<FGuid, TSharedPtr<FSessionInfo> >::TIterator It(Sessions); It; ++It)
195   Если (Now > It.Value()->GetLastUpdateTime() + FTimespan::FromSeconds(10.0))
197     Вызывает It.RemoveCurrent()
198     Записывает в Dirty значение true
202 Если (Dirty)
204   Вызывает SessionsUpdatedDelegate.Broadcast()
```

<a id="sym-1550238"></a>

## FSessionManager::IsValidOwner

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 209 · function

```
bool FSessionManager::IsValidOwner(const FString & Owner)
```

AST · строки 209–225

```
211 Если (Owner == FPlatformProcess::UserName(false))
213   Возвращает true
216 Перебор — for (const auto& FilteredOwner : FilteredOwners)
218   Если (FilteredOwner == Owner)
220     Возвращает true
224 Возвращает false
```

<a id="sym-1550239"></a>

## FSessionManager::RefreshSessions

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 228 · function

```
void FSessionManager::RefreshSessions()
```

AST · строки 228–245

```
230 Объявляет — bool Dirty = false;
232 Цикл — for (TMap<FGuid, TSharedPtr<FSessionInfo> >::TIterator It(Sessions); It; ++It)
234   Если (!IsValidOwner(It.Value()->GetSessionOwner()))
236     Вызывает It.RemoveCurrent()
237     Записывает в Dirty значение true
241 Если (Dirty)
243   Вызывает SessionsUpdatedDelegate.Broadcast()
```

<a id="sym-1550240"></a>

## FSessionManager::SendPing

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 248 · function

```
void FSessionManager::SendPing()
```

AST · строки 248–259

```
250 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSessionmanager_SendPing)
252 Если (MessageEndpoint.IsValid())
254   Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FEngineServicePing>(), EMessageScope::Network)
255   Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FSessionServicePing>(FPlatformProcess::UserName(false)), EMessageScope::Network)
258 Записывает в LastPingTime значение FDateTime::UtcNow()
```

<a id="sym-1550241"></a>

## FSessionManager::HandleEnginePongMessage

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 265 · function

```
void FSessionManager::HandleEnginePongMessage(const FEngineServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 265–280

```
267 Если (!Message.SessionId.IsValid())
269   Завершает вызов без значения
273 Объявляет — TSharedPtr<FSessionInfo> Session = Sessions.FindRef(Message.SessionId);
275 Если (Session.IsValid())
277   Вызывает Session->UpdateFromMessage(Message, Context)
278   Вызывает SessionInstanceUpdatedDelegate.Broadcast()
```

<a id="sym-1550242"></a>

## FSessionManager::HandleLogReceived

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 283 · function

```
void FSessionManager::HandleLogReceived(const TSharedRef<ISessionInfo> & Session,const TSharedRef<ISessionInstanceInfo> & Instance,const TSharedRef<FSessionLogMessage> & Message)
```

AST · строки 283–289

```
285 Если (Session == SelectedSession)
287   Вызывает LogReceivedEvent.Broadcast(Session, Instance, Message)
```

<a id="sym-1550243"></a>

## FSessionManager::HandleSessionPongMessage

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 292 · function

```
void FSessionManager::HandleSessionPongMessage(const FSessionServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 292–334

```
294 Если (!Message.SessionId.IsValid())
296   Завершает вызов без значения
299 Если (!Message.Standalone && !IsValidOwner(Message.SessionOwner))
301   Завершает вызов без значения
304 Объявляет — auto MessageBus = MessageBusPtr.Pin();
306 Если (!MessageBus.IsValid())
308   Завершает вызов без значения
312 Объявляет — TSharedPtr<FSessionInfo>& Session = Sessions.FindOrAdd(Message.SessionId);
314 Если (Session.IsValid())
316   Если (Session->GetSessionOwner() != Message.SessionOwner)
318     Вызывает Session->UpdateFromMessage(Message, Context)
319     Вызывает SessionsUpdatedDelegate.Broadcast()
321   Иначе
323     Вызывает Session->UpdateFromMessage(Message, Context)
326 Иначе
328   Записывает в Session значение MakeShareable(new FSessionInfo(Message.SessionId, MessageBus.ToSharedRef()))
329   Вызывает Session->OnLogReceived().AddSP(this, &FSessionManager::HandleLogReceived)
330   Вызывает Session->UpdateFromMessage(Message, Context)
332   Вызывает SessionsUpdatedDelegate.Broadcast()
```

<a id="sym-1550244"></a>

## FSessionManager::HandleTicker

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 337 · function

```
bool FSessionManager::HandleTicker(float DeltaTime)
```

AST · строки 337–352

```
339 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FSessionmanager_HandleTicker)
341 Объявляет — FDateTime Now = FDateTime::UtcNow();
346 Если (Now >= LastPingTime + FTimespan::FromSeconds(PingInterval))
348   Вызывает SendPing()
351 Возвращает true
```

<a id="sym-1550245"></a>

## FSessionManager::GetInstance

Source/Runtime/SessionServices/Private/SessionManager.cpp, строка 354 · function

```
TSharedPtr<ISessionInstanceInfo> FSessionManager::GetInstance(const FGuid & Id) const
```

AST · строки 354–370

```
356 Перебор — for (const auto& SessionPair : Sessions)
358   Объявляет — const auto& Session = SessionPair.Value;
359   Объявляет — TArray<TSharedPtr<ISessionInstanceInfo>> Instances;
360   Вызывает Session->GetInstances(Instances)
361   Перебор — for (const auto& Instance : Instances)
363     Если (Instance->GetInstanceId() == Id)
365       Возвращает Instance
369 Возвращает nullptr
```

<a id="sym-1550246"></a>

## FSessionManager::FSessionManager

Source/Runtime/SessionServices/Private/SessionManager.h, строка 34 · prototype

```
FSessionManager::FSessionManager(const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550225)

Комментарий исходника

```
Creates and initializes a new instance.

@param InMessageBus The message bus to use.
```

<a id="sym-1550247"></a>

## FSessionManager::~FSessionManager

Source/Runtime/SessionServices/Private/SessionManager.h, строка 37 · prototype

```
FSessionManager::~FSessionManager()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550226)

Комментарий исходника

```
Destructor
```

<a id="sym-1550248"></a>

## FSessionManager::AddOwner

Source/Runtime/SessionServices/Private/SessionManager.h, строка 43 · prototype

```
void FSessionManager::AddOwner(const FString & InOwner)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550227)

<a id="sym-1550249"></a>

## FSessionManager::GetSelectedInstances

Source/Runtime/SessionServices/Private/SessionManager.h, строка 44 · prototype

```
const TArray<TSharedPtr<ISessionInstanceInfo>> & FSessionManager::GetSelectedInstances() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550228)

<a id="sym-1550250"></a>

## FSessionManager::GetSelectedSession

Source/Runtime/SessionServices/Private/SessionManager.h, строка 45 · prototype

```
const TSharedPtr<ISessionInfo> & FSessionManager::GetSelectedSession() const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550229)

<a id="sym-1550251"></a>

## FSessionManager::GetSessions

Source/Runtime/SessionServices/Private/SessionManager.h, строка 46 · prototype

```
void FSessionManager::GetSessions(TArray<TSharedPtr<ISessionInfo>> & OutSessions) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550230)

<a id="sym-1550252"></a>

## FSessionManager::IsInstanceSelected

Source/Runtime/SessionServices/Private/SessionManager.h, строка 47 · prototype

```
bool FSessionManager::IsInstanceSelected(const TSharedRef<ISessionInstanceInfo> & Instance) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550231)

<a id="sym-1550253"></a>

## FSessionManager::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionManager.h, строка 49 · function

```
FSessionManager::DECLARE_DERIVED_EVENT(FSessionManager,ISessionManager::FCanSelectSessionEvent,FCanSelectSessionEvent)
```

Границы Ctags · строки 49–53

```
52 Возвращает CanSelectSessionDelegate
```

<a id="sym-1550254"></a>

## FSessionManager::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionManager.h, строка 55 · function

```
FSessionManager::DECLARE_DERIVED_EVENT(FSessionManager,ISessionManager::FInstanceSelectionChangedEvent,FInstanceSelectionChangedEvent)
```

Границы Ctags · строки 55–59

```
58 Возвращает InstanceSelectionChangedDelegate
```

<a id="sym-1550255"></a>

## FSessionManager::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionManager.h, строка 61 · function

```
FSessionManager::DECLARE_DERIVED_EVENT(FSessionManager,ISessionManager::FLogReceivedEvent,FLogReceivedEvent)
```

Границы Ctags · строки 61–65

```
64 Возвращает LogReceivedEvent
```

<a id="sym-1550256"></a>

## FSessionManager::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/SessionManager.h, строка 67 · function

```
FSessionManager::DECLARE_DERIVED_EVENT(FSessionManager,ISessionManager::FSelectedSessionChangedEvent,FSelectedSessionChangedEvent)
```

Границы Ctags · строки 67–71

```
70 Возвращает SelectedSessionChangedEvent
```

<a id="sym-1550257"></a>

## FSessionManager::OnSessionsUpdated

Source/Runtime/SessionServices/Private/SessionManager.h, строка 73 · prototype

```
FSimpleMulticastDelegate & FSessionManager::OnSessionsUpdated()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550232)

<a id="sym-1550258"></a>

## FSessionManager::OnSessionInstanceUpdated

Source/Runtime/SessionServices/Private/SessionManager.h, строка 74 · prototype

```
FSimpleMulticastDelegate & FSessionManager::OnSessionInstanceUpdated()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550233)

<a id="sym-1550259"></a>

## FSessionManager::RemoveOwner

Source/Runtime/SessionServices/Private/SessionManager.h, строка 75 · prototype

```
void FSessionManager::RemoveOwner(const FString & InOwner)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550234)

<a id="sym-1550260"></a>

## FSessionManager::SelectSession

Source/Runtime/SessionServices/Private/SessionManager.h, строка 76 · prototype

```
bool FSessionManager::SelectSession(const TSharedPtr<ISessionInfo> & Session)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550235)

<a id="sym-1550261"></a>

## FSessionManager::SetInstanceSelected

Source/Runtime/SessionServices/Private/SessionManager.h, строка 77 · prototype

```
bool FSessionManager::SetInstanceSelected(const TSharedRef<ISessionInstanceInfo> & Instance,bool Selected)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550236)

<a id="sym-1550262"></a>

## FSessionManager::FindExpiredSessions

Source/Runtime/SessionServices/Private/SessionManager.h, строка 86 · prototype

```
void FSessionManager::FindExpiredSessions(const FDateTime & Now)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550237)

Комментарий исходника

```
Finds and removes sessions that haven't been updated in a while.

@param Now The current time.
```

<a id="sym-1550263"></a>

## FSessionManager::IsValidOwner

Source/Runtime/SessionServices/Private/SessionManager.h, строка 93 · prototype

```
bool FSessionManager::IsValidOwner(const FString & Owner)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550238)

Комментарий исходника

```
Checks whether the specified owner is valid.

@return true if the owner is valid, false otherwise.
```

<a id="sym-1550264"></a>

## FSessionManager::RefreshSessions

Source/Runtime/SessionServices/Private/SessionManager.h, строка 96 · prototype

```
void FSessionManager::RefreshSessions()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550239)

Комментарий исходника

```
Refresh the sessions based on the owner filter list.
```

<a id="sym-1550265"></a>

## FSessionManager::SendPing

Source/Runtime/SessionServices/Private/SessionManager.h, строка 99 · prototype

```
void FSessionManager::SendPing()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550240)

Комментарий исходника

```
Pings all sessions on the network.
```

<a id="sym-1550266"></a>

## FSessionManager::HandleEnginePongMessage

Source/Runtime/SessionServices/Private/SessionManager.h, строка 104 · prototype

```
void FSessionManager::HandleEnginePongMessage(const FEngineServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550241)

Комментарий исходника

```
Callback for handling FSessionServicePong messages.
```

<a id="sym-1550267"></a>

## FSessionManager::HandleLogReceived

Source/Runtime/SessionServices/Private/SessionManager.h, строка 107 · prototype

```
void FSessionManager::HandleLogReceived(const TSharedRef<ISessionInfo> & Session,const TSharedRef<ISessionInstanceInfo> & Instance,const TSharedRef<FSessionLogMessage> & Message)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550242)

Комментарий исходника

```
Callback received log entries.
```

<a id="sym-1550268"></a>

## FSessionManager::HandleSessionPongMessage

Source/Runtime/SessionServices/Private/SessionManager.h, строка 110 · prototype

```
void FSessionManager::HandleSessionPongMessage(const FSessionServicePong & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550243)

Комментарий исходника

```
Callback for handling FSessionServicePong messages.
```

<a id="sym-1550269"></a>

## FSessionManager::HandleTicker

Source/Runtime/SessionServices/Private/SessionManager.h, строка 113 · prototype

```
bool FSessionManager::HandleTicker(float DeltaTime)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550244)

Комментарий исходника

```
Callback for ticks from the ticker.
```

<a id="sym-1550270"></a>

## FSessionManager::GetInstance

Source/Runtime/SessionServices/Private/SessionManager.h, строка 115 · prototype

```
TSharedPtr<ISessionInstanceInfo> FSessionManager::GetInstance(const FGuid & Id) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550245)

<a id="sym-1550271"></a>

## FSessionService::FSessionService

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 14 · function

```
FSessionService::FSessionService(const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

AST · строки 14–17

```
15 Инициализирует — : MessageBusPtr(InMessageBus) , IsInSendLog(false)
17 Пустое тело функции.
```

<a id="sym-1550272"></a>

## FSessionService::~FSessionService

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 20 · function

```
FSessionService::~FSessionService()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 20–23

```
22 Вызывает Stop()
```

<a id="sym-1550273"></a>

## FSessionService::Start

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 29 · function

```
bool FSessionService::Start()
```

AST · строки 29–53

```
31 Объявляет — auto MessageBus = MessageBusPtr.Pin();
33 Если (!MessageBus.IsValid())
35   Возвращает false
39 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FSessionService", MessageBus.ToSharedRef()) .Handling<FSessionServiceLogSubscribe>(this, &FSessionService::HandleSessionLogSubscribeMessage) .Handling<FSessionServiceLogUnsubscribe>(this, &FSessionService::HandleSessionLogUnsubscribeMessage) .Handling<FSessionServicePing>(this, &FSessionService::HandleSessionPingMessage)
44 Если (!MessageEndpoint.IsValid())
46   Возвращает false
49 Вызывает MessageEndpoint->Subscribe<FSessionServicePing>()
50 Вызывает GLog->AddOutputDevice(this)
52 Возвращает true
```

<a id="sym-1550274"></a>

## FSessionService::Stop

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 56 · function

```
void FSessionService::Stop()
```

AST · строки 56–63

```
58 Если (IsRunning())
60   Вызывает GLog->RemoveOutputDevice(this)
61   Вызывает MessageEndpoint.Reset()
```

<a id="sym-1550275"></a>

## FSessionService::SendLog

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 69 · function

```
void FSessionService::SendLog(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

AST · строки 69–97

```
71 Если (!MessageEndpoint.IsValid())
73   Завершает вызов без значения
76 Объявляет — FScopeLock Lock(&LogSubscribersLock);
79 Если (!IsInSendLog)
81   Объявляет — TGuardValue<bool> Guard(IsInSendLog, true);
83   Если (LogSubscribers.Num() > 0)
85     Вызывает MessageEndpoint->Send( FMessageEndpoint::MakeMessage<FSessionServiceLog>( Category, Data, FApp::GetInstanceId(), FPlatformTime::Seconds() - GStartTime, Verbosity ), LogSubscribers )
```

<a id="sym-1550276"></a>

## FSessionService::SendNotification

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 100 · function

```
void FSessionService::SendNotification(const TCHAR * NotificationText,const FMessageAddress & Recipient)
```

AST · строки 100–117

```
102 Если (!MessageEndpoint.IsValid())
104   Завершает вызов без значения
107 Вызывает MessageEndpoint->Send( FMessageEndpoint::MakeMessage<FSessionServiceLog>( FName("RemoteSession"), NotificationText, FApp::GetInstanceId(), FPlatformTime::Seconds() - GStartTime, ELogVerbosity::Display ), Recipient )
```

<a id="sym-1550277"></a>

## FSessionService::SendPong

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 120 · function

```
void FSessionService::SendPong(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & UserName)
```

AST · строки 120–142

```
122 Если (!MessageEndpoint.IsValid())
124   Завершает вызов без значения
127 Объявляет — FSessionServicePong* Message = FMessageEndpoint::MakeMessage<FSessionServicePong>();
129 Записывает в Message->Authorized значение FApp::IsAuthorizedUser(UserName)
130 Записывает в Message->BuildDate значение FApp::GetBuildDate()
131 Записывает в Message->DeviceName значение FPlatformProcess::ComputerName()
132 Записывает в Message->InstanceId значение FApp::GetInstanceId()
133 Записывает в Message->InstanceName значение FApp::GetInstanceName()
134 Записывает в Message->PlatformName значение FPlatformProperties::PlatformName()
135 Записывает в Message->SessionId значение FApp::GetSessionId()
136 Записывает в Message->SessionName значение FApp::GetSessionName()
137 Записывает в Message->SessionOwner значение FApp::GetSessionOwner()
138 Записывает в Message->Standalone значение FApp::IsStandalone()
141 Вызывает MessageEndpoint->Send(Message, Context->GetSender())
```

<a id="sym-1550278"></a>

## FSessionService::HandleMessageEndpointShutdown

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 148 · function

```
void FSessionService::HandleMessageEndpointShutdown()
```

Передаёт управление MessageEndpoint.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 148–151

```
150 Вызывает MessageEndpoint.Reset()
```

<a id="sym-1550279"></a>

## FSessionService::HandleSessionLogSubscribeMessage

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 154 · function

```
void FSessionService::HandleSessionLogSubscribeMessage(const FSessionServiceLogSubscribe & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 154–158

```
156 Объявляет — FScopeLock Lock(&LogSubscribersLock);
157 Вызывает LogSubscribers.AddUnique(Context->GetSender())
```

<a id="sym-1550280"></a>

## FSessionService::HandleSessionLogUnsubscribeMessage

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 161 · function

```
void FSessionService::HandleSessionLogUnsubscribeMessage(const FSessionServiceLogUnsubscribe & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

AST · строки 161–165

```
163 Объявляет — FScopeLock Lock(&LogSubscribersLock);
164 Вызывает LogSubscribers.Remove(Context->GetSender())
```

<a id="sym-1550281"></a>

## FSessionService::HandleSessionPingMessage

Source/Runtime/SessionServices/Private/SessionService.cpp, строка 168 · function

```
void FSessionService::HandleSessionPingMessage(const FSessionServicePing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

Передаёт управление SendPong с аргументами Context, Message.UserName. Сам вызов записан как отдельная инструкция.

AST · строки 168–171

```
170 Вызывает SendPong(Context, Message.UserName)
```

<a id="sym-1550282"></a>

## FSessionService::FSessionService

Source/Runtime/SessionServices/Private/SessionService.h, строка 30 · prototype

```
FSessionService::FSessionService(const TSharedRef<IMessageBus,ESPMode::ThreadSafe> & InMessageBus)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550271)

Комментарий исходника

```
Creates and initializes a new instance.

@param InMessageBus The message bus to use.
```

<a id="sym-1550283"></a>

## FSessionService::~FSessionService

Source/Runtime/SessionServices/Private/SessionService.h, строка 33 · prototype

```
FSessionService::~FSessionService()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550272)

Комментарий исходника

```
Virtual destructor.
```

<a id="sym-1550284"></a>

## FSessionService::Serialize

Source/Runtime/SessionServices/Private/SessionService.h, строка 39 · function

```
void FSessionService::Serialize(const TCHAR * Data,ELogVerbosity::Type Verbosity,const class FName & Category)
```

Передаёт управление SendLog с аргументами Data, Verbosity, Category. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SendLog(Data, Verbosity, Category)
```

<a id="sym-1550285"></a>

## FSessionService::IsRunning

Source/Runtime/SessionServices/Private/SessionService.h, строка 48 · function

```
bool FSessionService::IsRunning()
```

Возвращает результат MessageEndpoint.IsValid без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 48–51

```
50 Возвращает MessageEndpoint.IsValid()
```

<a id="sym-1550286"></a>

## FSessionService::Start

Source/Runtime/SessionServices/Private/SessionService.h, строка 53 · prototype

```
bool FSessionService::Start()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550273)

<a id="sym-1550287"></a>

## FSessionService::Stop

Source/Runtime/SessionServices/Private/SessionService.h, строка 54 · prototype

```
void FSessionService::Stop()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550274)

<a id="sym-1550288"></a>

## FSessionService::SendLog

Source/Runtime/SessionServices/Private/SessionService.h, строка 65 · prototype

```
void FSessionService::SendLog(const TCHAR * Data,ELogVerbosity::Type Verbosity=ELogVerbosity::Log,const class FName & Category="Log")
```

[Разбор связанной реализации](symbols-1551.md#sym-1550275)

Комментарий исходника

```
Sends a log message to subscribed recipients.

@param Data The log message data.
@param Verbosity The verbosity type.
@param Category The log category.
```

<a id="sym-1550289"></a>

## FSessionService::SendNotification

Source/Runtime/SessionServices/Private/SessionService.h, строка 73 · prototype

```
void FSessionService::SendNotification(const TCHAR * NotificationText,const FMessageAddress & Recipient)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550276)

Комментарий исходника

```
Sends a notification to the specified recipient.

@param NotificationText The notification text.
@param Recipient The recipient's message address.
```

<a id="sym-1550290"></a>

## FSessionService::SendPong

Source/Runtime/SessionServices/Private/SessionService.h, строка 81 · prototype

```
void FSessionService::SendPong(const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context,const FString & UserName)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550277)

Комментарий исходника

```
Publishes a ping response.

@param Context The context of the received Ping message.
@param UserName The name of the user that sent the ping.
```

<a id="sym-1550291"></a>

## FSessionService::HandleMessageEndpointShutdown

Source/Runtime/SessionServices/Private/SessionService.h, строка 86 · prototype

```
void FSessionService::HandleMessageEndpointShutdown()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550278)

Комментарий исходника

```
Handles message bus shutdowns.
```

<a id="sym-1550292"></a>

## FSessionService::HandleSessionLogSubscribeMessage

Source/Runtime/SessionServices/Private/SessionService.h, строка 89 · prototype

```
void FSessionService::HandleSessionLogSubscribeMessage(const FSessionServiceLogSubscribe & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550279)

Комментарий исходника

```
Handles FSessionServiceLogSubscribe messages.
```

<a id="sym-1550293"></a>

## FSessionService::HandleSessionLogUnsubscribeMessage

Source/Runtime/SessionServices/Private/SessionService.h, строка 92 · prototype

```
void FSessionService::HandleSessionLogUnsubscribeMessage(const FSessionServiceLogUnsubscribe & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550280)

Комментарий исходника

```
Handles FSessionServiceLogUnsubscribe messages.
```

<a id="sym-1550294"></a>

## FSessionService::HandleSessionPingMessage

Source/Runtime/SessionServices/Private/SessionService.h, строка 95 · prototype

```
void FSessionService::HandleSessionPingMessage(const FSessionServicePing & Message,const TSharedRef<IMessageContext,ESPMode::ThreadSafe> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550281)

Комментарий исходника

```
Handles FSessionServicePing messages.
```

<a id="sym-1550295"></a>

## FSessionServicesModule::FSessionServicesModule

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 27 · function

```
FSessionServicesModule::FSessionServicesModule()
```

AST · строки 27–30

```
28 Инициализирует — : SessionManager(nullptr) , SessionService(nullptr)
30 Пустое тело функции.
```

<a id="sym-1550296"></a>

## FSessionServicesModule::Exec_Runtime

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 36 · function

```
bool FSessionServicesModule::Exec_Runtime(UWorld * InWorld,const TCHAR * Cmd,FOutputDevice & Ar)
```

AST · строки 36–89

```
38 Если (!FParse::Command(&Cmd, TEXT("SESSION")))
40   Возвращает false
43 Если (FParse::Command(&Cmd, TEXT("AUTH")))
45   Вызывает FApp::AuthorizeUser(FParse::Token(Cmd, false))
47 Иначе
47   Если (FParse::Command(&Cmd, TEXT("DENY")))
49     Вызывает FApp::DenyUser(FParse::Token(Cmd, false))
51   Иначе
51     Если (FParse::Command(&Cmd, TEXT("DENYALL")))
53       Вызывает FApp::DenyAllUsers()
55     Иначе
55       Если (FParse::Command(&Cmd, TEXT("STATUS")))
57         Объявляет — const FCoreTexts& CoreTexts = FCoreTexts::Get();
59         Вызывает Ar.Logf(TEXT("Instance ID: %s"), *FApp::GetInstanceId().ToString())
60         Вызывает Ar.Logf(TEXT("Instance Name: %s"), *FApp::GetInstanceName())
61         Вызывает Ar.Logf(TEXT("Session ID: %s"), *FApp::GetSessionId().ToString())
62         Вызывает Ar.Logf(TEXT("Session Name: %s"), *FApp::GetSessionName())
63         Вызывает Ar.Logf(TEXT("Session Owner: %s"), *FApp::GetSessionOwner())
64         Вызывает Ar.Logf(TEXT("Standalone: %s"), FApp::IsStandalone() ? *CoreTexts.Yes.ToString() : *CoreTexts.No.ToString())
66       Иначе
66         Если (FParse::Command(&Cmd, TEXT("SETNAME")))
68           Вызывает FApp::SetSessionName(FParse::Token(Cmd, false))
70         Иначе
70           Если (FParse::Command(&Cmd, TEXT("SETOWNER")))
72             Вызывает FApp::SetSessionOwner(FParse::Token(Cmd, false))
74           Иначе
77             Вызывает Ar.Log(TEXT("Usage: SESSION <Command>"))
78             Вызывает Ar.Log(TEXT(""))
79             Вызывает Ar.Log(TEXT("Command"))
80             Вызывает Ar.Log(TEXT("    AUTH <UserName> = Authorize a user to interact with this instance"))
81             Вызывает Ar.Log(TEXT("    DENY <UserName> = Unauthorize a user from interacting with this instance"))
82             Вызывает Ar.Log(TEXT("    DENYALL = Removes all authorized session users"))
83             Вызывает Ar.Log(TEXT("    SETNAME <Name> = Sets the name of this instance"))
84             Вызывает Ar.Log(TEXT("    SETOWNER <Owner> = Sets the name of the owner of this instance"))
85             Вызывает Ar.Log(TEXT("    STATUS = Displays the status of this application session"))
88 Возвращает true
```

<a id="sym-1550297"></a>

## FSessionServicesModule::GetSessionManager

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 95 · function

```
TSharedPtr<ISessionManager> FSessionServicesModule::GetSessionManager()
```

AST · строки 95–103

```
97 Если (!SessionManager.IsValid() && MessageBusPtr.IsValid())
99   Записывает в SessionManager значение MakeShareable(new FSessionManager(MessageBusPtr.Pin().ToSharedRef()))
102 Возвращает SessionManager
```

<a id="sym-1550298"></a>

## FSessionServicesModule::GetSessionService

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 105 · function

```
TSharedPtr<ISessionService> FSessionServicesModule::GetSessionService()
```

AST · строки 105–113

```
107 Если (!SessionService.IsValid() && MessageBusPtr.IsValid())
109   Записывает в SessionService значение MakeShareable(new FSessionService(MessageBusPtr.Pin().ToSharedRef()))
112 Возвращает SessionService
```

<a id="sym-1550299"></a>

## FSessionServicesModule::GetTraceController

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 115 · function

```
TSharedPtr<ITraceController> FSessionServicesModule::GetTraceController()
```

AST · строки 115–123

```
117 Если (!TraceController.IsValid() && MessageBusPtr.IsValid())
119   Записывает в TraceController значение MakeShareable(new FTraceController(MessageBusPtr.Pin().ToSharedRef()))
122 Возвращает TraceController
```

<a id="sym-1550300"></a>

## FSessionServicesModule::StartupModule

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 129 · function

```
void FSessionServicesModule::StartupModule()
```

AST · строки 129–132

```
131 Записывает в MessageBusPtr значение IMessagingModule::Get().GetDefaultBus()
```

<a id="sym-1550301"></a>

## FSessionServicesModule::ShutdownModule

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 134 · function

```
void FSessionServicesModule::ShutdownModule()
```

AST · строки 134–139

```
136 Вызывает TraceController.Reset()
137 Вызывает SessionManager.Reset()
138 Вызывает SessionService.Reset()
```

<a id="sym-1550302"></a>

## IMPLEMENT_MODULE

Source/Runtime/SessionServices/Private/SessionServicesModule.cpp, строка 157 · prototype

```
IMPLEMENT_MODULE(FSessionServicesModule,SessionServices)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1550303"></a>

## FTraceController::FTraceController

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 11 · function

```
FTraceController::FTraceController(const TSharedRef<IMessageBus> & InMessageBus)
```

AST · строки 11–21

```
12 Инициализирует — : MessageBus(InMessageBus)
14 Записывает в MessageEndpoint значение FMessageEndpoint::Builder("FTraceController", InMessageBus) .Handling<FTraceControlDiscovery>(this, &FTraceController::OnDiscoveryResponse) .Handling<FTraceControlStatus>(this, &FTraceController::OnStatus) .Handling<FTraceControlSettings>(this, &FTraceController::OnSettings) .Handling<FTraceControlChannelsDesc>(this, &FTraceController::OnChannelsDesc) .Handling<FTraceControlChannelsStatus>(this, &FTraceController::OnChannelsStatus) .NotificationHandling(FOnBusNotification::CreateRaw(this, &FTraceController::OnNotification))
```

<a id="sym-1550304"></a>

## FTraceController::~FTraceController

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 23 · function

```
FTraceController::~FTraceController()
```

AST · строки 23–25

```
24 Пустое тело функции.
```

<a id="sym-1550305"></a>

## FTraceController::SendDiscoveryRequest

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 27 · function

```
void FTraceController::SendDiscoveryRequest(const FGuid & SessionId,const FGuid & InstanceId) const
```

AST · строки 27–33

```
29 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlDiscoveryPing>();
30 Записывает в Message->SessionId значение SessionId
31 Записывает в Message->InstanceId значение InstanceId
32 Вызывает MessageEndpoint->Publish<FTraceControlDiscoveryPing>(Message)
```

<a id="sym-1550306"></a>

## FTraceController::SendDiscoveryRequest

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 35 · function

```
void FTraceController::SendDiscoveryRequest()
```

AST · строки 35–39

```
37 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlDiscoveryPing>();
38 Вызывает MessageEndpoint->Publish<FTraceControlDiscoveryPing>(Message)
```

<a id="sym-1550307"></a>

## FTraceController::SendStatusUpdateRequest

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 41 · function

```
void FTraceController::SendStatusUpdateRequest()
```

AST · строки 41–44

```
43 Вызывает MessageEndpoint->Publish(FMessageEndpoint::MakeMessage<FTraceControlStatusPing>())
```

<a id="sym-1550308"></a>

## FTraceController::SendChannelUpdateRequest

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 46 · function

```
void FTraceController::SendChannelUpdateRequest()
```

AST · строки 46–56

```
48 Объявляет — FReadScopeLock _(InstancesLock);
50 Перебор — for (const auto& Instance : Instances)
52   Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlChannelsPing>();
53   Записывает в Message->KnownChannelCount значение uint32(Instance.Value.Status.Channels.Num())
54   Вызывает MessageEndpoint->Send(Message, Instance.Key)
```

<a id="sym-1550309"></a>

## FTraceController::SendSettingsUpdateRequest

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 58 · function

```
void FTraceController::SendSettingsUpdateRequest()
```

AST · строки 58–64

```
60 Перебор — for (const auto& Instance : Instances)
62   Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTraceControlSettingsPing>(), Instance.Key)
```

<a id="sym-1550310"></a>

## FTraceController::OnNotification

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 66 · function

```
void FTraceController::OnNotification(const FMessageBusNotification & Event)
```

AST · строки 66–78

```
68 Если (Event.NotificationType == EMessageBusNotification::Unregistered)
72   Объявляет — FWriteScopeLock _(InstancesLock);
73   Если (Instances.Remove(Event.RegistrationAddress) > 0)
75     Записывает в InstanceToAddress значение InstanceToAddress.FilterByPredicate([&](auto It) { return It.Value != Event.RegistrationAddress; } )
```

<a id="sym-1550311"></a>

## FTraceController::OnNotification::__anon1d7e65dd0102

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 75 · function

```
FTraceController::OnNotification::__anon1d7e65dd0102(auto It)
```

Лямбда AST · строки 75–75

```
75 Захват лямбды — [&]
75 Возвращает It.Value != Event.RegistrationAddress
```

<a id="sym-1550312"></a>

## FTraceController::OnDiscoveryResponse

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 80 · function

```
void FTraceController::OnDiscoveryResponse(const FTraceControlDiscovery & Message,const TSharedRef<IMessageContext> & Context)
```

AST · строки 80–110

```
82 Объявляет — FWriteScopeLock _(InstancesLock);
86 Объявляет — TSharedPtr<IMessageBus> Bus = MessageBus.Pin();
87 Если (!Bus)
89   Завершает вызов без значения
92 Объявляет — FTracingInstance* Instance = Instances.Find(Context->GetSender());
93 Если (!Instance)
96   Записывает в Instance значение &Instances.Emplace(Context->GetSender(), {Bus.ToSharedRef(), Context->GetSender(), this})
97   Вызывает InstanceToAddress.Add(Message.InstanceId, Context->GetSender())
100 Вызывает UpdateStatus(Message, Instance->Status)
104 Записывает в Instance->Status.SessionId значение Message.SessionId
105 Записывает в Instance->Status.InstanceId значение Message.InstanceId
106 Записывает в Instance->LastMessageTimestamp значение FDateTime::Now()
108 Объявляет — FTraceStatus::EUpdateType UpdateType = FTraceStatus::EUpdateType::ChannelsDesc | FTraceStatus::EUpdateType::ChannelsStatus | FTraceStatus::EUpdateType::Status;
109 Вызывает StatusReceivedEvent.Broadcast(Instance->Status, UpdateType, Instance->Commands)
```

<a id="sym-1550313"></a>

## FTraceController::OnStatus

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 112 · function

```
void FTraceController::OnStatus(const FTraceControlStatus & Message,const TSharedRef<IMessageContext> & Context)
```

AST · строки 112–125

```
114 Объявляет — FWriteScopeLock _(InstancesLock);
116 Если (FTracingInstance* Instance = Instances.Find(Context->GetSender()))
118   Записывает в Instance->LastMessageTimestamp значение FDateTime::Now()
120   Объявляет — FTraceStatus& Status = Instance->Status;
121   Вызывает UpdateStatus(Message, Status)
123   Вызывает StatusReceivedEvent.Broadcast(Status, FTraceStatus::EUpdateType::Status, Instance->Commands)
```

<a id="sym-1550314"></a>

## FTraceController::OnChannelsDesc

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 127 · function

```
void FTraceController::OnChannelsDesc(const FTraceControlChannelsDesc & Message,const TSharedRef<IMessageContext> & Context)
```

AST · строки 127–163

```
129 Объявляет — FWriteScopeLock _(InstancesLock);
131 Объявляет — const auto Instance = Instances.Find(Context->GetSender());
133 Если (!Instance)
135   Завершает вызов без значения
138 Записывает в Instance->LastMessageTimestamp значение FDateTime::Now()
140 Объявляет — FTraceStatus& Status = Instance->Status;
141 Вызывает check(Message.Channels.Num() == Message.Ids.Num() && Message.Channels.Num() == Message.Descriptions.Num())
142 Объявляет — const int32 Count = Message.Channels.Num();
143 Цикл — for(int32 Index = 0; Index < Count; ++Index)
145   Объявляет — const uint32 Id = Message.Ids[Index];
146   Если (Status.Channels.Contains(Id))
148     Переходит к следующей итерации — continue;
151   Объявляет — FTraceStatus::FChannel& NewChannel = Status.Channels.Add(Id);
152   Записывает в NewChannel.Name значение Message.Channels[Index]
153   Записывает в NewChannel.Description значение Message.Descriptions[Index]
154   Записывает в NewChannel.Id значение Id
155   Записывает в NewChannel.bEnabled значение false
156   Записывает в NewChannel.bReadOnly значение Message.ReadOnlyIds.Contains(Id)
158   Вызывает StatusReceivedEvent.Broadcast(Status, FTraceStatus::EUpdateType::ChannelsDesc, Instance->Commands)
162 Вызывает Instance->Commands.OnChannelsDesc(Message)
```

<a id="sym-1550315"></a>

## FTraceController::OnChannelsStatus

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 165 · function

```
void FTraceController::OnChannelsStatus(const FTraceControlChannelsStatus & Message,const TSharedRef<IMessageContext> & Context)
```

AST · строки 165–181

```
167 Объявляет — FWriteScopeLock _(InstancesLock);
169 Если (const auto Instance = Instances.Find(Context->GetSender()))
171   Записывает в Instance->LastMessageTimestamp значение FDateTime::Now()
173   Объявляет — FTraceStatus& Status = Instance->Status;
174   Перебор — for (auto& [Id, Channel] : Status.Channels)
176     Записывает в Channel.bEnabled значение Message.EnabledIds.Contains(Id)
179   Вызывает StatusReceivedEvent.Broadcast(Status, FTraceStatus::EUpdateType::ChannelsStatus, Instance->Commands)
```

<a id="sym-1550316"></a>

## FTraceController::OnSettings

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 183 · function

```
void FTraceController::OnSettings(const FTraceControlSettings & Message,const TSharedRef<IMessageContext> & Context)
```

AST · строки 183–208

```
185 Объявляет — FWriteScopeLock _(InstancesLock);
187 Если (const auto Instance = Instances.Find(Context->GetSender()))
189   Записывает в Instance->LastMessageTimestamp значение FDateTime::Now()
191   Объявляет — FTraceStatus& Status = Instance->Status;
192   Объявляет — FTraceStatus::FSettings& Settings = Status.Settings;
193   Записывает в Settings.bUseImportantCache значение Message.bUseImportantCache
194   Записывает в Settings.bUseWorkerThread значение Message.bUseWorkerThread
195   Записывает в Settings.TailSizeBytes значение Message.TailSizeBytes
196   Вызывает Algo::Transform(Message.Capabilities, Settings.Capabilities, [](const FTraceCapability& In) { return FTraceStatus::FCapability { In.Name }; })
200   Вызывает Settings.ChannelPresets.Empty()
201   Перебор — for (const FTraceChannelPreset& Preset : Message.ChannelPresets)
203     Вызывает Settings.ChannelPresets.Add(FTraceStatus::FChannelPreset(Preset.Name, Preset.ChannelList, Preset.bIsReadOnly))
206   Вызывает StatusReceivedEvent.Broadcast(Status, FTraceStatus::EUpdateType::Settings, Instance->Commands)
```

<a id="sym-1550317"></a>

## FTraceController::OnSettings::__anon1d7e65dd0202

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 196 · function

```
FTraceController::OnSettings::__anon1d7e65dd0202(const FTraceCapability& In)
```

Лямбда AST · строки 196–198

```
196 Захват лямбды — []
197 Возвращает FTraceStatus::FCapability { In.Name }
```

<a id="sym-1550318"></a>

## FTraceController::OnSecureResponse

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 210 · function

```
void FTraceController::OnSecureResponse(const FTraceControlSecureResponse & Message,const TSharedRef<IMessageContext> & Context)
```

AST · строки 210–230

```
212 Объявляет — FWriteScopeLock _(InstancesLock);
214 Если (const auto Instance = Instances.Find(Context->GetSender()))
216   Объявляет — FSecureConnection Connection;
217   Записывает в Connection.Host значение Message.Host
218   Записывает в Connection.Port значение Message.Port
219   Записывает в Connection.AuthorizationToken значение Message.AuthorizationToken
220   Если (Message.Mode == ETraceSecureMode::SelfSignedCertAndAuthToken)
222     Записывает в Connection.CertificateAuthority значение Message.CertificateAuthority
224   Иначе
224     Если (Message.Mode == ETraceSecureMode::AuthToken)
226       Записывает в Connection.Identity значение Message.Identity
228   Вызывает SecureResponse.Broadcast(Instance->Status, Connection)
```

<a id="sym-1550319"></a>

## FTraceController::HasAvailableInstance

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 232 · function

```
bool FTraceController::HasAvailableInstance(const FGuid & InstanceId)
```

Возвращает результат InstanceToAddress.Contains с аргументами InstanceId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 232–235

```
234 Возвращает InstanceToAddress.Contains(InstanceId)
```

<a id="sym-1550320"></a>

## FTraceController::IsActive

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 237 · function

```
bool FTraceController::IsActive(FGuid InstanceId,double TimeoutSec) const
```

AST · строки 237–248

```
239 Если (const auto& InstanceAddress = InstanceToAddress.Find(InstanceId))
241   Если (auto* Instance = Instances.Find(*InstanceAddress))
243     Возвращает (FDateTime::Now() - Instance->LastMessageTimestamp).GetTotalSeconds() <= TimeoutSec
247 Возвращает false
```

<a id="sym-1550321"></a>

## FTraceController::HasCapability

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 250 · function

```
bool FTraceController::HasCapability(FGuid InstanceId,FStringView Name)
```

AST · строки 250–267

```
252 Объявляет — FReadScopeLock _(InstancesLock);
253 Если (const auto& InstanceAddress = InstanceToAddress.Find(InstanceId))
255   Если (auto* Instance = Instances.Find(*InstanceAddress))
257     Перебор — for (const auto& Capability : Instance->Status.Settings.Capabilities)
259       Если (Name.Equals(Capability.Name, ESearchCase::IgnoreCase))
261         Возвращает true
266 Возвращает false
```

<a id="sym-1550322"></a>

## FTraceController::UpdateStatus

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 269 · function

```
void FTraceController::UpdateStatus(const FTraceControlStatus & Message,FTraceStatus & Status)
```

AST · строки 269–285

```
271 Записывает в Status.TraceSystemStatus значение static_cast<FTraceStatus::ETraceSystemStatus>(Message.TraceSystemStatus)
272 Записывает в Status.StatusTimestamp значение Message.StatusTimestamp
273 Записывает в Status.bIsTracing значение Message.bIsTracing
274 Записывает в Status.Endpoint значение Message.Endpoint
275 Записывает в Status.SessionGuid значение Message.SessionGuid
276 Записывает в Status.TraceGuid значение Message.TraceGuid
277 Записывает в Status.bIsPaused значение Message.bIsPaused
278 Записывает в Status.bAreStatNamedEventsEnabled значение Message.bAreStatNamedEventsEnabled
279 Записывает в Status.Stats.BytesSent значение Message.BytesSent
280 Записывает в Status.Stats.MemoryUsed значение Message.MemoryUsed
281 Записывает в Status.Stats.BytesTraced значение Message.BytesTraced
282 Записывает в Status.Stats.CacheAllocated значение Message.CacheAllocated
283 Записывает в Status.Stats.CacheUsed значение Message.CacheUsed
284 Записывает в Status.Stats.CacheWaste значение Message.CacheWaste
```

<a id="sym-1550323"></a>

## FTraceController::WithInstance

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 287 · function

```
void FTraceController::WithInstance(FGuid InstanceId,FCallback Func)
```

AST · строки 287–297

```
289 Объявляет — FReadScopeLock _(InstancesLock);
290 Если (const auto& InstanceAddress = InstanceToAddress.Find(InstanceId))
292   Если (auto* Instance = Instances.Find(*InstanceAddress))
294     Вызывает Func(Instance->Status, Instance->Commands)
```

<a id="sym-1550324"></a>

## FTraceController::FTracingInstance::FTracingInstance

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 299 · function

```
FTraceController::FTracingInstance::FTracingInstance(const TSharedRef<IMessageBus> & InMessageBus,FMessageAddress InService,FTraceController * Controller)
```

Границы Ctags · строки 299–303

```
302 Пустое тело функции.
```

<a id="sym-1550325"></a>

## ITraceController::Create

Source/Runtime/SessionServices/Private/TraceController.cpp, строка 305 · function

```
TSharedPtr<ITraceController> ITraceController::Create(TSharedPtr<IMessageBus> & InBus)
```

AST · строки 305–308

```
307 Возвращает MakeShareable(new FTraceController(InBus.ToSharedRef()))
```

<a id="sym-1550326"></a>

## FTraceController::FTraceController

Source/Runtime/SessionServices/Private/TraceController.h, строка 23 · prototype

```
FTraceController::FTraceController(const TSharedRef<IMessageBus> & InMessageBus)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550303)

<a id="sym-1550327"></a>

## FTraceController::SendDiscoveryRequest

Source/Runtime/SessionServices/Private/TraceController.h, строка 27 · prototype

```
void FTraceController::SendDiscoveryRequest(const FGuid & SessionId,const FGuid & InstanceId) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550305)

<a id="sym-1550328"></a>

## FTraceController::SendDiscoveryRequest

Source/Runtime/SessionServices/Private/TraceController.h, строка 28 · prototype

```
void FTraceController::SendDiscoveryRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550306)

<a id="sym-1550329"></a>

## FTraceController::SendStatusUpdateRequest

Source/Runtime/SessionServices/Private/TraceController.h, строка 29 · prototype

```
void FTraceController::SendStatusUpdateRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550307)

<a id="sym-1550330"></a>

## FTraceController::SendChannelUpdateRequest

Source/Runtime/SessionServices/Private/TraceController.h, строка 30 · prototype

```
void FTraceController::SendChannelUpdateRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550308)

<a id="sym-1550331"></a>

## FTraceController::SendSettingsUpdateRequest

Source/Runtime/SessionServices/Private/TraceController.h, строка 31 · prototype

```
void FTraceController::SendSettingsUpdateRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550309)

<a id="sym-1550332"></a>

## FTraceController::HasAvailableInstance

Source/Runtime/SessionServices/Private/TraceController.h, строка 32 · prototype

```
bool FTraceController::HasAvailableInstance(const FGuid & InstanceId)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550319)

<a id="sym-1550333"></a>

## FTraceController::IsActive

Source/Runtime/SessionServices/Private/TraceController.h, строка 33 · prototype

```
bool FTraceController::IsActive(FGuid InstanceId,double TimeoutSec=5.0f) const
```

[Разбор связанной реализации](symbols-1551.md#sym-1550320)

<a id="sym-1550334"></a>

## FTraceController::HasCapability

Source/Runtime/SessionServices/Private/TraceController.h, строка 34 · prototype

```
bool FTraceController::HasCapability(FGuid InstanceId,FStringView Name)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550321)

<a id="sym-1550335"></a>

## FTraceController::WithInstance

Source/Runtime/SessionServices/Private/TraceController.h, строка 35 · prototype

```
void FTraceController::WithInstance(FGuid InstanceId,FCallback Func)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550323)

<a id="sym-1550336"></a>

## FTraceController::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/TraceController.h, строка 37 · prototype

```
FTraceController::DECLARE_DERIVED_EVENT(FTraceController,ITraceController::FStatusReceivedEvent,FStatusReceivedEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1550337"></a>

## FTraceController::OnStatusReceived

Source/Runtime/SessionServices/Private/TraceController.h, строка 38 · function

```
FStatusReceivedEvent & FTraceController::OnStatusReceived()
```

Границы Ctags · строки 38–41

```
40 Возвращает StatusReceivedEvent
```

<a id="sym-1550338"></a>

## FTraceController::DECLARE_DERIVED_EVENT

Source/Runtime/SessionServices/Private/TraceController.h, строка 43 · prototype

```
FTraceController::DECLARE_DERIVED_EVENT(FTraceController,ITraceController::FSecureResponseEvent,FSecureResponseEvent)
```

[Одноимённые определения макроса](macros.md#macro-266)

<a id="sym-1550339"></a>

## FTraceController::OnSecureResponse

Source/Runtime/SessionServices/Private/TraceController.h, строка 44 · function

```
FSecureResponseEvent & FTraceController::OnSecureResponse()
```

Границы Ctags · строки 44–47

```
46 Возвращает SecureResponse
```

<a id="sym-1550340"></a>

## FTraceController::OnNotification

Source/Runtime/SessionServices/Private/TraceController.h, строка 50 · prototype

```
void FTraceController::OnNotification(const FMessageBusNotification & MessageBusNotification)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550310)

Комментарий исходника

```
Message handlers
```

<a id="sym-1550341"></a>

## FTraceController::OnDiscoveryResponse

Source/Runtime/SessionServices/Private/TraceController.h, строка 51 · prototype

```
void FTraceController::OnDiscoveryResponse(const FTraceControlDiscovery & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550312)

<a id="sym-1550342"></a>

## FTraceController::OnStatus

Source/Runtime/SessionServices/Private/TraceController.h, строка 52 · prototype

```
void FTraceController::OnStatus(const FTraceControlStatus & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550313)

<a id="sym-1550343"></a>

## FTraceController::OnChannelsDesc

Source/Runtime/SessionServices/Private/TraceController.h, строка 53 · prototype

```
void FTraceController::OnChannelsDesc(const FTraceControlChannelsDesc & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550314)

<a id="sym-1550344"></a>

## FTraceController::OnChannelsStatus

Source/Runtime/SessionServices/Private/TraceController.h, строка 54 · prototype

```
void FTraceController::OnChannelsStatus(const FTraceControlChannelsStatus & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550315)

<a id="sym-1550345"></a>

## FTraceController::OnSettings

Source/Runtime/SessionServices/Private/TraceController.h, строка 55 · prototype

```
void FTraceController::OnSettings(const FTraceControlSettings & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550316)

<a id="sym-1550346"></a>

## FTraceController::UpdateStatus

Source/Runtime/SessionServices/Private/TraceController.h, строка 56 · prototype

```
void FTraceController::UpdateStatus(const FTraceControlStatus & Message,FTraceStatus & Status)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550322)

<a id="sym-1550347"></a>

## FTraceController::OnSecureResponse

Source/Runtime/SessionServices/Private/TraceController.h, строка 57 · prototype

```
void FTraceController::OnSecureResponse(const FTraceControlSecureResponse & Message,const TSharedRef<IMessageContext> & Context)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550318)

<a id="sym-1550348"></a>

## FTraceController::FTracingInstance::FTracingInstance

Source/Runtime/SessionServices/Private/TraceController.h, строка 67 · prototype

```
FTraceController::FTracingInstance::FTracingInstance(const TSharedRef<IMessageBus> & InMessageBus,FMessageAddress Service,FTraceController * Controller)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550324)

<a id="sym-1550349"></a>

## FTraceController::FTracingInstance::FTracingInstance

Source/Runtime/SessionServices/Private/TraceController.h, строка 68 · prototype

```
FTraceController::FTracingInstance::FTracingInstance()
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1550350"></a>

## HashName

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 17 · function

```
uint64 HashName(FStringView Name)
```

AST · строки 17–25

```
20 Объявляет — TStringBuilder<48> TransformedBuffer;
21 Операция — TransformedBuffer << (Name.EndsWith('s') ? Name.LeftChop(1) : Name)
22 Вызывает FCString::Strupr(TransformedBuffer.GetData(), TransformedBuffer.Len())
24 Возвращает FXxHash64::HashBuffer(TransformedBuffer.GetData(), TransformedBuffer.Len() * sizeof(TCHAR)).Hash
```

<a id="sym-1550351"></a>

## ResolveChannelNames

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 28 · function

```
TArray<uint32> ResolveChannelNames(TConstArrayView<StringType> ChannelNames,const TMap<uint64,uint32> & Channels)
```

AST · строки 28–40

```
30 Объявляет — TArray<uint32> Ids;
31 Перебор — for (const auto& ChannelName : ChannelNames)
33   Объявляет — const uint64 Hash = HashName(FStringView(ChannelName));
34   Если (const auto FoundId = Channels.Find(Hash))
36     Вызывает Ids.Add(*FoundId)
39 Возвращает MoveTemp(Ids)
```

<a id="sym-1550352"></a>

## FTraceControllerCommands::FTraceControllerCommands

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 46 · function

```
FTraceControllerCommands::FTraceControllerCommands(const TSharedPtr<IMessageBus> & InMessageBus,FMessageAddress Service,class FTraceController * Controller)
```

AST · строки 46–57

```
47 Инициализирует — : ServiceAddress(Service)
49 Объявляет — TStringBuilder<128> EndpointName;
50 Операция — EndpointName << TEXT("FTraceControllerCommands_") << Service.ToString()
51 Записывает в MessageEndpoint значение FMessageEndpoint::Builder(EndpointName.ToString(), InMessageBus.ToSharedRef()) .Handling<FTraceControlSecureResponse>(Controller, &FTraceController::OnSecureResponse) .Handling<FTraceControlStatus>(Controller, &FTraceController::OnStatus) .Handling<FTraceControlChannelsDesc>(Controller, &FTraceController::OnChannelsDesc) .Handling<FTraceControlChannelsStatus>(Controller, &FTraceController::OnChannelsStatus) .Handling<FTraceControlSettings>(Controller, &FTraceController::OnSettings)
```

<a id="sym-1550353"></a>

## FTraceControllerCommands::~FTraceControllerCommands

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 59 · function

```
FTraceControllerCommands::~FTraceControllerCommands()
```

AST · строки 59–61

```
60 Пустое тело функции.
```

<a id="sym-1550354"></a>

## FTraceControllerCommands::SetChannels

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 63 · function

```
void FTraceControllerCommands::SetChannels(TConstArrayView<FStringView> ChannelsToEnable,TConstArrayView<FStringView> ChannelsToDisable)
```

AST · строки 63–69

```
65 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlChannelsSet>();
66 Записывает в Message->ChannelIdsToEnable значение ResolveChannelNames(ChannelsToEnable, SettableChannels)
67 Записывает в Message->ChannelIdsToDisable значение ResolveChannelNames(ChannelsToDisable, SettableChannels)
68 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550355"></a>

## FTraceControllerCommands::SetChannels

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 71 · function

```
void FTraceControllerCommands::SetChannels(TConstArrayView<FString> ChannelsToEnable,TConstArrayView<FString> ChannelsToDisable)
```

AST · строки 71–77

```
73 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlChannelsSet>();
74 Записывает в Message->ChannelIdsToEnable значение ResolveChannelNames(ChannelsToEnable, SettableChannels)
75 Записывает в Message->ChannelIdsToDisable значение ResolveChannelNames(ChannelsToDisable, SettableChannels)
76 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550356"></a>

## FTraceControllerCommands::Send

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 79 · function

```
void FTraceControllerCommands::Send(FStringView Host,FStringView Channels,bool bExcludeTail)
```

AST · строки 79–87

```
81 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlSend>();
82 Записывает в Message->Host значение Host
83 Записывает в Message->Channels значение Channels
84 Записывает в Message->bExcludeTail значение bExcludeTail
86 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550357"></a>

## FTraceControllerCommands::File

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 89 · function

```
void FTraceControllerCommands::File(FStringView File,FStringView Channels,bool bExcludeTail,bool bTruncateFile)
```

AST · строки 89–98

```
91 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlFile>();
92 Записывает в Message->File значение File
93 Записывает в Message->Channels значение Channels
94 Записывает в Message->bExcludeTail значение bExcludeTail
95 Записывает в Message->bTruncateFile значение bTruncateFile
97 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550358"></a>

## FTraceControllerCommands::Stop

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 100 · function

```
void FTraceControllerCommands::Stop()
```

AST · строки 100–103

```
102 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTraceControlStop>(), ServiceAddress)
```

<a id="sym-1550359"></a>

## FTraceControllerCommands::SnapshotSend

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 105 · function

```
void FTraceControllerCommands::SnapshotSend(FStringView Host)
```

AST · строки 105–111

```
107 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlSnapshotSend>();
108 Записывает в Message->Host значение Host
110 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550360"></a>

## FTraceControllerCommands::SnapshotFile

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 113 · function

```
void FTraceControllerCommands::SnapshotFile(FStringView File)
```

AST · строки 113–119

```
115 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlSnapshotFile>();
116 Записывает в Message->File значение File
118 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550361"></a>

## FTraceControllerCommands::Pause

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 121 · function

```
void FTraceControllerCommands::Pause()
```

AST · строки 121–124

```
123 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTraceControlPause>(), ServiceAddress)
```

<a id="sym-1550362"></a>

## FTraceControllerCommands::Resume

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 126 · function

```
void FTraceControllerCommands::Resume()
```

AST · строки 126–129

```
128 Вызывает MessageEndpoint->Send(FMessageEndpoint::MakeMessage<FTraceControlResume>(), ServiceAddress)
```

<a id="sym-1550363"></a>

## FTraceControllerCommands::Bookmark

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 131 · function

```
void FTraceControllerCommands::Bookmark(FStringView Label)
```

AST · строки 131–137

```
133 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlBookmark>();
134 Записывает в Message->Label значение Label
136 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550364"></a>

## FTraceControllerCommands::Screenshot

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 139 · function

```
void FTraceControllerCommands::Screenshot(FStringView Name,bool bShowUI)
```

AST · строки 139–146

```
141 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlScreenshot>();
142 Записывает в Message->Name значение Name
143 Записывает в Message->bShowUI значение bShowUI
145 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550365"></a>

## FTraceControllerCommands::SetStatNamedEventsEnabled

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 148 · function

```
void FTraceControllerCommands::SetStatNamedEventsEnabled(bool bEnabled)
```

AST · строки 148–154

```
150 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlSetStatNamedEvents>();
151 Записывает в Message->bEnabled значение bEnabled
153 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550366"></a>

## FTraceControllerCommands::SendStatusUpdateRequest

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 156 · function

```
void FTraceControllerCommands::SendStatusUpdateRequest()
```

AST · строки 156–161

```
158 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlStatusPing>();
160 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550367"></a>

## FTraceControllerCommands::SendChannelUpdateRequest

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 163 · function

```
void FTraceControllerCommands::SendChannelUpdateRequest()
```

AST · строки 163–169

```
165 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlChannelsPing>();
166 Записывает в Message->KnownChannelCount значение ChannelCount
168 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550368"></a>

## FTraceControllerCommands::SendSettingsUpdateRequest

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 171 · function

```
void FTraceControllerCommands::SendSettingsUpdateRequest()
```

AST · строки 171–176

```
173 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlSettingsPing>();
175 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550369"></a>

## FTraceControllerCommands::OnChannelsDesc

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 178 · function

```
void FTraceControllerCommands::OnChannelsDesc(const FTraceControlChannelsDesc & Message)
```

AST · строки 178–197

```
180 Записывает в ChannelCount значение Message.Channels.Num()
181 Если (ChannelCount != SettableChannels.Num())
183   Цикл — for (int32 ChannelIdx = 0; ChannelIdx < ChannelCount; ++ChannelIdx)
185     Объявляет — uint32 Id = Message.Ids[ChannelIdx];
187     Если (Message.ReadOnlyIds.Contains(Id))
189       Переходит к следующей итерации — continue;
191     Объявляет — const FString& ChannelName = Message.Channels[ChannelIdx];
193     Объявляет — const uint64 Hash = HashName(FStringView(ChannelName));
194     Вызывает SettableChannels.FindOrAdd(Hash, Id)
```

<a id="sym-1550370"></a>

## FTraceControllerCommands::SendSecure

Source/Runtime/SessionServices/Private/TraceControllerCommands.cpp, строка 199 · function

```
void FTraceControllerCommands::SendSecure(FStringView Channels,bool bExcludeTail)
```

AST · строки 199–207

```
203 Объявляет — const auto Message = FMessageEndpoint::MakeMessage<FTraceControlSecure>();
204 Записывает в Message->Channels значение Channels
205 Записывает в Message->bExcludeTail значение bExcludeTail
206 Вызывает MessageEndpoint->Send(Message, ServiceAddress)
```

<a id="sym-1550371"></a>

## FTraceControllerCommands::FTraceControllerCommands

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 18 · prototype

```
FTraceControllerCommands::FTraceControllerCommands(const TSharedPtr<IMessageBus> & MessageBus,FMessageAddress Service,class FTraceController * Controller)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550352)

<a id="sym-1550372"></a>

## FTraceControllerCommands::OnChannelsDesc

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 21 · prototype

```
void FTraceControllerCommands::OnChannelsDesc(const FTraceControlChannelsDesc & Message)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550369)

<a id="sym-1550373"></a>

## FTraceControllerCommands::SetChannels

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 25 · prototype

```
void FTraceControllerCommands::SetChannels(TConstArrayView<FStringView> ChannelsToEnable,TConstArrayView<FStringView> ChannelsToDisable)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550354)

Комментарий исходника

```
ITraceController interface
```

<a id="sym-1550374"></a>

## FTraceControllerCommands::SetChannels

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 26 · prototype

```
void FTraceControllerCommands::SetChannels(TConstArrayView<FString> ChannelsToEnable,TConstArrayView<FString> ChannelsToDisable)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550355)

<a id="sym-1550375"></a>

## FTraceControllerCommands::Send

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 27 · prototype

```
void FTraceControllerCommands::Send(FStringView Host,FStringView Channels,bool bExcludeTail)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550356)

<a id="sym-1550376"></a>

## FTraceControllerCommands::File

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 28 · prototype

```
void FTraceControllerCommands::File(FStringView File,FStringView Channels,bool bExcludeTail,bool bTruncateFile)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550357)

<a id="sym-1550377"></a>

## FTraceControllerCommands::Stop

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 29 · prototype

```
void FTraceControllerCommands::Stop()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550358)

<a id="sym-1550378"></a>

## FTraceControllerCommands::SnapshotSend

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 30 · prototype

```
void FTraceControllerCommands::SnapshotSend(FStringView Host)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550359)

<a id="sym-1550379"></a>

## FTraceControllerCommands::SnapshotFile

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 31 · prototype

```
void FTraceControllerCommands::SnapshotFile(FStringView File)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550360)

<a id="sym-1550380"></a>

## FTraceControllerCommands::Pause

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 32 · prototype

```
void FTraceControllerCommands::Pause()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550361)

<a id="sym-1550381"></a>

## FTraceControllerCommands::Resume

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 33 · prototype

```
void FTraceControllerCommands::Resume()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550362)

<a id="sym-1550382"></a>

## FTraceControllerCommands::Bookmark

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 34 · prototype

```
void FTraceControllerCommands::Bookmark(FStringView Label)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550363)

<a id="sym-1550383"></a>

## FTraceControllerCommands::Screenshot

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 35 · prototype

```
void FTraceControllerCommands::Screenshot(FStringView Name,bool bShowUI)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550364)

<a id="sym-1550384"></a>

## FTraceControllerCommands::SetStatNamedEventsEnabled

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 36 · prototype

```
void FTraceControllerCommands::SetStatNamedEventsEnabled(bool bEnabled)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550365)

<a id="sym-1550385"></a>

## FTraceControllerCommands::SendSecure

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 37 · prototype

```
void FTraceControllerCommands::SendSecure(FStringView Channels,bool bExcludeTail)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550370)

<a id="sym-1550386"></a>

## FTraceControllerCommands::SendStatusUpdateRequest

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 38 · prototype

```
void FTraceControllerCommands::SendStatusUpdateRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550366)

<a id="sym-1550387"></a>

## FTraceControllerCommands::SendChannelUpdateRequest

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 39 · prototype

```
void FTraceControllerCommands::SendChannelUpdateRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550367)

<a id="sym-1550388"></a>

## FTraceControllerCommands::SendSettingsUpdateRequest

Source/Runtime/SessionServices/Private/TraceControllerCommands.h, строка 40 · prototype

```
void FTraceControllerCommands::SendSettingsUpdateRequest()
```

[Разбор связанной реализации](symbols-1551.md#sym-1550368)

<a id="sym-1550389"></a>

## ISessionInfo::GetInstances

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 22 · prototype

```
void ISessionInfo::GetInstances(TArray<TSharedPtr<ISessionInstanceInfo>> & OutInstances) const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550390"></a>

## ISessionInfo::GetLastUpdateTime

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 29 · prototype

```
const FDateTime & ISessionInfo::GetLastUpdateTime() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550391"></a>

## ISessionInfo::GetNumInstances

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 36 · prototype

```
const int32 ISessionInfo::GetNumInstances() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550392"></a>

## ISessionInfo::GetSessionId

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 43 · prototype

```
const FGuid & ISessionInfo::GetSessionId() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550393"></a>

## ISessionInfo::GetSessionName

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 50 · prototype

```
const FString & ISessionInfo::GetSessionName() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550394"></a>

## ISessionInfo::GetSessionOwner

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 57 · prototype

```
const FString & ISessionInfo::GetSessionOwner() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550395"></a>

## ISessionInfo::IsStandalone

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 66 · prototype

```
const bool ISessionInfo::IsStandalone() const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550396"></a>

## ISessionInfo::Terminate

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 71 · prototype

```
void ISessionInfo::Terminate()
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550397"></a>

## ISessionInfo::DECLARE_EVENT_TwoParams

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 80 · prototype

```
ISessionInfo::DECLARE_EVENT_TwoParams(ISessionInfo,FInstanceDiscoveredEvent,const TSharedRef<ISessionInfo> &,const TSharedRef<ISessionInstanceInfo> &)
```

Явное объявление · строки 80–80

```
Объявляет событие. Аргументы объявления — (ISessionInfo,FInstanceDiscoveredEvent,const TSharedRef<ISessionInfo> &,const TSharedRef<ISessionInstanceInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1550398"></a>

## ISessionInfo::DECLARE_EVENT_ThreeParams

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 88 · prototype

```
ISessionInfo::DECLARE_EVENT_ThreeParams(ISessionInfo,FLogReceivedEvent,const TSharedRef<ISessionInfo> &,const TSharedRef<ISessionInstanceInfo> &,const TSharedRef<FSessionLogMessage> &)
```

Явное объявление · строки 88–88

```
Объявляет событие. Аргументы объявления — (ISessionInfo,FLogReceivedEvent,const TSharedRef<ISessionInfo> &,const TSharedRef<ISessionInstanceInfo> &,const TSharedRef<FSessionLogMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1550399"></a>

## ISessionInfo::OnLogReceived

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 89 · prototype

```
FLogReceivedEvent & ISessionInfo::OnLogReceived()
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550400"></a>

## ISessionInfo::~ISessionInfo

Source/Runtime/SessionServices/Public/ISessionInfo.h, строка 94 · prototype

```
ISessionInfo::~ISessionInfo()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550401"></a>

## ISessionInstanceInfo::ExecuteCommand

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 22 · prototype

```
void ISessionInstanceInfo::ExecuteCommand(const FString & CommandString)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550402"></a>

## ISessionInstanceInfo::GetBuildDate

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 29 · prototype

```
const FString & ISessionInstanceInfo::GetBuildDate() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550403"></a>

## ISessionInstanceInfo::GetCurrentLevel

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 36 · prototype

```
const FString & ISessionInstanceInfo::GetCurrentLevel() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550404"></a>

## ISessionInstanceInfo::GetDeviceName

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 43 · prototype

```
const FString & ISessionInstanceInfo::GetDeviceName() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550405"></a>

## ISessionInstanceInfo::GetEngineVersion

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 50 · prototype

```
int32 ISessionInstanceInfo::GetEngineVersion() const
```

Явное объявление · строки 50–50

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550406"></a>

## ISessionInstanceInfo::GetInstanceId

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 57 · prototype

```
const FGuid & ISessionInstanceInfo::GetInstanceId() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550407"></a>

## ISessionInstanceInfo::GetInstanceName

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 64 · prototype

```
const FString & ISessionInstanceInfo::GetInstanceName() const
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550408"></a>

## ISessionInstanceInfo::GetInstanceType

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 71 · prototype

```
const FString & ISessionInstanceInfo::GetInstanceType() const
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550409"></a>

## ISessionInstanceInfo::GetLastUpdateTime

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 78 · prototype

```
const FDateTime & ISessionInstanceInfo::GetLastUpdateTime() const
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550410"></a>

## ISessionInstanceInfo::GetLog

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 85 · prototype

```
const TArray<TSharedPtr<FSessionLogMessage>> & ISessionInstanceInfo::GetLog()
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550411"></a>

## ISessionInstanceInfo::GetOwnerSession

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 92 · prototype

```
TSharedPtr<ISessionInfo> ISessionInstanceInfo::GetOwnerSession()
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550412"></a>

## ISessionInstanceInfo::GetPlatformName

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 99 · prototype

```
const FString & ISessionInstanceInfo::GetPlatformName() const
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550413"></a>

## ISessionInstanceInfo::GetWorldTimeSeconds

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 106 · prototype

```
float ISessionInstanceInfo::GetWorldTimeSeconds() const
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550414"></a>

## ISessionInstanceInfo::IsAuthorized

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 113 · prototype

```
bool ISessionInstanceInfo::IsAuthorized() const
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550415"></a>

## ISessionInstanceInfo::PlayHasBegun

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 120 · prototype

```
bool ISessionInstanceInfo::PlayHasBegun() const
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550416"></a>

## ISessionInstanceInfo::Terminate

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 123 · prototype

```
void ISessionInstanceInfo::Terminate()
```

Явное объявление · строки 123–123

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550417"></a>

## ISessionInstanceInfo::DECLARE_EVENT_TwoParams

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 132 · prototype

```
ISessionInstanceInfo::DECLARE_EVENT_TwoParams(ISessionInstanceInfo,FLogReceivedEvent,const TSharedRef<ISessionInstanceInfo> &,const TSharedRef<FSessionLogMessage> &)
```

Явное объявление · строки 132–132

```
Объявляет событие. Аргументы объявления — (ISessionInstanceInfo,FLogReceivedEvent,const TSharedRef<ISessionInstanceInfo> &,const TSharedRef<FSessionLogMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1550418"></a>

## ISessionInstanceInfo::OnLogReceived

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 133 · prototype

```
FLogReceivedEvent & ISessionInstanceInfo::OnLogReceived()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550419"></a>

## ISessionInstanceInfo::~ISessionInstanceInfo

Source/Runtime/SessionServices/Public/ISessionInstanceInfo.h, строка 138 · prototype

```
ISessionInstanceInfo::~ISessionInstanceInfo()
```

Явное объявление · строки 138–138

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550420"></a>

## ISessionManager::AddOwner

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 22 · prototype

```
void ISessionManager::AddOwner(const FString & InOwner)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550421"></a>

## ISessionManager::GetSelectedInstances

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 29 · prototype

```
const TArray<TSharedPtr<ISessionInstanceInfo>> & ISessionManager::GetSelectedInstances() const
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550422"></a>

## ISessionManager::GetSelectedSession

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 36 · prototype

```
const TSharedPtr<ISessionInfo> & ISessionManager::GetSelectedSession() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550423"></a>

## ISessionManager::GetSessions

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 43 · prototype

```
void ISessionManager::GetSessions(TArray<TSharedPtr<ISessionInfo>> & OutSessions) const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550424"></a>

## ISessionManager::GetInstance

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 52 · prototype

```
TSharedPtr<ISessionInstanceInfo> ISessionManager::GetInstance(const FGuid & Id) const
```

Явное объявление · строки 52–52

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550425"></a>

## ISessionManager::IsInstanceSelected

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 59 · prototype

```
bool ISessionManager::IsInstanceSelected(const TSharedRef<ISessionInstanceInfo> & Instance) const
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550426"></a>

## ISessionManager::RemoveOwner

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 66 · prototype

```
void ISessionManager::RemoveOwner(const FString & InOwner)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550427"></a>

## ISessionManager::SelectSession

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 74 · prototype

```
bool ISessionManager::SelectSession(const TSharedPtr<ISessionInfo> & Session)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550428"></a>

## ISessionManager::SetInstanceSelected

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 83 · prototype

```
bool ISessionManager::SetInstanceSelected(const TSharedRef<ISessionInstanceInfo> & Instance,bool Selected)
```

Явное объявление · строки 83–83

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550429"></a>

## ISessionManager::DECLARE_EVENT_TwoParams

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 92 · prototype

```
ISessionManager::DECLARE_EVENT_TwoParams(ISessionManager,FCanSelectSessionEvent,const TSharedPtr<ISessionInfo> &,bool &)
```

Явное объявление · строки 92–92

```
Объявляет событие. Аргументы объявления — (ISessionManager,FCanSelectSessionEvent,const TSharedPtr<ISessionInfo> &,bool &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1550430"></a>

## ISessionManager::DECLARE_EVENT_TwoParams

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 100 · prototype

```
ISessionManager::DECLARE_EVENT_TwoParams(ISessionManager,FInstanceSelectionChangedEvent,const TSharedPtr<ISessionInstanceInfo> &,bool)
```

Явное объявление · строки 100–100

```
Объявляет событие. Аргументы объявления — (ISessionManager,FInstanceSelectionChangedEvent,const TSharedPtr<ISessionInstanceInfo> &,bool). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1550431"></a>

## ISessionManager::DECLARE_EVENT_ThreeParams

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 108 · prototype

```
ISessionManager::DECLARE_EVENT_ThreeParams(ISessionManager,FLogReceivedEvent,const TSharedRef<ISessionInfo> &,const TSharedRef<ISessionInstanceInfo> &,const TSharedRef<FSessionLogMessage> &)
```

Явное объявление · строки 108–108

```
Объявляет событие. Аргументы объявления — (ISessionManager,FLogReceivedEvent,const TSharedRef<ISessionInfo> &,const TSharedRef<ISessionInstanceInfo> &,const TSharedRef<FSessionLogMessage> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1550432"></a>

## ISessionManager::OnLogReceived

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 109 · prototype

```
FLogReceivedEvent & ISessionManager::OnLogReceived()
```

Явное объявление · строки 109–109

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550433"></a>

## ISessionManager::DECLARE_EVENT_OneParam

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 116 · prototype

```
ISessionManager::DECLARE_EVENT_OneParam(ISessionManager,FSelectedSessionChangedEvent,const TSharedPtr<ISessionInfo> &)
```

Явное объявление · строки 116–116

```
Объявляет событие. Аргументы объявления — (ISessionManager,FSelectedSessionChangedEvent,const TSharedPtr<ISessionInfo> &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:51  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type))
```

<a id="sym-1550434"></a>

## ISessionManager::OnSessionsUpdated

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 124 · prototype

```
FSimpleMulticastDelegate & ISessionManager::OnSessionsUpdated()
```

Явное объявление · строки 124–124

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550435"></a>

## ISessionManager::OnSessionInstanceUpdated

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 131 · prototype

```
FSimpleMulticastDelegate & ISessionManager::OnSessionInstanceUpdated()
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550436"></a>

## ISessionManager::~ISessionManager

Source/Runtime/SessionServices/Public/ISessionManager.h, строка 136 · prototype

```
ISessionManager::~ISessionManager()
```

Явное объявление · строки 136–136

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550437"></a>

## ISessionService::IsRunning

Source/Runtime/SessionServices/Public/ISessionService.h, строка 20 · prototype

```
bool ISessionService::IsRunning()
```

Явное объявление · строки 20–20

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550438"></a>

## ISessionService::Start

Source/Runtime/SessionServices/Public/ISessionService.h, строка 28 · prototype

```
bool ISessionService::Start()
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550439"></a>

## ISessionService::Stop

Source/Runtime/SessionServices/Public/ISessionService.h, строка 35 · prototype

```
void ISessionService::Stop()
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550440"></a>

## ISessionService::~ISessionService

Source/Runtime/SessionServices/Public/ISessionService.h, строка 40 · prototype

```
ISessionService::~ISessionService()
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550441"></a>

## ISessionServicesModule::GetSessionManager

Source/Runtime/SessionServices/Public/ISessionServicesModule.h, строка 26 · prototype

```
TSharedPtr<ISessionManager> ISessionServicesModule::GetSessionManager()
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550442"></a>

## ISessionServicesModule::GetSessionService

Source/Runtime/SessionServices/Public/ISessionServicesModule.h, строка 34 · prototype

```
TSharedPtr<ISessionService> ISessionServicesModule::GetSessionService()
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550443"></a>

## ISessionServicesModule::GetTraceController

Source/Runtime/SessionServices/Public/ISessionServicesModule.h, строка 40 · prototype

```
TSharedPtr<ITraceController> ISessionServicesModule::GetTraceController()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550444"></a>

## ISessionServicesModule::~ISessionServicesModule

Source/Runtime/SessionServices/Public/ISessionServicesModule.h, строка 45 · prototype

```
ISessionServicesModule::~ISessionServicesModule()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550445"></a>

## FTraceStatus::FChannelPreset::FChannelPreset

Source/Runtime/SessionServices/Public/ITraceController.h, строка 44 · function

```
FTraceStatus::FChannelPreset::FChannelPreset(const FString & InName,const FString & InChannels,bool bInIsReadOnly)
```

AST · строки 44–49

```
45 Инициализирует — : Name(InName) , ChannelList(InChannels) , bIsReadOnly(bInIsReadOnly)
48 Пустое тело функции.
```

<a id="sym-1550446"></a>

## FTraceStatus::HasChannel

Source/Runtime/SessionServices/Public/ITraceController.h, строка 133 · function

```
bool FTraceStatus::HasChannel(FStringView ChannelName) const
```

AST · строки 133–144

```
135 Перебор — for (const auto& ChannelPair : Channels)
137   Объявляет — FStringView Name (ChannelPair.Value.Name);
138   Если (Name.Compare(ChannelName, ESearchCase::IgnoreCase) == 0)
140     Возвращает true
143 Возвращает false
```

<a id="sym-1550447"></a>

## ENUM_CLASS_FLAGS

Source/Runtime/SessionServices/Public/ITraceController.h, строка 147 · prototype

```
ENUM_CLASS_FLAGS(FTraceStatus::EUpdateType)
```

[Одноимённые определения макроса](macros.md#macro-508)

<a id="sym-1550448"></a>

## ITraceController::~ITraceController

Source/Runtime/SessionServices/Public/ITraceController.h, строка 181 · prototype

```
ITraceController::~ITraceController()
```

Явное объявление · строки 181–181

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550449"></a>

## ITraceController::SendDiscoveryRequest

Source/Runtime/SessionServices/Public/ITraceController.h, строка 188 · prototype

```
void ITraceController::SendDiscoveryRequest(const FGuid & SessionId,const FGuid & InstanceId) const
```

Явное объявление · строки 188–188

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550450"></a>

## ITraceController::SendDiscoveryRequest

Source/Runtime/SessionServices/Public/ITraceController.h, строка 193 · prototype

```
void ITraceController::SendDiscoveryRequest()
```

Явное объявление · строки 193–193

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550451"></a>

## ITraceController::SendStatusUpdateRequest

Source/Runtime/SessionServices/Public/ITraceController.h, строка 199 · prototype

```
void ITraceController::SendStatusUpdateRequest()
```

Явное объявление · строки 199–199

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550452"></a>

## ITraceController::SendChannelUpdateRequest

Source/Runtime/SessionServices/Public/ITraceController.h, строка 205 · prototype

```
void ITraceController::SendChannelUpdateRequest()
```

Явное объявление · строки 205–205

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550453"></a>

## ITraceController::SendSettingsUpdateRequest

Source/Runtime/SessionServices/Public/ITraceController.h, строка 211 · prototype

```
void ITraceController::SendSettingsUpdateRequest()
```

Явное объявление · строки 211–211

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550454"></a>

## ITraceController::DECLARE_EVENT_ThreeParams

Source/Runtime/SessionServices/Public/ITraceController.h, строка 216 · prototype

```
ITraceController::DECLARE_EVENT_ThreeParams(ITraceController,FStatusReceivedEvent,const FTraceStatus &,FTraceStatus::EUpdateType,ITraceControllerCommands &)
```

Явное объявление · строки 216–216

```
Объявляет событие. Аргументы объявления — (ITraceController,FStatusReceivedEvent,const FTraceStatus &,FTraceStatus::EUpdateType,ITraceControllerCommands &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:69  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type, Param3Type))
```

<a id="sym-1550455"></a>

## ITraceController::OnStatusReceived

Source/Runtime/SessionServices/Public/ITraceController.h, строка 223 · prototype

```
FStatusReceivedEvent & ITraceController::OnStatusReceived()
```

Явное объявление · строки 223–223

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550456"></a>

## ITraceController::DECLARE_EVENT_TwoParams

Source/Runtime/SessionServices/Public/ITraceController.h, строка 226 · prototype

```
ITraceController::DECLARE_EVENT_TwoParams(ITraceController,FSecureResponseEvent,const FTraceStatus &,const FSecureConnection &)
```

Явное объявление · строки 226–226

```
Объявляет событие. Аргументы объявления — (ITraceController,FSecureResponseEvent,const FTraceStatus &,const FSecureConnection &). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:60  UE_PRIVATE_DECLARE_EVENT(OwningType, EventName, void(Param1Type, Param2Type))
```

<a id="sym-1550457"></a>

## ITraceController::HasAvailableInstance

Source/Runtime/SessionServices/Public/ITraceController.h, строка 236 · prototype

```
bool ITraceController::HasAvailableInstance(const FGuid & InstanceId)
```

Явное объявление · строки 236–236

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550458"></a>

## ITraceController::IsActive

Source/Runtime/SessionServices/Public/ITraceController.h, строка 243 · prototype

```
bool ITraceController::IsActive(FGuid InstanceId,double TimeoutSec=5.0f) const
```

Явное объявление · строки 243–243

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550459"></a>

## ITraceController::WithInstance

Source/Runtime/SessionServices/Public/ITraceController.h, строка 252 · prototype

```
void ITraceController::WithInstance(FGuid InstanceId,FCallback Func)
```

Явное объявление · строки 252–252

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550460"></a>

## ITraceController::HasCapability

Source/Runtime/SessionServices/Public/ITraceController.h, строка 261 · prototype

```
bool ITraceController::HasCapability(FGuid InstanceId,FStringView Name)
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550461"></a>

## ITraceController::Create

Source/Runtime/SessionServices/Public/ITraceController.h, строка 267 · prototype

```
TSharedPtr<ITraceController> ITraceController::Create(TSharedPtr<class IMessageBus> & MessageBus)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550325)

Комментарий исходника

```
Create an instance using a custom message bus
@param MessageBus Message bus the controller will use
```

<a id="sym-1550462"></a>

## ITraceControllerCommands::~ITraceControllerCommands

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 15 · prototype

```
ITraceControllerCommands::~ITraceControllerCommands()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550463"></a>

## ITraceControllerCommands::SetChannels

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 22 · prototype

```
void ITraceControllerCommands::SetChannels(TConstArrayView<FStringView> ChannelsToEnable,TConstArrayView<FStringView> ChannelsToDisable)
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550464"></a>

## ITraceControllerCommands::SetChannels

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 29 · prototype

```
void ITraceControllerCommands::SetChannels(TConstArrayView<FString> ChannelsToEnable,TConstArrayView<FString> ChannelsToDisable)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550465"></a>

## ITraceControllerCommands::Send

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 37 · prototype

```
void ITraceControllerCommands::Send(FStringView Host,FStringView Channels,bool bExcludeTail=false)
```

Явное объявление · строки 37–37

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550466"></a>

## ITraceControllerCommands::File

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 46 · prototype

```
void ITraceControllerCommands::File(FStringView File,FStringView Channels,bool bExcludeTail=false,bool bTruncateFile=false)
```

Явное объявление · строки 46–46

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550467"></a>

## ITraceControllerCommands::SendSecure

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 55 · prototype

```
void ITraceControllerCommands::SendSecure(FStringView Channels,bool bExcludeTail=false)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550468"></a>

## ITraceControllerCommands::SnapshotSend

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 62 · prototype

```
void ITraceControllerCommands::SnapshotSend(FStringView Host)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550469"></a>

## ITraceControllerCommands::SnapshotFile

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 69 · prototype

```
void ITraceControllerCommands::SnapshotFile(FStringView File)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550470"></a>

## ITraceControllerCommands::Pause

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 74 · prototype

```
void ITraceControllerCommands::Pause()
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550471"></a>

## ITraceControllerCommands::Resume

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 79 · prototype

```
void ITraceControllerCommands::Resume()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550472"></a>

## ITraceControllerCommands::Stop

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 84 · prototype

```
void ITraceControllerCommands::Stop()
```

Явное объявление · строки 84–84

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550473"></a>

## ITraceControllerCommands::Bookmark

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 90 · prototype

```
void ITraceControllerCommands::Bookmark(FStringView Label)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550474"></a>

## ITraceControllerCommands::Screenshot

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 97 · prototype

```
void ITraceControllerCommands::Screenshot(FStringView Name,bool bShowUI)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550475"></a>

## ITraceControllerCommands::SetStatNamedEventsEnabled

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 103 · prototype

```
void ITraceControllerCommands::SetStatNamedEventsEnabled(bool bEnabled)
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550476"></a>

## ITraceControllerCommands::SendStatusUpdateRequest

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 108 · prototype

```
void ITraceControllerCommands::SendStatusUpdateRequest()
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550477"></a>

## ITraceControllerCommands::SendChannelUpdateRequest

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 113 · prototype

```
void ITraceControllerCommands::SendChannelUpdateRequest()
```

Явное объявление · строки 113–113

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550478"></a>

## ITraceControllerCommands::SendSettingsUpdateRequest

Source/Runtime/SessionServices/Public/ITraceControllerCommands.h, строка 118 · prototype

```
void ITraceControllerCommands::SendSettingsUpdateRequest()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1550479"></a>

## FSessionLogMessage::FSessionLogMessage

Source/Runtime/SessionServices/Public/SessionLogMessage.h, строка 46 · function

```
FSessionLogMessage::FSessionLogMessage(const FGuid & InInstanceId,const FString & InInstanceName,float InTimeSeconds,const FString & InText,ELogVerbosity::Type InVerbosity,const FName & InCategory)
```

AST · строки 46–54

```
47 Инициализирует — : Category(InCategory) , InstanceId(InInstanceId) , InstanceName(InInstanceName) , Text((InCategory != NAME_None) ? InCategory.ToString() + TEXT(": ") + InText : InText) , Time(FDateTime::Now()) , TimeSeconds(InTimeSeconds) , Verbosity(InVerbosity)
54 Пустое тело функции.
```

<a id="sym-1550480"></a>

## FSessionLogMessage::TimeComparer::operator ()

Source/Runtime/SessionServices/Public/SessionLogMessage.h, строка 63 · function

```
bool FSessionLogMessage::TimeComparer::operator ()(const TSharedPtr<FSessionLogMessage> & A,const TSharedPtr<FSessionLogMessage> & B) const
```

Результат определяет оператор < для левого операнда A->Time и правого операнда B->Time.

AST · строки 63–66

```
65 Возвращает A->Time < B->Time
```

<a id="sym-1550481"></a>

## Audio::FAlignedBlockBuffer::FAlignedBlockBuffer

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 9 · function

```
Audio::FAlignedBlockBuffer::FAlignedBlockBuffer(int32 InSampleCapacity,int32 InMaxNumInspectSamples,uint32 InByteAlignment,uint32 InAllocByteAlignment)
```

AST · строки 9–65

```
10 Инициализирует — : AllocByteAlignment(InAllocByteAlignment) , ByteAlignment(InByteAlignment) , FloatAlignment(0) , InternalBuffer(nullptr) , RolloverBuffer(nullptr) , ReadPointer(nullptr) , WritePointer(nullptr) , SampleCapacity(InSampleCapacity) , MaxNumInspectSamples(InMaxNumInspectSamples) , WriteCount(0) , WritePos(0) , ReadPos(0)
23 Записывает в FloatAlignment значение ByteAlignment / sizeof(float)
25 Объявляет — int32 MaxStorage = TNumericLimits<int32>::Max() / 4;
30 Цикл с условием — while (0 != (SampleCapacity % FloatAlignment))
32   Операция — SampleCapacity++
36 Если (MaxNumInspectSamples > MaxStorage)
38   Вызывает UE_LOGF(LogSignalProcessing, Warning, "MaxNumInspectSamples [%d] reduced to maximum storage [%d]", MaxNumInspectSamples, MaxStorage)
39   Записывает в MaxNumInspectSamples значение MaxStorage
42 Если (SampleCapacity > MaxStorage)
44   Вызывает UE_LOGF(LogSignalProcessing, Warning, "SampleCapacity [%d] reduced to maximum storage [%d]", SampleCapacity, MaxStorage)
45   Записывает в SampleCapacity значение MaxStorage
48 Если (MaxNumInspectSamples > SampleCapacity)
50   Вызывает UE_LOGF(LogSignalProcessing, Warning, "SampleCapacity [%d] increased to Maxmimum Inspection [%d]", SampleCapacity, MaxNumInspectSamples)
51   Записывает в SampleCapacity значение MaxNumInspectSamples
55 Записывает в RolloverBuffer значение AllocateAlignedFloatArray(MaxNumInspectSamples)
56 Записывает в InternalBuffer значение AllocateAlignedFloatArray(SampleCapacity)
59 Вызывает ZeroFloatArray(RolloverBuffer, MaxNumInspectSamples)
60 Вызывает ZeroFloatArray(InternalBuffer, SampleCapacity)
63 Записывает в WritePointer значение InternalBuffer
64 Записывает в ReadPointer значение InternalBuffer
```

<a id="sym-1550482"></a>

## Audio::FAlignedBlockBuffer::~FAlignedBlockBuffer

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 68 · function

```
Audio::FAlignedBlockBuffer::~FAlignedBlockBuffer()
```

AST · строки 68–72

```
70 Вызывает FreeFloatArray(InternalBuffer)
71 Вызывает FreeFloatArray(RolloverBuffer)
```

<a id="sym-1550483"></a>

## Audio::FAlignedBlockBuffer::GetSampleCapacity

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 74 · function

```
int32 Audio::FAlignedBlockBuffer::GetSampleCapacity() const
```

AST · строки 74–77

```
76 Возвращает SampleCapacity
```

<a id="sym-1550484"></a>

## Audio::FAlignedBlockBuffer::GetNumAvailable

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 79 · function

```
int32 Audio::FAlignedBlockBuffer::GetNumAvailable() const
```

AST · строки 79–82

```
81 Возвращает WriteCount
```

<a id="sym-1550485"></a>

## Audio::FAlignedBlockBuffer::CheckNumAndIncrementWriteCount

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 84 · function

```
int32 Audio::FAlignedBlockBuffer::CheckNumAndIncrementWriteCount(int32 InNum)
```

AST · строки 84–103

```
87 Вызывает checkf(InNum <= SampleCapacity, TEXT("Input buffer [%d] larger than capacity [%d]"), InNum, SampleCapacity)
88 Записывает в InNum значение InNum < SampleCapacity ? InNum : SampleCapacity
91 Обновляет WriteCount операцией += с InNum
94 Вызывает checkf(WriteCount <= SampleCapacity, TEXT("Buffer overflow"))
95 Если (WriteCount > SampleCapacity)
98   Обновляет InNum операцией -= с WriteCount - SampleCapacity
99   Записывает в WriteCount значение SampleCapacity
102 Возвращает InNum
```

<a id="sym-1550486"></a>

## Audio::FAlignedBlockBuffer::AddZeros

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 105 · function

```
void Audio::FAlignedBlockBuffer::AddZeros(int32 InNum)
```

AST · строки 105–134

```
107 Записывает в InNum значение CheckNumAndIncrementWriteCount(InNum)
110 Объявляет — int32 RolloverState = SampleCapacity - (WritePos + InNum);
112 Если (RolloverState > 0)
115   Вызывает ZeroFloatArray(WritePointer, InNum)
116   Обновляет WritePos операцией += с InNum
117   Обновляет WritePointer операцией += с InNum
119 Иначе
125   Объявляет — int32 RemainingBufferSamples = InNum + RolloverState;
126   Вызывает ZeroFloatArray(WritePointer, RemainingBufferSamples)
127   Записывает в WritePointer значение InternalBuffer
128   Записывает в WritePos значение -RolloverState
131   Вызывает ZeroFloatArray(WritePointer, -RolloverState)
132   Обновляет WritePointer операцией -= с RolloverState
```

<a id="sym-1550487"></a>

## Audio::FAlignedBlockBuffer::AddSamples

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 136 · function

```
void Audio::FAlignedBlockBuffer::AddSamples(const float * InSamples,int32 InNum)
```

AST · строки 136–176

```
138 Вызывает checkf(nullptr != InSamples, TEXT("Null pointer"))
139 Если (nullptr == InSamples)
142   Завершает вызов без значения
145 Записывает в InNum значение CheckNumAndIncrementWriteCount(InNum)
150 Объявляет — int32 RolloverState = SampleCapacity - (WritePos + InNum);
152 Если (RolloverState > 0)
155   Вызывает CopyFloatArray(WritePointer, InSamples, InNum)
157   Обновляет WritePos операцией += с InNum
158   Обновляет WritePointer операцией += с InNum
160 Иначе
163   Объявляет — int32 RemainingBufferSamples = InNum + RolloverState;
165   Вызывает CopyFloatArray(WritePointer, InSamples, RemainingBufferSamples)
167   Записывает в WritePointer значение InternalBuffer
168   Записывает в WritePos значение -RolloverState
169   Обновляет InSamples операцией += с RemainingBufferSamples
172   Вызывает CopyFloatArray(WritePointer, InSamples, -RolloverState)
174   Обновляет WritePointer операцией -= с RolloverState
```

<a id="sym-1550488"></a>

## Audio::FAlignedBlockBuffer::RemoveSamples

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 178 · function

```
void Audio::FAlignedBlockBuffer::RemoveSamples(int32 InNum)
```

AST · строки 178–210

```
182 Вызывает checkf(0 == (InNum % FloatAlignment), TEXT("InNum must be divisible by alignement."))
185 Обновляет WriteCount операцией -= с InNum
187 Вызывает checkf(WriteCount >= 0, TEXT("Buffer underflow"))
188 Если (WriteCount < 0)
191   Записывает в WriteCount значение 0
192   Записывает в ReadPos значение 0
193   Записывает в ReadPointer значение InternalBuffer
194   Завершает вызов без значения
197 Объявляет — int32 RolloverState = SampleCapacity - (ReadPos + InNum);
199 Если ( RolloverState > 0 )
201   Обновляет ReadPos операцией += с InNum
202   Обновляет ReadPointer операцией += с InNum
204 Иначе
207   Записывает в ReadPos значение -RolloverState
208   Записывает в ReadPointer значение InternalBuffer - RolloverState
```

<a id="sym-1550489"></a>

## Audio::FAlignedBlockBuffer::InspectSamples

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 212 · function

```
const float * Audio::FAlignedBlockBuffer::InspectSamples(int32 InNum,int32 InOffset)
```

AST · строки 212–267

```
214 Вызывает checkf(0 == (InOffset % FloatAlignment), TEXT("InOffset must divisible by alignment"))
215 Вызывает checkf(InNum <= MaxNumInspectSamples, TEXT("Requested samples [%d] are more than maximum [%d]"), InNum, MaxNumInspectSamples)
216 Вызывает checkf((InNum + InOffset) <= WriteCount, TEXT("Buffer underflow"))
217 Вызывает checkf(InOffset >= 0, TEXT("InOffset must be greater than 0"))
219 Если (InNum < 1)
221   Возвращает nullptr
224 Если (InNum > MaxNumInspectSamples)
227   Вызывает SetMaxNumInspectSamples(InNum)
230 Если ((InNum + InOffset) > WriteCount)
235   Возвращает nullptr
238 Если (InOffset < 0)
241   Записывает в InOffset значение 0
244 Объявляет — int32 StartPos = ReadPos + InOffset;
245 Объявляет — int32 EndPos = StartPos + InNum;
247 Цикл с условием — while (StartPos > SampleCapacity)
249   Обновляет StartPos операцией -= с SampleCapacity
250   Обновляет EndPos операцией -= с SampleCapacity
253 Если (EndPos < SampleCapacity)
255   Возвращает &InternalBuffer[StartPos]
257 Иначе
259   Объявляет — int32 NumFirstHalf = SampleCapacity - StartPos;
261   Вызывает CopyFloatArray(RolloverBuffer, &InternalBuffer[StartPos], NumFirstHalf)
263   Вызывает CopyFloatArray(&RolloverBuffer[NumFirstHalf], InternalBuffer, InNum - NumFirstHalf)
265   Возвращает RolloverBuffer
```

<a id="sym-1550490"></a>

## Audio::FAlignedBlockBuffer::ClearSamples

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 269 · function

```
void Audio::FAlignedBlockBuffer::ClearSamples()
```

AST · строки 269–280

```
271 Вызывает ZeroFloatArray(InternalBuffer, SampleCapacity)
272 Вызывает ZeroFloatArray(RolloverBuffer, MaxNumInspectSamples)
274 Записывает в ReadPointer значение InternalBuffer
275 Записывает в WritePointer значение InternalBuffer
276 Записывает в ReadPos значение 0
277 Записывает в WritePos значение 0
279 Записывает в WriteCount значение 0
```

<a id="sym-1550491"></a>

## Audio::FAlignedBlockBuffer::GetMaxNumInspectSamples

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 282 · function

```
int32 Audio::FAlignedBlockBuffer::GetMaxNumInspectSamples() const
```

AST · строки 282–285

```
284 Возвращает MaxNumInspectSamples
```

<a id="sym-1550492"></a>

## Audio::FAlignedBlockBuffer::SetMaxNumInspectSamples

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 287 · function

```
void Audio::FAlignedBlockBuffer::SetMaxNumInspectSamples(int32 InMax)
```

AST · строки 287–296

```
289 Если (InMax > MaxNumInspectSamples)
291   Вызывает FreeFloatArray(RolloverBuffer)
292   Записывает в RolloverBuffer значение AllocateAlignedFloatArray(InMax)
295 Записывает в MaxNumInspectSamples значение InMax
```

<a id="sym-1550493"></a>

## Audio::FAlignedBlockBuffer::AllocateAlignedFloatArray

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 298 · function

```
float * Audio::FAlignedBlockBuffer::AllocateAlignedFloatArray(int32 InNum) const
```

AST · строки 298–302

```
300 Объявляет — int32 Size = InNum * sizeof(float);
301 Возвращает (float*)FMemory::Malloc(Size, AllocByteAlignment)
```

<a id="sym-1550494"></a>

## Audio::FAlignedBlockBuffer::FreeFloatArray

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 304 · function

```
void Audio::FAlignedBlockBuffer::FreeFloatArray(float * & Array) const
```

AST · строки 304–308

```
306 Вызывает FMemory::Free(Array)
307 Записывает в Array значение nullptr
```

<a id="sym-1550495"></a>

## Audio::FAlignedBlockBuffer::ZeroFloatArray

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 310 · function

```
void Audio::FAlignedBlockBuffer::ZeroFloatArray(float * InArray,int32 InNum) const
```

AST · строки 310–317

```
312 Если (InNum > 0)
314   Объявляет — int32 Size = InNum * sizeof(float);
315   Вызывает FMemory::Memset(InArray, 0, Size)
```

<a id="sym-1550496"></a>

## Audio::FAlignedBlockBuffer::CopyFloatArray

Source/Runtime/SignalProcessing/Private/AlignedBlockBuffer.cpp, строка 319 · function

```
void Audio::FAlignedBlockBuffer::CopyFloatArray(float * ToArray,const float * FromArray,int32 InNum) const
```

AST · строки 319–326

```
321 Если (InNum > 0)
323   Объявляет — int32 Size = InNum * sizeof(float);
324   Вызывает FMemory::Memcpy(ToArray, FromArray, Size)
```

<a id="sym-1550497"></a>

## Audio::FDelayAPF::FDelayAPF

Source/Runtime/SignalProcessing/Private/AllPassFilter.cpp, строка 7 · function

```
Audio::FDelayAPF::FDelayAPF()
```

AST · строки 7–10

```
8 Инициализирует — : G(0.0f)
9 Пустое тело функции.
```

<a id="sym-1550498"></a>

## Audio::FDelayAPF::~FDelayAPF

Source/Runtime/SignalProcessing/Private/AllPassFilter.cpp, строка 12 · function

```
Audio::FDelayAPF::~FDelayAPF()
```

AST · строки 12–14

```
13 Пустое тело функции.
```

<a id="sym-1550499"></a>

## Audio::FDelayAPF::ProcessAudioSample

Source/Runtime/SignalProcessing/Private/AllPassFilter.cpp, строка 16 · function

```
float Audio::FDelayAPF::ProcessAudioSample(const float InputSample)
```

AST · строки 16–36

```
19 Объявляет — const float WnD = this->Read();
22 Если (ReadIndex == WriteIndex)
24   Вызывает this->WriteDelayAndInc(InputSample)
25   Возвращает InputSample
29 Объявляет — const float Wn = InputSample + G*WnD;
32 Объявляет — const float Yn = -G*Wn + WnD;
34 Вызывает this->WriteDelayAndInc(Wn)
35 Возвращает Yn
```

<a id="sym-1550500"></a>

## Audio::FAllPassFractionalDelay::FAllPassFractionalDelay

Source/Runtime/SignalProcessing/Private/AllPassFractionalDelay.cpp, строка 10 · function

```
Audio::FAllPassFractionalDelay::FAllPassFractionalDelay(int32 InMaxDelay,int32 InNumInternalBufferSamples)
```

AST · строки 10–47

```
11 Инициализирует — : MaxDelay(InMaxDelay) , NumInternalBufferSamples(InNumInternalBufferSamples) , Z1(0.0f)
15 Вызывает checkf(MaxDelay > 0, TEXT("Maximum delay must be greater than zero"))
16 Вызывает checkf(InNumInternalBufferSamples > 0, TEXT("Internal buffer length must be greater than zero"))
19 Если (MaxDelay < 1)
21   Записывает в MaxDelay значение 1
23 Если (InNumInternalBufferSamples < 1)
25   Записывает в InNumInternalBufferSamples значение 32
29 Записывает в DelayLine значение MakeUnique<FAlignedBlockBuffer>((2 * MaxDelay) + NumInternalBufferSamples, MaxDelay + NumInternalBufferSamples)
30 Вызывает DelayLine->AddZeros(MaxDelay)
32 Вызывает Coefficients.Reset(NumInternalBufferSamples)
33 Вызывает FractionalDelays.Reset(NumInternalBufferSamples)
34 Вызывает IntegerDelays.Reset(NumInternalBufferSamples)
35 Вызывает IntegerDelayOffsets.Reset(NumInternalBufferSamples)
37 Вызывает Coefficients.AddUninitialized(NumInternalBufferSamples)
38 Вызывает FractionalDelays.AddUninitialized(NumInternalBufferSamples)
39 Вызывает IntegerDelays.AddUninitialized(NumInternalBufferSamples)
40 Вызывает IntegerDelayOffsets.AddUninitialized(NumInternalBufferSamples)
43 Цикл — for (int32 i = 0; i < InNumInternalBufferSamples; i++)
45   Записывает в IntegerDelayOffsets[i] значение i + MaxDelay
```

<a id="sym-1550501"></a>

## Audio::FAllPassFractionalDelay::~FAllPassFractionalDelay

Source/Runtime/SignalProcessing/Private/AllPassFractionalDelay.cpp, строка 51 · function

```
Audio::FAllPassFractionalDelay::~FAllPassFractionalDelay()
```

AST · строки 51–52

```
52 Пустое тело функции.
```

<a id="sym-1550502"></a>

## Audio::FAllPassFractionalDelay::Reset

Source/Runtime/SignalProcessing/Private/AllPassFractionalDelay.cpp, строка 55 · function

```
void Audio::FAllPassFractionalDelay::Reset()
```

AST · строки 55–60

```
57 Вызывает DelayLine->ClearSamples()
58 Вызывает DelayLine->AddZeros(MaxDelay)
59 Записывает в Z1 значение 0.0f
```

<a id="sym-1550503"></a>

## Audio::FAllPassFractionalDelay::ProcessAudio

Source/Runtime/SignalProcessing/Private/AllPassFractionalDelay.cpp, строка 63 · function

```
void Audio::FAllPassFractionalDelay::ProcessAudio(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InDelays,FAlignedFloatBuffer & OutSamples)
```

AST · строки 63–86

```
65 Объявляет — const int32 InNum = InSamples.Num();
66 Вызывает checkf(InNum == InDelays.Num(), TEXT("Input buffers must be equal length."))
69 Вызывает OutSamples.Reset(InNum)
70 Вызывает OutSamples.AddUninitialized(InNum)
72 Объявляет — float* OutSampleData = OutSamples.GetData();
73 Объявляет — const float* InSampleData = InSamples.GetData();
74 Объявляет — const float* InDelayData = InDelays.GetData();
77 Объявляет — int32 LeftOver = InNum;
78 Объявляет — int32 BufferPos = 0;
79 Цикл с условием — while (LeftOver > 0)
81   Объявляет — int32 NumToProcess = FMath::Min(LeftOver, NumInternalBufferSamples);
82   Вызывает ProcessAudioBlock(&InSampleData[BufferPos], &InDelayData[BufferPos], NumToProcess, &OutSampleData[BufferPos])
83   Обновляет BufferPos операцией += с NumToProcess
84   Обновляет LeftOver операцией -= с NumToProcess
```

<a id="sym-1550504"></a>

## Audio::FAllPassFractionalDelay::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/AllPassFractionalDelay.cpp, строка 88 · function

```
void Audio::FAllPassFractionalDelay::ProcessAudioBlock(const float * InSamples,const float * InDelays,const int32 InNum,float * OutSamples)
```

AST · строки 88–162

```
90 Вызывает checkf(0 == (InNum % 4), TEXT("Array length must be multiple of 4"))
93 Объявляет — const int32* IntegerDelayOffsetData = IntegerDelayOffsets.GetData();
94 Объявляет — int32* IntegerDelayData = IntegerDelays.GetData();
95 Объявляет — float* FractionalDelayData = FractionalDelays.GetData();
96 Объявляет — float* CoefficientsData = Coefficients.GetData();
98 Вызывает FMemory::Memcpy(FractionalDelayData, InDelays, InNum * sizeof(float))
101 Объявляет — const VectorRegister4Float VTwoAndAHalf = MakeVectorRegister(2.5f, 2.5f, 2.5f, 2.5f);
102 Объявляет — const VectorRegister4Float VMaxDelay = MakeVectorRegister((float)MaxDelay, (float)MaxDelay, (float)MaxDelay, (float)MaxDelay);
103 Цикл — for (int32 i = 0; i < InNum; i += 4)
105   Вызывает checkf(FractionalDelayData[i] <= MaxDelay, TEXT("Delay exceeds maximum"))
106   Вызывает checkf(FractionalDelayData[i + 1] <= MaxDelay, TEXT("Delay exceeds maximum"))
107   Вызывает checkf(FractionalDelayData[i + 2] <= MaxDelay, TEXT("Delay exceeds maximum"))
108   Вызывает checkf(FractionalDelayData[i + 3] <= MaxDelay, TEXT("Delay exceeds maximum"))
112   Объявляет — VectorRegister4Float VFractionalDelays = VectorLoad(&FractionalDelayData[i]);
113   Записывает в VFractionalDelays значение VectorMax(VFractionalDelays, GlobalVectorConstants::FloatOneHalf)
115   Записывает в VFractionalDelays значение VectorMin(VFractionalDelays, VMaxDelay)
119   Записывает в VFractionalDelays значение VectorAdd(VFractionalDelays, GlobalVectorConstants::FloatOneHalf)
121   Объявляет — VectorRegister4Float VFloorDelays = VectorFloor(VFractionalDelays);
123   Записывает в VFractionalDelays значение VectorSubtract(VFractionalDelays, VFloorDelays)
127   Объявляет — VectorRegister4Float VCoefficients = VectorSubtract(VFractionalDelays, GlobalVectorConstants::FloatOneHalf);
129   Объявляет — VectorRegister4Float VDenominator = VectorSubtract(VTwoAndAHalf, VFractionalDelays);
131   Записывает в VCoefficients значение VectorDivide(VCoefficients, VDenominator)
132   Вызывает VectorStore(VCoefficients, &Coefficients[i])
135   Объявляет — VectorRegister4Int VIntegerDelays = VectorFloatToInt(VFloorDelays);
136   Объявляет — VectorRegister4Int VIntegerDelayOffset = VectorIntLoadAligned(&IntegerDelayOffsetData[i]);
138   Вызывает VectorIntStoreAligned(VectorIntSubtract(VIntegerDelayOffset, VIntegerDelays), &IntegerDelayData[i])
142 Вызывает DelayLine->AddSamples(InSamples, InNum)
145 Объявляет — const float* DelayData = DelayLine->InspectSamples(InNum + MaxDelay);
146 Объявляет — int32 DelayPos;
147 Если (InNum > 0)
149   Записывает в DelayPos значение IntegerDelayData[0]
150   Записывает в OutSamples[0] значение DelayData[DelayPos - 1] + CoefficientsData[0] * DelayData[DelayPos] - CoefficientsData[0] * Z1
151   Цикл — for (int32 i = 1; i < InNum; i++)
153     Записывает в DelayPos значение IntegerDelayData[i]
154     Записывает в OutSamples[i] значение DelayData[DelayPos - 1] + CoefficientsData[i] * DelayData[DelayPos] - CoefficientsData[i] * OutSamples[i - 1]
157   Записывает в Z1 значение OutSamples[InNum - 1]
161 Вызывает DelayLine->RemoveSamples(InNum)
```

<a id="sym-1550505"></a>

## Audio::EncodeMonoAmbisonicMixIn

Source/Runtime/SignalProcessing/Private/Ambisonics.cpp, строка 8 · function

```
void Audio::EncodeMonoAmbisonicMixIn(TArrayView<const float> Src,TArrayView<float * > Dst,TArrayView<const float> AmbisonicGains)
```

AST · строки 8–22

```
11 Вызывает checkSlow(Dst.Num() == AmbisonicGains.Num())
13 Объявляет — const int32 NumFrames = Src.Num();
14 Объявляет — const int32 NumAmbisonicChannels = AmbisonicGains.Num();
15 Объявляет — const float* Gains = AmbisonicGains.GetData();
16 Объявляет — float** DstChannels = Dst.GetData();
18 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumAmbisonicChannels; ++ChannelIndex)
20   Вызывает ArrayMixIn(Src, MakeArrayView(DstChannels[ChannelIndex], NumFrames), Gains[ChannelIndex])
```

<a id="sym-1550506"></a>

## Audio::DecodeMonoAmbisonicMixIn

Source/Runtime/SignalProcessing/Private/Ambisonics.cpp, строка 23 · function

```
void Audio::DecodeMonoAmbisonicMixIn(TArrayView<const float * > Src,TArrayView<float> Dst,TArrayView<const float> AmbisonicGains)
```

AST · строки 23–37

```
26 Вызывает checkSlow(Src.Num() == AmbisonicGains.Num())
28 Объявляет — const int32 NumFrames = Dst.Num();
29 Объявляет — const int32 NumAmbisonicChannels = Src.Num();
30 Объявляет — const float* Gains = AmbisonicGains.GetData();
31 Объявляет — const float** SrcChannels = Src.GetData();
33 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumAmbisonicChannels; ++ChannelIndex)
35   Вызывает ArrayMixIn(MakeArrayView(SrcChannels[ChannelIndex], NumFrames), Dst, Gains[ChannelIndex])
```

<a id="sym-1550507"></a>

## Audio::FAmp::FAmp

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 8 · function

```
Audio::FAmp::FAmp()
```

AST · строки 8–29

```
9 Инициализирует — : VoiceId(0) , LeftGain(0.0f) , RightGain(0.0f) , TargetLeftGain(0.0f) , TargetRightGain(0.0f) , TargetDeltaSamples(0) , CurrentLerpSample(0) , TargetLeftSlope(0.0f) , TargetRightSlope(0.0f) , GainMin(0.0f) , GainMax(1.0f) , GainControl(1.0f) , GainVelocity(1.0f) , GainMod(1.0f) , GainEnv(1.0f) , Pan(0.0f) , PanMod(0.0f) , ModMatrix(nullptr) , bChanged(false)
28 Пустое тело функции.
```

<a id="sym-1550508"></a>

## Audio::FAmp::~FAmp

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 31 · function

```
Audio::FAmp::~FAmp()
```

AST · строки 31–33

```
32 Пустое тело функции.
```

<a id="sym-1550509"></a>

## Audio::FAmp::Init

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 35 · function

```
void Audio::FAmp::Init(const int32 InVoiceId,FModulationMatrix * InModMatrix)
```

AST · строки 35–58

```
37 Записывает в VoiceId значение InVoiceId
38 Записывает в ModMatrix значение InModMatrix
41 Записывает в TargetDeltaSamples значение 256
43 Если (ModMatrix)
45   Записывает в GainScaleDest значение ModMatrix->CreatePatchDestination(VoiceId, 1, 1.0f)
46   Записывает в GainEnvDest значение ModMatrix->CreatePatchDestination(VoiceId, 1, 1.0f)
47   Записывает в GainPanDest значение ModMatrix->CreatePatchDestination(VoiceId, 1, 1.0f)
49   Вызывает GainScaleDest.SetName("GainScaleDest")
51   Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
52     Записывает в GainScaleDest.Name значение TEXT("GainScaleDest")
53     Записывает в GainEnvDest.Name значение TEXT("GainEnvDest")
54     Записывает в GainPanDest.Name значение TEXT("GainPanDest")
57 Записывает в bChanged значение true
```

<a id="sym-1550510"></a>

## Audio::FAmp::SetGainDb

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 60 · function

```
void Audio::FAmp::SetGainDb(const float InGainDb)
```

AST · строки 60–64

```
62 Записывает в GainControl значение ConvertToLinear(InGainDb)
63 Записывает в bChanged значение true
```

<a id="sym-1550511"></a>

## Audio::FAmp::SetGainModDb

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 66 · function

```
void Audio::FAmp::SetGainModDb(const float InGainModDb)
```

AST · строки 66–71

```
68 Записывает в GainMod значение ConvertToLinear(InGainModDb)
69 Записывает в GainMod значение GetUnipolar(GainMod)
70 Записывает в bChanged значение true
```

<a id="sym-1550512"></a>

## Audio::FAmp::SetGain

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 73 · function

```
void Audio::FAmp::SetGain(const float InGainLinear)
```

AST · строки 73–77

```
75 Записывает в GainControl значение InGainLinear
76 Записывает в bChanged значение true
```

<a id="sym-1550513"></a>

## Audio::FAmp::SetGainMod

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 79 · function

```
void Audio::FAmp::SetGainMod(const float InBipolarGainModLinear)
```

AST · строки 79–83

```
81 Записывает в GainMod значение GetUnipolar(InBipolarGainModLinear)
82 Записывает в bChanged значение true
```

<a id="sym-1550514"></a>

## Audio::FAmp::SetGainEnv

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 85 · function

```
void Audio::FAmp::SetGainEnv(const float InGainEnv)
```

AST · строки 85–89

```
87 Записывает в GainEnv значение InGainEnv
88 Записывает в bChanged значение true
```

<a id="sym-1550515"></a>

## Audio::FAmp::SetGainEnvDb

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 91 · function

```
void Audio::FAmp::SetGainEnvDb(const float InGainEnvDb)
```

AST · строки 91–94

```
93 Записывает в GainEnv значение ConvertToLinear(InGainEnvDb)
```

<a id="sym-1550516"></a>

## Audio::FAmp::SetGainRange

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 96 · function

```
void Audio::FAmp::SetGainRange(const float InMin,const float InMax)
```

AST · строки 96–101

```
98 Записывает в GainMin значение InMin
99 Записывает в GainMax значение InMax
100 Записывает в bChanged значение true
```

<a id="sym-1550517"></a>

## Audio::FAmp::SetVelocity

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 103 · function

```
void Audio::FAmp::SetVelocity(const float InVelocity)
```

AST · строки 103–107

```
105 Записывает в GainVelocity значение GetGainFromVelocity(InVelocity)
106 Записывает в bChanged значение true
```

<a id="sym-1550518"></a>

## Audio::FAmp::SetPan

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 109 · function

```
void Audio::FAmp::SetPan(const float InPan)
```

AST · строки 109–113

```
111 Записывает в Pan значение InPan
112 Записывает в bChanged значение true
```

<a id="sym-1550519"></a>

## Audio::FAmp::SetPanModulator

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 115 · function

```
void Audio::FAmp::SetPanModulator(const float InPanMod)
```

AST · строки 115–119

```
117 Записывает в PanMod значение InPanMod
118 Записывает в bChanged значение true
```

<a id="sym-1550520"></a>

## Audio::FAmp::Update

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 121 · function

```
void Audio::FAmp::Update()
```

AST · строки 121–154

```
123 Если (ModMatrix)
125   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, GainScaleDest, GainMod)
126   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, GainEnvDest, GainEnv)
127   Обновляет bChanged операцией |= с ModMatrix->GetDestinationValue(VoiceId, GainPanDest, PanMod)
130 Если (bChanged)
132   Записывает в bChanged значение false
135   Объявляет — const float PanSum = FMath::Clamp(Pan + PanMod, -1.0f, 1.0f);
136   Объявляет — float PanLeft = 0.0f;
137   Объявляет — float PanRight = 0.0f;
138   Вызывает GetStereoPan(PanSum, PanLeft, PanRight)
142   Объявляет — float GainProduct = GainControl * GainMod * GainVelocity * GainEnv;
144   Записывает в GainProduct значение FMath::Clamp(GainProduct, GainMin, GainMax)
147   Записывает в TargetLeftGain значение GainProduct * PanLeft
148   Записывает в TargetRightGain значение GainProduct * PanRight
150   Записывает в CurrentLerpSample значение 0
151   Записывает в TargetLeftSlope значение (TargetLeftGain - LeftGain) / TargetDeltaSamples
152   Записывает в TargetRightSlope значение (TargetRightGain - RightGain) / TargetDeltaSamples
```

<a id="sym-1550521"></a>

## Audio::FAmp::Generate

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 156 · function

```
void Audio::FAmp::Generate(float & OutGainLeft,float & OutGainRight)
```

AST · строки 156–167

```
158 Если (CurrentLerpSample < TargetDeltaSamples)
160   Обновляет LeftGain операцией += с TargetLeftSlope
161   Обновляет RightGain операцией += с TargetRightSlope
162   Операция — ++CurrentLerpSample
165 Обновляет OutGainLeft операцией *= с LeftGain
166 Обновляет OutGainRight операцией *= с RightGain
```

<a id="sym-1550522"></a>

## Audio::FAmp::ProcessAudio

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 169 · function

```
void Audio::FAmp::ProcessAudio(const float LeftIn,float * LeftOutput,float * RightOutput)
```

AST · строки 169–180

```
171 Если (CurrentLerpSample < TargetDeltaSamples)
173   Обновляет LeftGain операцией += с TargetLeftSlope
174   Обновляет RightGain операцией += с TargetRightSlope
175   Операция — ++CurrentLerpSample
178 Записывает в *LeftOutput значение (LeftIn * LeftGain)
179 Записывает в *RightOutput значение (LeftIn * RightGain)
```

<a id="sym-1550523"></a>

## Audio::FAmp::ProcessAudio

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 182 · function

```
void Audio::FAmp::ProcessAudio(const float LeftIn,const float RightIn,float * LeftOutput,float * RightOutput)
```

AST · строки 182–193

```
184 Если (CurrentLerpSample < TargetDeltaSamples)
186   Обновляет LeftGain операцией += с TargetLeftSlope
187   Обновляет RightGain операцией += с TargetRightSlope
188   Операция — ++CurrentLerpSample
191 Записывает в *LeftOutput значение (LeftIn * LeftGain)
192 Записывает в *RightOutput значение (RightIn * RightGain)
```

<a id="sym-1550524"></a>

## Audio::FAmp::Reset

Source/Runtime/SignalProcessing/Private/Amp.cpp, строка 195 · function

```
void Audio::FAmp::Reset()
```

AST · строки 195–199

```
197 Записывает в GainEnv значение 1.0f
198 Записывает в GainMod значение 1.0f
```

<a id="sym-1550525"></a>

## Audio::ComputeNextLinearAttenuation

Source/Runtime/SignalProcessing/Private/AudioBufferDistanceAttenuation.cpp, строка 9 · function

```
float Audio::ComputeNextLinearAttenuation(const FAudioBufferDistanceAttenuationSettings & InSettings,float InCurrentDistance)
```

AST · строки 9–40

```
11 Объявляет — float NextAttenuationDb = 0.0f;
12 Объявляет — const float Denom = FMath::Max(InSettings.DistanceRange.Y - InSettings.DistanceRange.X, SMALL_NUMBER);
13 Объявляет — const float Alpha = FMath::Clamp((InCurrentDistance - InSettings.DistanceRange.X) / Denom, 0.0f, 1.0f);
15 Объявляет — float CurveValue = 0.0f;
17 Если (InSettings.AttenuationCurve.Num() > 0)
19   Объявляет — bool bSuccess = InSettings.AttenuationCurve.Eval(Alpha, CurveValue);
21   Вызывает check(bSuccess)
23 Иначе
26   Записывает в CurveValue значение 1.0f - Alpha
32 Записывает в NextAttenuationDb значение FMath::Lerp(InSettings.AttenuationDbAtMaxRange, 0.0f, CurveValue)
34 Объявляет — float TargetAttenuationLinear = 0.0f;
35 Если (NextAttenuationDb > InSettings.AttenuationDbAtMaxRange)
37   Записывает в TargetAttenuationLinear значение Audio::ConvertToLinear(NextAttenuationDb)
39 Возвращает TargetAttenuationLinear
```

<a id="sym-1550526"></a>

## Audio::DistanceAttenuationProcessAudio

Source/Runtime/SignalProcessing/Private/AudioBufferDistanceAttenuation.cpp, строка 43 · function

```
void Audio::DistanceAttenuationProcessAudio(TArrayView<int16> & InOutBuffer,uint32 InNumChannels,float InDistance,const FAudioBufferDistanceAttenuationSettings & InSettings,float & InOutAttenuation)
```

AST · строки 43–73

```
45 Вызывает check(InOutBuffer.Num() > 0)
46 Вызывает check(InNumChannels > 0)
47 Вызывает check(InDistance >= 0.0f)
49 Объявляет — int32 FrameCount = InOutBuffer.Num() / InNumChannels;
50 Объявляет — float TargetAttenuationLinear = ComputeNextLinearAttenuation(InSettings, InDistance);
53 Объявляет — uint32 CurrentSampleIndex = 0;
57 Объявляет — float Gain = InOutAttenuation < 0.0f ? TargetAttenuationLinear : InOutAttenuation;
58 Объявляет — const float DeltaValue = (TargetAttenuationLinear - Gain) / FrameCount;
60 Цикл — for (int32 FrameIndex = 0; FrameIndex < FrameCount; ++FrameIndex)
62   Цикл — for (uint32 ChannelIndex = 0; ChannelIndex < InNumChannels; ++ChannelIndex)
64     Записывает в InOutBuffer[CurrentSampleIndex + ChannelIndex] значение InOutBuffer[CurrentSampleIndex + ChannelIndex] * Gain
67   Обновляет CurrentSampleIndex операцией += с InNumChannels
68   Обновляет Gain операцией += с DeltaValue
72 Записывает в InOutAttenuation значение TargetAttenuationLinear
```

<a id="sym-1550527"></a>

## Audio::DistanceAttenuationProcessAudio

Source/Runtime/SignalProcessing/Private/AudioBufferDistanceAttenuation.cpp, строка 75 · function

```
void Audio::DistanceAttenuationProcessAudio(TArrayView<float> & InOutBuffer,uint32 InNumChannels,float InDistance,const FAudioBufferDistanceAttenuationSettings & InSettings,float & InOutAttenuation)
```

AST · строки 75–92

```
77 Вызывает check(InOutBuffer.Num() > 0)
78 Вызывает check(InNumChannels > 0)
79 Вызывает check(InDistance >= 0.0f)
81 Объявляет — int32 FrameCount = InOutBuffer.Num() / InNumChannels;
82 Объявляет — float TargetAttenuationLinear = ComputeNextLinearAttenuation(InSettings, InDistance);
84 Объявляет — int32 NumSamples = (int32)(FrameCount * InNumChannels);
87 Объявляет — float Gain = InOutAttenuation < 0.0f ? TargetAttenuationLinear : InOutAttenuation;
88 Объявляет — TArrayView<float> InOutBufferView(InOutBuffer.GetData(), NumSamples);
89 Вызывает Audio::ArrayFade(InOutBufferView, Gain, TargetAttenuationLinear)
91 Записывает в InOutAttenuation значение TargetAttenuationLinear
```

<a id="sym-1550528"></a>

## Audio::FBaseChannelFormatConverter::~FBaseChannelFormatConverter

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 12 · prototype

```
Audio::FBaseChannelFormatConverter::~FBaseChannelFormatConverter()
```

Явное объявление · строки 12–12

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550529"></a>

## Audio::FBaseChannelFormatConverter::GetInputFormat

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 14 · function

```
const IChannelFormatConverter::FInputFormat & Audio::FBaseChannelFormatConverter::GetInputFormat() const
```

Границы Ctags · строки 14–17

```
16 Возвращает InputFormat
```

<a id="sym-1550530"></a>

## Audio::FBaseChannelFormatConverter::GetOutputFormat

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 19 · function

```
const IChannelFormatConverter::FOutputFormat & Audio::FBaseChannelFormatConverter::GetOutputFormat() const
```

Границы Ctags · строки 19–22

```
21 Возвращает OutputFormat
```

<a id="sym-1550531"></a>

## Audio::FBaseChannelFormatConverter::SetOutputGain

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 24 · function

```
void Audio::FBaseChannelFormatConverter::SetOutputGain(float InOutputGain,bool bFadeToGain)
```

AST · строки 24–37

```
26 Записывает в OutputGainState.bFadeToNextGain значение bFadeToGain
28 Если (bFadeToGain)
31   Записывает в OutputGainState.NextGain значение InOutputGain
33 Иначе
35   Записывает в OutputGainState.Gain значение InOutputGain
```

<a id="sym-1550532"></a>

## Audio::FBaseChannelFormatConverter::SetMixGain

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 39 · function

```
void Audio::FBaseChannelFormatConverter::SetMixGain(const FChannelMixEntry & InEntry,bool bFadeToGain)
```

Передаёт управление SetMixGain с аргументами InEntry.InputChannelIndex, InEntry.OutputChannelIndex, InEntry.Gain, bFadeToGain. Сам вызов записан как отдельная инструкция.

AST · строки 39–42

```
41 Вызывает SetMixGain(InEntry.InputChannelIndex, InEntry.OutputChannelIndex, InEntry.Gain, bFadeToGain)
```

<a id="sym-1550533"></a>

## Audio::FBaseChannelFormatConverter::SetMixGain

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 44 · function

```
void Audio::FBaseChannelFormatConverter::SetMixGain(int32 InInputChannelIndex,int32 InOutputChannelIndex,float InGain,bool bFadeToGain)
```

AST · строки 44–98

```
46 Объявляет — FChannelMixKey Key(InInputChannelIndex, InOutputChannelIndex);
48 Если ((InInputChannelIndex >= InputFormat.NumChannels) || (InInputChannelIndex < 0))
50   Вызывает UE_LOGF(LogSignalProcessing, Warning, "Skipping mix entry. Input channel (%d) does not exist for input format with %d channels.", InInputChannelIndex, InputFormat.NumChannels)
51   Завершает вызов без значения
54 Если ((InOutputChannelIndex >= OutputFormat.NumChannels) || (InOutputChannelIndex < 0))
56   Вызывает UE_LOGF(LogSignalProcessing, Warning, "Skipping mix entry. Output channel (%d) does not exist for output format with %d channels.", InOutputChannelIndex, OutputFormat.NumChannels)
57   Завершает вызов без значения
60 Если ((InGain == 0.f) && !bFadeToGain)
64   Вызывает ChannelMixStates.Remove(Key)
66 Иначе
68   Объявляет — FChannelMixState* State = ChannelMixStates.Find(Key);
70   Если (nullptr == State)
74     Объявляет — FChannelMixState& NewState = ChannelMixStates.Add(Key);
76     Записывает в NewState.InputChannelIndex значение InInputChannelIndex
77     Записывает в NewState.OutputChannelIndex значение InOutputChannelIndex
78     Записывает в NewState.Gain значение 0.f
80     Записывает в State значение &NewState
83   Вызывает check(nullptr != State)
85   Записывает в State->bFadeToNextGain значение bFadeToGain
87   Если (bFadeToGain)
90     Записывает в State->NextGain значение InGain
92   Иначе
95     Записывает в State->Gain значение InGain
```

<a id="sym-1550534"></a>

## Audio::FBaseChannelFormatConverter::GetTargetMixGain

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 100 · function

```
float Audio::FBaseChannelFormatConverter::GetTargetMixGain(int32 InInputChannelIndex,int32 InOutputChannelIndex) const
```

AST · строки 100–114

```
102 Объявляет — FChannelMixKey Key(InInputChannelIndex, InOutputChannelIndex);
104 Если (ChannelMixStates.Contains(Key))
106   Объявляет — const FChannelMixState& State = ChannelMixStates.FindChecked(Key);
110   Возвращает State.bFadeToNextGain ? State.NextGain : State.Gain
113 Возвращает 0.f
```

<a id="sym-1550535"></a>

## Audio::FBaseChannelFormatConverter::GetTargetOutputGain

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 116 · function

```
float Audio::FBaseChannelFormatConverter::GetTargetOutputGain() const
```

Выбирает возвращаемое выражение по условию OutputGainState.bFadeToNextGain. При истинном условии вычисляется OutputGainState.NextGain, при ложном — OutputGainState.Gain.

AST · строки 116–121

```
120 Возвращает OutputGainState.bFadeToNextGain ? OutputGainState.NextGain : OutputGainState.Gain
```

<a id="sym-1550536"></a>

## Audio::FBaseChannelFormatConverter::ProcessAudio

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 123 · function

```
void Audio::FBaseChannelFormatConverter::ProcessAudio(const TArray<FAlignedFloatBuffer> & InInputBuffers,TArray<FAlignedFloatBuffer> & OutOutputBuffers)
```

AST · строки 123–229

```
125 Операция — using FMixElement = TSortedMap<FChannelMixKey, FChannelMixState>::ElementType;
127 Вызывает check(InInputBuffers.Num() == InputFormat.NumChannels)
130 Цикл с условием — while (OutOutputBuffers.Num() < OutputFormat.NumChannels)
132   Вызывает OutOutputBuffers.Emplace()
135 Цикл — for (int32 i = 0; i < OutputFormat.NumChannels; i++)
138   Вызывает OutOutputBuffers[i].Reset()
139   Вызывает OutOutputBuffers[i].AddUninitialized(NumFramesPerCall)
142   Вызывает FMemory::Memset(OutOutputBuffers[i].GetData(), 0, sizeof(float) * NumFramesPerCall)
151 Объявляет — int32 CurrentInputChannelIndex = INDEX_NONE;
152 Объявляет — const FAlignedFloatBuffer* CurrentInputChannel = nullptr;
154 Объявляет — TArray<FChannelMixKey> EntriesToRemove;
157 Перебор — for (FMixElement& Element : ChannelMixStates)
159   Объявляет — FChannelMixState& MixState = Element.Value;
163   Если (MixState.InputChannelIndex != CurrentInputChannelIndex)
166     Объявляет — const FAlignedFloatBuffer& InputBuffer = InInputBuffers[MixState.InputChannelIndex];
168     Если (ensure(InputBuffer.Num() == NumFramesPerCall))
170       Записывает в CurrentInputChannelIndex значение MixState.InputChannelIndex
171       Записывает в CurrentInputChannel значение &InputBuffer
173     Иначе
175       Вызывает UE_LOGF(LogSignalProcessing, Warning, "Input buffer frame count (%d) does not match expected frame count (%d)", InputBuffer.Num(), NumFramesPerCall)
177       Записывает в CurrentInputChannelIndex значение INDEX_NONE
178       Записывает в CurrentInputChannel значение nullptr
180       Переходит к следующей итерации — continue;
184   Вызывает check(nullptr != CurrentInputChannel)
187   Объявляет — const float InitialGain = MixState.Gain * OutputGainState.Gain;
188   Объявляет — const float FinalMixGain = MixState.bFadeToNextGain ? MixState.NextGain : MixState.Gain;
189   Объявляет — const float FinalOutputGain = OutputGainState.bFadeToNextGain ? OutputGainState.NextGain : OutputGainState.Gain;
190   Объявляет — const float FinalGain = FinalMixGain * FinalOutputGain;
192   Если (FMath::IsNearlyEqual(InitialGain, FinalGain, 0.000001f))
195     Вызывает ArrayMultiplyAddInPlace(*CurrentInputChannel, FinalGain, OutOutputBuffers[MixState.OutputChannelIndex])
197   Иначе
200     Вызывает ArrayLerpAddInPlace(*CurrentInputChannel, InitialGain, FinalGain, OutOutputBuffers[MixState.OutputChannelIndex])
203   Если (MixState.bFadeToNextGain)
206     Записывает в MixState.bFadeToNextGain значение false
207     Записывает в MixState.Gain значение MixState.NextGain
209     Если (0.f == MixState.Gain)
212       Вызывает EntriesToRemove.Emplace(MixState)
217 Если (OutputGainState.bFadeToNextGain)
220   Записывает в OutputGainState.Gain значение OutputGainState.NextGain
221   Записывает в OutputGainState.bFadeToNextGain значение false
224 Перебор — for (const FChannelMixKey& Key : EntriesToRemove)
227   Вызывает ChannelMixStates.Remove(Key)
```

<a id="sym-1550537"></a>

## Audio::FBaseChannelFormatConverter::CreateBaseFormatConverter

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 231 · function

```
TUniquePtr<FBaseChannelFormatConverter> Audio::FBaseChannelFormatConverter::CreateBaseFormatConverter(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,TArrayView<const FChannelMixEntry> InMixEntries,int32 InNumFramesPerCall)
```

AST · строки 231–252

```
233 Если (InInputFormat.NumChannels < 1)
235   Вызывает UE_LOGF(LogSignalProcessing, Error, "Invalid input format channel count (%d). Must be greater than zero", InInputFormat.NumChannels)
236   Возвращает TUniquePtr<FBaseChannelFormatConverter>(nullptr)
239 Если (InOutputFormat.NumChannels < 1)
241   Вызывает UE_LOGF(LogSignalProcessing, Error, "Invalid output format channel count (%d). Must be greater than zero", InOutputFormat.NumChannels)
242   Возвращает TUniquePtr<FBaseChannelFormatConverter>(nullptr)
245 Если (InNumFramesPerCall < 1)
247   Вызывает UE_LOGF(LogSignalProcessing, Error, "Invalid num frames per call (%d). Must be greater than zero", InNumFramesPerCall)
248   Возвращает TUniquePtr<FBaseChannelFormatConverter>(nullptr)
251 Возвращает TUniquePtr<FBaseChannelFormatConverter>(new FBaseChannelFormatConverter(InInputFormat, InOutputFormat, InMixEntries, InNumFramesPerCall))
```

<a id="sym-1550538"></a>

## Audio::FBaseChannelFormatConverter::FBaseChannelFormatConverter

Source/Runtime/SignalProcessing/Private/AudioChannelFormatConverter.cpp, строка 254 · function

```
Audio::FBaseChannelFormatConverter::FBaseChannelFormatConverter(const FInputFormat & InInputFormat,const FOutputFormat & InOutputFormat,TArrayView<const FChannelMixEntry> InMixEntries,int32 InNumFramesPerCall)
```

AST · строки 254–269

```
255 Инициализирует — : InputFormat(InInputFormat) , OutputFormat(InOutputFormat) , NumFramesPerCall(InNumFramesPerCall)
259 Вызывает check(InputFormat.NumChannels > 0)
260 Вызывает check(OutputFormat.NumChannels > 0)
261 Вызывает check(InNumFramesPerCall > 0)
263 Объявляет — const bool bFadeToGain = false;
265 Перебор — for (const FChannelMixEntry& Entry : InMixEntries)
267   Вызывает SetMixGain(Entry, bFadeToGain)
```

<a id="sym-1550539"></a>

## Audio::ChannelUtils::GetChannelTypeAtIndex

Source/Runtime/SignalProcessing/Private/AudioChannelUtils.cpp, строка 10 · function

```
bool Audio::ChannelUtils::GetChannelTypeAtIndex(const int32 Index,EAudioMixerChannel::Type & OutType)
```

AST · строки 10–100

```
13 Объявляет — auto CreateDefaultChannelOrder = []() { // Create a hard-coded default channel order TArray<EAudioMixerChannel::Type> DefaultChannelOrder { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::FrontCenter, EAudioMixerChannel::LowFrequency, EAudioMixerChannel::SideLeft, EAudioMixerChannel::SideRight, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight }; TArray<EAudioMixerChannel::Type> ChannelMapOverride = DefaultChannelOrder; check(DefaultChannelOrder.Num() == AUDIO_MIXER_MAX_OUTPUT_CHANNELS); check(ChannelMapOverride.Num() == AUDIO_MIXER_MAX_OUTPUT_CHANNELS); // Now check the ini file to see if this is overridden bool bOverridden = false; for (int32 i = 0; i < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++i) { int32 ChannelPositionOverride = 0; const TCHAR* ChannelName = EAudioMixerChannel::ToString(DefaultChannelOrder[i]); if (GConfig->GetInt(TEXT("AudioDefaultChannelOrder"), ChannelName, ChannelPositionOverride, GEngineIni)) { if (ChannelPositionOverride >= 0 && ChannelPositionOverride < AUDIO_MIXER_MAX_OUTPUT_CHANNELS) { bOverridden = true; ChannelMapOverride[ChannelPositionOverride] = DefaultChannelOrder[i]; } else { UE_LOGF(LogSignalProcessing, Error, "Invalid channel index '%d' in AudioDefaultChannelOrder in ini file.", i); bOverridden = false; break; } } } // Now validate that there's no duplicates. if (bOverridden) { bool bIsValid = true; for (int32 i = 0; i < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++i) { for (int32 j = 0; j < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++j) { if (j != i && ChannelMapOverride[j] == ChannelMapOverride[i]) { bIsValid = false; break; } } } if (!bIsValid) { UE_LOGF(LogSignalProcessing, Error, "Invalid channel index or duplicate entries in AudioDefaultChannelOrder in ini file."); } else { for (int32 i = 0; i < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++i) { DefaultChannelOrder[i] = ChannelMapOverride[i]; } } } return DefaultChannelOrder; };
91 Объявляет — static const TArray<EAudioMixerChannel::Type> DefaultChannelOrder = CreateDefaultChannelOrder();
93 Если (Index >= 0 && Index < AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
95   Записывает в OutType значение DefaultChannelOrder[Index]
96   Возвращает true
99 Возвращает false
```

<a id="sym-1550540"></a>

## Audio::ChannelUtils::GetChannelTypeAtIndex::__anon59d628f90102

Source/Runtime/SignalProcessing/Private/AudioChannelUtils.cpp, строка 14 · function

```
Audio::ChannelUtils::GetChannelTypeAtIndex::__anon59d628f90102()
```

Лямбда AST · строки 14–89

```
13 Захват лямбды — []
16 Объявляет — TArray<EAudioMixerChannel::Type> DefaultChannelOrder { EAudioMixerChannel::FrontLeft, EAudioMixerChannel::FrontRight, EAudioMixerChannel::FrontCenter, EAudioMixerChannel::LowFrequency, EAudioMixerChannel::SideLeft, EAudioMixerChannel::SideRight, EAudioMixerChannel::BackLeft, EAudioMixerChannel::BackRight };
28 Объявляет — TArray<EAudioMixerChannel::Type> ChannelMapOverride = DefaultChannelOrder;
30 Вызывает check(DefaultChannelOrder.Num() == AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
31 Вызывает check(ChannelMapOverride.Num() == AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
34 Объявляет — bool bOverridden = false;
36 Цикл — for (int32 i = 0; i < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++i)
38   Объявляет — int32 ChannelPositionOverride = 0;
40   Объявляет — const TCHAR* ChannelName = EAudioMixerChannel::ToString(DefaultChannelOrder[i]);
42   Если (GConfig->GetInt(TEXT("AudioDefaultChannelOrder"), ChannelName, ChannelPositionOverride, GEngineIni))
44     Если (ChannelPositionOverride >= 0 && ChannelPositionOverride < AUDIO_MIXER_MAX_OUTPUT_CHANNELS)
46       Записывает в bOverridden значение true
47       Записывает в ChannelMapOverride[ChannelPositionOverride] значение DefaultChannelOrder[i]
49     Иначе
51       Вызывает UE_LOGF(LogSignalProcessing, Error, "Invalid channel index '%d' in AudioDefaultChannelOrder in ini file.", i)
52       Записывает в bOverridden значение false
53       Выходит из ближайшего цикла или switch — break;
59 Если (bOverridden)
61   Объявляет — bool bIsValid = true;
63   Цикл — for (int32 i = 0; i < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++i)
65     Цикл — for (int32 j = 0; j < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++j)
67       Если (j != i && ChannelMapOverride[j] == ChannelMapOverride[i])
69         Записывает в bIsValid значение false
70         Выходит из ближайшего цикла или switch — break;
75   Если (!bIsValid)
77     Вызывает UE_LOGF(LogSignalProcessing, Error, "Invalid channel index or duplicate entries in AudioDefaultChannelOrder in ini file.")
79   Иначе
81     Цикл — for (int32 i = 0; i < AUDIO_MIXER_MAX_OUTPUT_CHANNELS; ++i)
83       Записывает в DefaultChannelOrder[i] значение ChannelMapOverride[i]
88 Возвращает DefaultChannelOrder
```

<a id="sym-1550541"></a>

## Audio::ChannelUtils::GetChannelWeight

Source/Runtime/SignalProcessing/Private/AudioChannelUtils.cpp, строка 102 · function

```
float Audio::ChannelUtils::GetChannelWeight(EAudioMixerChannel::Type InType)
```

AST · строки 102–134

```
104 Операция — static_assert(static_cast<int32>(EAudioMixerChannel::ChannelTypeCount) == 19, "Possibly missing channel type");
106 Выбор ветви — switch (InType)
108   Ветка EAudioMixerChannel::LowFrequency
109     Возвращает 0.f
111   Ветка EAudioMixerChannel::BackLeft
112   Ветка EAudioMixerChannel::BackRight
113   Ветка EAudioMixerChannel::SideLeft
114   Ветка EAudioMixerChannel::SideRight
116     Возвращает FMath::Sqrt(2.f)
118   Ветка EAudioMixerChannel::FrontLeft
119   Ветка EAudioMixerChannel::FrontRight
120   Ветка EAudioMixerChannel::FrontCenter
121   Ветка EAudioMixerChannel::FrontLeftOfCenter
122   Ветка EAudioMixerChannel::FrontRightOfCenter
123   Ветка EAudioMixerChannel::BackCenter
124   Ветка EAudioMixerChannel::TopCenter
125   Ветка EAudioMixerChannel::TopFrontLeft
126   Ветка EAudioMixerChannel::TopFrontCenter
127   Ветка EAudioMixerChannel::TopFrontRight
128   Ветка EAudioMixerChannel::TopBackLeft
129   Ветка EAudioMixerChannel::TopBackCenter
130   Ветка EAudioMixerChannel::TopBackRight
131   Ветка default
132     Возвращает 1.f
```

<a id="sym-1550542"></a>

## BreakWhenAudible

Source/Runtime/SignalProcessing/Private/AudioDebuggingUtilities.cpp, строка 9 · function

```
void BreakWhenAudible(float * InBuffer,int32 NumSamples)
```

AST · строки 9–20

```
11 Объявляет — static const float AudibilityThreshold = Audio::ConvertToLinear(-40.0f);
13 Объявляет — TArrayView<const float> InBufferView(InBuffer, NumSamples);
14 Объявляет — float BufferAmplitude = Audio::ArrayGetAverageAbsValue(InBufferView);
16 Если (BufferAmplitude > AudibilityThreshold)
18   Вызывает PLATFORM_BREAK()
```

<a id="sym-1550543"></a>

## BreakWhenTooLoud

Source/Runtime/SignalProcessing/Private/AudioDebuggingUtilities.cpp, строка 22 · function

```
void BreakWhenTooLoud(float * InBuffer,int32 NumSamples)
```

AST · строки 22–33

```
24 Объявляет — static const float PainThreshold = Audio::ConvertToLinear(3.0f);
26 Объявляет — TArrayView<const float> InBufferView(InBuffer, NumSamples);
27 Объявляет — float BufferAmplitude = Audio::ArrayGetAverageAbsValue(InBufferView);
29 Если (BufferAmplitude > PainThreshold)
31   Вызывает PLATFORM_BREAK()
```

<a id="sym-1550544"></a>

## Audio::GenerateRectangularWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 21 · function

```
void Audio::GenerateRectangularWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels)
```

AST · строки 21–29

```
23 Объявляет — int32 NumSamples = NumFrames * NumChannels;
24 Вызывает check(NumSamples >= 0)
25 Цикл — for (int32 i = 0; i < NumSamples; i++)
27   Записывает в WindowBuffer[i] значение 1.f
```

<a id="sym-1550545"></a>

## Audio::GenerateHammingWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 31 · function

```
void Audio::GenerateHammingWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

AST · строки 31–47

```
33 Объявляет — const int32 N = bIsPeriodic ? NumFrames : NumFrames - 1;
34 Объявляет — const float PhaseDelta = 2.0f * PI / N;
35 Объявляет — float Phase = 0.0f;
37 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
39   Объявляет — const float Value = 0.54 - (0.46f * FMath::Cos(Phase));
40   Обновляет Phase операцией += с PhaseDelta
42   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
44     Записывает в WindowBuffer[FrameIndex * NumChannels + ChannelIndex] значение Value
```

<a id="sym-1550546"></a>

## Audio::GenerateHannWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 49 · function

```
void Audio::GenerateHannWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

AST · строки 49–65

```
51 Объявляет — const int32 N = bIsPeriodic ? NumFrames : NumFrames - 1;
52 Объявляет — const float PhaseDelta = 2.0f * PI / N;
53 Объявляет — float Phase = 0.0f;
55 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
57   Объявляет — const float Value = 0.5f * (1 - FMath::Cos(Phase));
58   Обновляет Phase операцией += с PhaseDelta
60   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
62     Записывает в WindowBuffer[FrameIndex * NumChannels + ChannelIndex] значение Value
```

<a id="sym-1550547"></a>

## Audio::GenerateBlackmanWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 67 · function

```
void Audio::GenerateBlackmanWindow(float * WindowBuffer,int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

AST · строки 67–96

```
69 Объявляет — const int32 N = bIsPeriodic ? NumFrames : NumFrames - 1;
70 Объявляет — const int32 Midpoint = (N % 2) ? (N + 1) / 2 : N / 2;
72 Объявляет — const float PhaseDelta = 2.0f * PI / (N - 1);
73 Объявляет — float Phase = 0.0f;
76 Цикл — for (int32 FrameIndex = 0; FrameIndex <= Midpoint && FrameIndex < NumFrames; FrameIndex++)
78   Объявляет — const float Value = 0.42f - 0.5 * FMath::Cos(Phase) + 0.08 * FMath::Cos(2 * Phase);
79   Обновляет Phase операцией += с PhaseDelta
81   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
83     Записывает в WindowBuffer[FrameIndex * NumChannels + ChannelIndex] значение Value
88 Цикл — for (int32 FrameIndex = Midpoint + 1; FrameIndex < NumFrames; FrameIndex++)
90   Объявляет — const float Value = WindowBuffer[Midpoint - (FrameIndex - Midpoint)];
91   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
93     Записывает в WindowBuffer[FrameIndex * NumChannels + ChannelIndex] значение Value
```

<a id="sym-1550548"></a>

## Audio::GenerateWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 98 · function

```
void Audio::GenerateWindow(float * InOutWindowBuffer,EWindowType InType,int32 InNumFrames,int32 InNumChannels,bool bIsPeriodic)
```

AST · строки 98–124

```
100 Выбор ветви — switch (InType)
102   Ветка EWindowType::None
103     Вызывает GenerateRectangularWindow(InOutWindowBuffer, InNumFrames, InNumChannels)
104     Выходит из ближайшего цикла или switch — break;
106   Ветка EWindowType::Hamming
107     Вызывает GenerateHammingWindow(InOutWindowBuffer, InNumFrames, InNumChannels, bIsPeriodic)
108     Выходит из ближайшего цикла или switch — break;
110   Ветка EWindowType::Hann
111     Вызывает GenerateHannWindow(InOutWindowBuffer, InNumFrames, InNumChannels, bIsPeriodic)
112     Выходит из ближайшего цикла или switch — break;
114   Ветка EWindowType::Blackman
115     Вызывает GenerateBlackmanWindow(InOutWindowBuffer, InNumFrames, InNumChannels, bIsPeriodic)
116     Выходит из ближайшего цикла или switch — break;
118   Ветка default
120     Вызывает checkNoEntry()
121     Вызывает GenerateRectangularWindow(InOutWindowBuffer, InNumFrames, InNumChannels)
```

<a id="sym-1550549"></a>

## Audio::GetCOLAHopSizeForWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 126 · function

```
uint32 Audio::GetCOLAHopSizeForWindow(EWindowType InType,uint32 WindowLength)
```

AST · строки 126–141

```
128 Выбор ветви — switch (InType)
130   Ветка EWindowType::Hann
131   Ветка EWindowType::Hamming
132     Возвращает FMath::FloorToInt((0.5f) * WindowLength)
133   Ветка EWindowType::Blackman
136     Возвращает FMath::FloorToInt((0.339f) * WindowLength)
137   Ветка EWindowType::None
138   Ветка default
139     Возвращает WindowLength
```

<a id="sym-1550550"></a>

## Audio::FWindow::FWindow

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 143 · function

```
Audio::FWindow::FWindow(EWindowType InType,int32 InNumFrames,int32 InNumChannels,bool bIsPeriodic)
```

AST · строки 143–149

```
144 Инициализирует — : WindowType(InType) , NumSamples(InNumFrames * InNumChannels)
147 Вызывает checkf(NumSamples % 4 == 0, TEXT("For performance reasons, this window's length should be a multiple of 4."))
148 Вызывает Generate(InNumFrames, InNumChannels, bIsPeriodic)
```

<a id="sym-1550551"></a>

## Audio::FWindow::ApplyToBuffer

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 153 · function

```
void Audio::FWindow::ApplyToBuffer(float * InBuffer)
```

AST · строки 153–163

```
155 Если (WindowType == EWindowType::None)
157   Завершает вызов без значения
160 Объявляет — TArrayView<const float> WindowBufferView(WindowBuffer.GetData(), NumSamples);
161 Объявляет — TArrayView<float> InBufferView(InBuffer, NumSamples);
162 Вызывает ArrayMultiplyInPlace(WindowBufferView, InBufferView)
```

<a id="sym-1550552"></a>

## Audio::FWindow::GetWindowType

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 165 · function

```
EWindowType Audio::FWindow::GetWindowType() const
```

AST · строки 165–168

```
167 Возвращает WindowType
```

<a id="sym-1550553"></a>

## Audio::FWindow::Generate

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 172 · function

```
void Audio::FWindow::Generate(int32 NumFrames,int32 NumChannels,bool bIsPeriodic)
```

AST · строки 172–205

```
174 Если (WindowType == EWindowType::None)
176   Завершает вызов без значения
179 Вызывает WindowBuffer.Reset()
180 Вызывает WindowBuffer.AddZeroed(NumSamples)
182 Выбор ветви — switch (WindowType)
184   Ветка EWindowType::Hann
186     Вызывает GenerateHannWindow(WindowBuffer.GetData(), NumFrames, NumChannels, bIsPeriodic)
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EWindowType::Hamming
191     Вызывает GenerateHammingWindow(WindowBuffer.GetData(), NumFrames, NumChannels, bIsPeriodic)
192     Выходит из ближайшего цикла или switch — break;
194   Ветка EWindowType::Blackman
196     Вызывает GenerateBlackmanWindow(WindowBuffer.GetData(), NumFrames, NumChannels, bIsPeriodic)
197     Выходит из ближайшего цикла или switch — break;
199   Ветка default
201     Вызывает checkf(false, TEXT("Unknown window type!"))
202     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550554"></a>

## Audio::FFTIntrinsics::GetScalingExponent

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 210 · function

```
float Audio::FFTIntrinsics::GetScalingExponent(EFFTScaling InScaling)
```

AST · строки 210–235

```
212 Выбор ветви — switch (InScaling)
214   Ветка EFFTScaling::None
215     Возвращает 0.f
217   Ветка EFFTScaling::MultipliedByFFTSize
218     Возвращает 1.f
220   Ветка EFFTScaling::MultipliedBySqrtFFTSize
221     Возвращает 0.5f
223   Ветка EFFTScaling::DividedByFFTSize
224     Возвращает -1.f
226   Ветка EFFTScaling::DividedBySqrtFFTSize
227     Возвращает -0.5f
229   Ветка default
231     Вызывает checkNoEntry()
232     Возвращает 0
```

<a id="sym-1550555"></a>

## Audio::CeilLog2

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 238 · function

```
int32 Audio::CeilLog2(int32 InNum)
```

AST · строки 238–253

```
240 Объявляет — static constexpr int32 MaxValue = 0x40000000;
241 Объявляет — static constexpr int32 One = 1;
243 Объявляет — int32 Result = 0;
244 Объявляет — int32 Value = 1;
246 Цикл с условием — while ((Value < InNum) && (Value < MaxValue))
248   Операция — Result++
249   Записывает в Value значение One << Result
252 Возвращает Result
```

<a id="sym-1550556"></a>

## Audio::GetPowerSpectrumScaling

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 256 · function

```
float Audio::GetPowerSpectrumScaling(int32 FFTSize,EFFTScaling InCurrentScaling,EFFTScaling InTargetScaling)
```

AST · строки 256–265

```
258 Если (!ensureMsgf(FFTSize > 0, TEXT("Invalid FFTSize %d"), FFTSize))
260   Возвращает 1.f
263 Объявляет — const float ScalingExponentDiff = FFTIntrinsics::GetScalingExponent(InTargetScaling) - FFTIntrinsics::GetScalingExponent(InCurrentScaling);
264 Возвращает FMath::Pow(static_cast<float>(FFTSize), ScalingExponentDiff * 2.f)
```

<a id="sym-1550557"></a>

## Audio::ScalePowerSpectrumInPlace

Source/Runtime/SignalProcessing/Private/AudioFFT.cpp, строка 267 · function

```
void Audio::ScalePowerSpectrumInPlace(int32 FFTSize,EFFTScaling InCurrentScaling,EFFTScaling InTargetScaling,TArrayView<float> InPowerSpectrum)
```

AST · строки 267–274

```
269 Если (InCurrentScaling != InTargetScaling)
271   Объявляет — const float Scaling = GetPowerSpectrumScaling(FFTSize, InCurrentScaling, InTargetScaling);
272   Вызывает ArrayMultiplyByConstantInPlace(InPowerSpectrum, Scaling)
```

<a id="sym-1550558"></a>

## Audio::FLinearCurve::FLinearCurve

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 8 · function

```
Audio::FLinearCurve::FLinearCurve(const TArray<FVector2D> & InPoints)
```

AST · строки 8–12

```
10 Записывает в Points значение InPoints
11 Вызывает Sort()
```

<a id="sym-1550559"></a>

## Audio::FLinearCurve::FLinearCurve

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 14 · function

```
Audio::FLinearCurve::FLinearCurve(TArray<FVector2D> && InPoints)
```

AST · строки 14–18

```
16 Записывает в Points значение MoveTemp(InPoints)
17 Вызывает Sort()
```

<a id="sym-1550560"></a>

## Audio::FLinearCurve::SetCurvePoints

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 20 · function

```
void Audio::FLinearCurve::SetCurvePoints(const TArray<FVector2D> & InPoints)
```

AST · строки 20–24

```
22 Записывает в Points значение InPoints
23 Вызывает Sort()
```

<a id="sym-1550561"></a>

## Audio::FLinearCurve::SetCurvePoints

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 26 · function

```
void Audio::FLinearCurve::SetCurvePoints(TArray<FVector2D> && InPoints)
```

AST · строки 26–30

```
28 Записывает в Points значение MoveTemp(InPoints)
29 Вызывает Sort()
```

<a id="sym-1550562"></a>

## Audio::FLinearCurve::ClearPoints

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 32 · function

```
void Audio::FLinearCurve::ClearPoints()
```

Передаёт управление Points.Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 32–35

```
34 Вызывает Points.Reset()
```

<a id="sym-1550563"></a>

## Audio::FLinearCurve::AddPoint

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 37 · function

```
void Audio::FLinearCurve::AddPoint(const FVector2D & InPoint)
```

AST · строки 37–41

```
39 Вызывает Points.Add(InPoint)
40 Вызывает Sort()
```

<a id="sym-1550564"></a>

## Audio::FLinearCurve::AddPoints

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 43 · function

```
void Audio::FLinearCurve::AddPoints(const TArray<FVector2D> & InPoints)
```

AST · строки 43–47

```
45 Вызывает Points.Append(InPoints)
46 Вызывает Sort()
```

<a id="sym-1550565"></a>

## Audio::FLinearCurve::GetCurvePoints

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 49 · function

```
const TArray<FVector2D> & Audio::FLinearCurve::GetCurvePoints() const
```

Границы Ctags · строки 49–52

```
51 Возвращает Points
```

<a id="sym-1550566"></a>

## Audio::FLinearCurve::Sort

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 54 · function

```
void Audio::FLinearCurve::Sort()
```

AST · строки 54–57

```
56 Вызывает Points.Sort([](const FVector2D& A, const FVector2D& B) { return A.X < B.X; })
```

<a id="sym-1550567"></a>

## Audio::FLinearCurve::Sort::__anon34e2a96f0102

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 56 · function

```
Audio::FLinearCurve::Sort::__anon34e2a96f0102(const FVector2D& A, const FVector2D& B)
```

Лямбда AST · строки 56–56

```
56 Захват лямбды — []
56 Возвращает A.X < B.X
```

<a id="sym-1550568"></a>

## Audio::FLinearCurve::Eval

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 59 · function

```
bool Audio::FLinearCurve::Eval(float InDomain,float & OutValue) const
```

AST · строки 59–104

```
62 Если (!Points.Num())
64   Возвращает false
70 Если (InDomain <= Points[0].X)
73   Записывает в OutValue значение Points[0].Y
74   Возвращает true
76 Иначе
76   Если (InDomain >= Points[Points.Num() - 1].X)
79     Записывает в OutValue значение Points[Points.Num() - 1].Y
80     Возвращает true
84 Объявляет — FVector2D PrevPoint;
85 Объявляет — FVector2D CurrPoint;
87 Записывает в PrevPoint.X значение InDomain
88 Объявляет — int32 Index = Algo::UpperBound(Points, PrevPoint, [](const FVector2D& A, const FVector2D& B) { return A.X < B.X; });
90 Если (Index <= Points.Num() && Index >= 1)
92   Записывает в PrevPoint значение Points[Index - 1]
93   Записывает в CurrPoint значение Points[Index]
96   Объявляет — float Alpha = (InDomain - PrevPoint.X) / FMath::Max(CurrPoint.X - PrevPoint.X, SMALL_NUMBER);
97   Вызывает check(Alpha >= 0.0f && Alpha <= 1.0f)
99   Записывает в OutValue значение FMath::Lerp(PrevPoint.Y, CurrPoint.Y, Alpha)
100   Возвращает true
102 Возвращает false
```

<a id="sym-1550569"></a>

## Audio::FLinearCurve::Eval::__anon34e2a96f0202

Source/Runtime/SignalProcessing/Private/AudioLinearCurve.cpp, строка 88 · function

```
Audio::FLinearCurve::Eval::__anon34e2a96f0202(const FVector2D& A, const FVector2D& B)
```

Лямбда AST · строки 88–88

```
88 Захват лямбды — []
88 Возвращает A.X < B.X
```

<a id="sym-1550570"></a>

## Audio::FBitCrusher::FBitCrusher

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 9 · function

```
Audio::FBitCrusher::FBitCrusher()
```

AST · строки 9–19

```
10 Инициализирует — : SampleRate(0) , BitDepth(16.0f) , BitDelta(0.0f) , Phase(1.0f) , PhaseDelta(1.0f)
16 Записывает в BitDelta значение 1.0f / FMath::Pow(2.0f, BitDepth)
17 Записывает в LastOutput[0] значение 0.0f
18 Записывает в LastOutput[1] значение 0.0f
```

<a id="sym-1550571"></a>

## Audio::FBitCrusher::~FBitCrusher

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 21 · function

```
Audio::FBitCrusher::~FBitCrusher()
```

AST · строки 21–23

```
22 Пустое тело функции.
```

<a id="sym-1550572"></a>

## Audio::FBitCrusher::Init

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 25 · function

```
void Audio::FBitCrusher::Init(const float InSampleRate,const int32 InNumChannels)
```

AST · строки 25–30

```
27 Записывает в SampleRate значение InSampleRate
28 Записывает в Phase значение 1.0f
29 Записывает в NumChannels значение InNumChannels
```

<a id="sym-1550573"></a>

## Audio::FBitCrusher::SetSampleRateCrush

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 32 · function

```
void Audio::FBitCrusher::SetSampleRateCrush(const float InFrequency)
```

AST · строки 32–35

```
34 Записывает в PhaseDelta значение FMath::Clamp(InFrequency, 1.0f, SampleRate) / SampleRate
```

<a id="sym-1550574"></a>

## Audio::FBitCrusher::SetBitDepthCrush

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 37 · function

```
void Audio::FBitCrusher::SetBitDepthCrush(const float InBitDepth)
```

AST · строки 37–42

```
39 Записывает в BitDepth значение FMath::Clamp(InBitDepth, 1.0f, MaxBitDepth)
40 Записывает в BitDelta значение 1.0f / FMath::Pow(2.0f, BitDepth)
41 Записывает в ReciprocalBitDelta значение 1.0f / BitDelta
```

<a id="sym-1550575"></a>

## Audio::FBitCrusher::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 44 · function

```
void Audio::FBitCrusher::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 44–61

```
46 Обновляет Phase операцией += с PhaseDelta
47 Если (Phase >= 1.0f)
49   Обновляет Phase операцией -= с 1.0f
51   Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
53     Записывает в LastOutput[ChannelIndex] значение BitDelta * FMath::FloorToFloat(InFrame[ChannelIndex] * ReciprocalBitDelta + 0.5f)
57 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ++ChannelIndex)
59   Записывает в OutFrame[ChannelIndex] значение LastOutput[ChannelIndex]
```

<a id="sym-1550576"></a>

## Audio::FBitCrusher::ProcessAudio

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 63 · function

```
void Audio::FBitCrusher::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 63–69

```
65 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
67   Вызывает ProcessAudioFrame(&InBuffer[SampleIndex], &OutBuffer[SampleIndex])
```

<a id="sym-1550577"></a>

## Audio::FBitCrusher::GetMaxBitDepth

Source/Runtime/SignalProcessing/Private/BitCrusher.cpp, строка 71 · function

```
float Audio::FBitCrusher::GetMaxBitDepth()
```

AST · строки 71–74

```
73 Возвращает MaxBitDepth
```

<a id="sym-1550578"></a>

## Audio::FBlockCorrelator::FBlockCorrelator

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 11 · function

```
Audio::FBlockCorrelator::FBlockCorrelator(const FBlockCorrelatorSettings & InSettings)
```

AST · строки 11–60

```
12 Инициализирует — : Settings(InSettings) , NumValuesInBlock(1 << Settings.Log2NumValuesInBlock) , NumValuesInFFTRealBuffer(0) , NumValuesInFFTComplexBuffer(0) , Window(InSettings.WindowType, 1 << Settings.Log2NumValuesInBlock, 1, false)
19 Объявляет — FFFTSettings FFTSettings;
22 Записывает в FFTSettings.Log2Size значение Settings.Log2NumValuesInBlock + 1
23 Записывает в FFTSettings.bArrays128BitAligned значение true
24 Записывает в FFTSettings.bEnableHardwareAcceleration значение true
27 Записывает в FFTAlgorithm значение FFFTFactory::NewFFTAlgorithm(FFTSettings)
29 Если (!FFTAlgorithm.IsValid())
31   Вызывает UE_LOGF(LogSignalProcessing, Warning, "Failed to create FFT algorithm for FBlockCorrelator")
34   Записывает в NumValuesInFFTRealBuffer значение NumValuesInBlock * 2
35   Записывает в NumValuesInFFTComplexBuffer значение NumValuesInBlock + 2
37 Иначе
39   Записывает в NumValuesInFFTRealBuffer значение FFTAlgorithm->NumInputFloats()
40   Записывает в NumValuesInFFTComplexBuffer значение FFTAlgorithm->NumOutputFloats()
44 Если (NumValuesInFFTRealBuffer > 0)
46   Вызывает WindowedBufferA.AddZeroed(NumValuesInFFTRealBuffer)
47   Вызывает WindowedBufferB.AddZeroed(NumValuesInFFTRealBuffer)
48   Вызывает FullOutputBuffer.AddZeroed(NumValuesInFFTRealBuffer)
51 Если (NumValuesInFFTComplexBuffer > 0)
53   Вызывает ComplexBufferA.AddZeroed(NumValuesInFFTComplexBuffer)
54   Вызывает ComplexBufferB.AddZeroed(NumValuesInFFTComplexBuffer)
55   Вызывает ComplexCorrelationBuffer.AddZeroed(NumValuesInFFTComplexBuffer)
59 Вызывает InitializeNormalizationBuffer()
```

<a id="sym-1550579"></a>

## Audio::FBlockCorrelator::GetSettings

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 63 · function

```
const FBlockCorrelatorSettings & Audio::FBlockCorrelator::GetSettings() const
```

Границы Ctags · строки 63–66

```
65 Возвращает Settings
```

<a id="sym-1550580"></a>

## Audio::FBlockCorrelator::GetNumInputValues

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 68 · function

```
int32 Audio::FBlockCorrelator::GetNumInputValues() const
```

AST · строки 68–71

```
70 Возвращает NumValuesInBlock
```

<a id="sym-1550581"></a>

## Audio::FBlockCorrelator::GetNumOutputValues

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 73 · function

```
int32 Audio::FBlockCorrelator::GetNumOutputValues() const
```

AST · строки 73–76

```
75 Возвращает NumValuesInFFTRealBuffer
```

<a id="sym-1550582"></a>

## Audio::FBlockCorrelator::CrossCorrelate

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 78 · function

```
void Audio::FBlockCorrelator::CrossCorrelate(const FAlignedFloatBuffer & InputA,const FAlignedFloatBuffer & InputB,FAlignedFloatBuffer & Output)
```

AST · строки 78–105

```
80 Вызывает check(InputA.Num() == NumValuesInBlock)
81 Вызывает check(InputB.Num() == NumValuesInBlock)
82 Вызывает check(Output.Num() == NumValuesInFFTRealBuffer)
85 Объявляет — int32 NumA = FMath::Min(NumValuesInBlock, InputA.Num());
86 Объявляет — int32 NumB = FMath::Min(NumValuesInBlock, InputB.Num());
88 Если ((NumA > 0) && (NumB > 0))
92   Вызывает FMemory::Memcpy(WindowedBufferA.GetData(), InputA.GetData(), NumA * sizeof(float))
93   Вызывает FMemory::Memcpy(WindowedBufferB.GetData(), InputB.GetData(), NumB * sizeof(float))
95   Вызывает Window.ApplyToBuffer(WindowedBufferA.GetData())
96   Вызывает Window.ApplyToBuffer(WindowedBufferB.GetData())
98   Вызывает CyclicCrossCorrelate(WindowedBufferA, WindowedBufferB, Output)
100   Если (Settings.bDoNormalize)
102     Вызывает ArrayMultiplyInPlace(NormalizationBuffer, Output)
```

<a id="sym-1550583"></a>

## Audio::FBlockCorrelator::AutoCorrelate

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 107 · function

```
void Audio::FBlockCorrelator::AutoCorrelate(const FAlignedFloatBuffer & Input,FAlignedFloatBuffer & Output)
```

AST · строки 107–130

```
109 Вызывает check(Input.Num() == NumValuesInBlock)
110 Вызывает check(Output.Num() == NumValuesInFFTRealBuffer)
113 Объявляет — int32 Num = FMath::Min(NumValuesInBlock, Input.Num());
115 Если (Num > 0)
119   Вызывает FMemory::Memcpy(WindowedBufferA.GetData(), Input.GetData(), Num * sizeof(float))
121   Вызывает Window.ApplyToBuffer(WindowedBufferA.GetData())
123   Вызывает CyclicAutoCorrelate(WindowedBufferA, Output)
125   Если (Settings.bDoNormalize)
127     Вызывает ArrayMultiplyInPlace(NormalizationBuffer, Output)
```

<a id="sym-1550584"></a>

## Audio::FBlockCorrelator::CyclicCrossCorrelate

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 132 · function

```
void Audio::FBlockCorrelator::CyclicCrossCorrelate(const FAlignedFloatBuffer & InputA,const FAlignedFloatBuffer & InputB,FAlignedFloatBuffer & Output)
```

AST · строки 132–152

```
134 Вызывает check(InputA.Num() == NumValuesInFFTRealBuffer)
135 Вызывает check(InputB.Num() == NumValuesInFFTRealBuffer)
136 Вызывает check(Output.Num() == NumValuesInFFTRealBuffer)
139 Если (FFTAlgorithm.IsValid())
142   Вызывает FFTAlgorithm->ForwardRealToComplex(InputA.GetData(), ComplexBufferA.GetData())
143   Вызывает FFTAlgorithm->ForwardRealToComplex(InputB.GetData(), ComplexBufferB.GetData())
146   Вызывает ArrayComplexConjugateInPlace(ComplexBufferB)
147   Вызывает ArrayComplexMultiplyInPlace(ComplexBufferB, ComplexBufferA)
150   Вызывает FFTAlgorithm->InverseComplexToReal(ComplexBufferA.GetData(), Output.GetData())
```

<a id="sym-1550585"></a>

## Audio::FBlockCorrelator::CyclicAutoCorrelate

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 154 · function

```
void Audio::FBlockCorrelator::CyclicAutoCorrelate(const FAlignedFloatBuffer & Input,FAlignedFloatBuffer & Output)
```

AST · строки 154–172

```
156 Вызывает check(Input.Num() == NumValuesInFFTRealBuffer)
157 Вызывает check(Output.Num() == NumValuesInFFTRealBuffer)
160 Если (FFTAlgorithm.IsValid())
163   Вызывает FFTAlgorithm->ForwardRealToComplex(Input.GetData(), ComplexBufferA.GetData())
166   Вызывает ArrayComplexConjugate(ComplexBufferA, ComplexBufferB)
167   Вызывает ArrayComplexMultiplyInPlace(ComplexBufferB, ComplexBufferA)
170   Вызывает FFTAlgorithm->InverseComplexToReal(ComplexBufferA.GetData(), Output.GetData())
```

<a id="sym-1550586"></a>

## Audio::FBlockCorrelator::InitializeNormalizationBuffer

Source/Runtime/SignalProcessing/Private/BlockCorrelator.cpp, строка 174 · function

```
void Audio::FBlockCorrelator::InitializeNormalizationBuffer()
```

AST · строки 174–220

```
179 Если (!FFTAlgorithm.IsValid() || (NumValuesInBlock < 1))
181   Завершает вызов без значения
187 Вызывает NormalizationBuffer.Reset()
189 Если ((NumValuesInFFTRealBuffer > 0) && (NumValuesInFFTRealBuffer > NumValuesInBlock))
192   Вызывает NormalizationBuffer.Init(1.f, NumValuesInBlock)
193   Вызывает NormalizationBuffer.AddZeroed(NumValuesInFFTRealBuffer - NumValuesInBlock)
195   Вызывает Window.ApplyToBuffer(NormalizationBuffer.GetData())
198 Объявляет — FAlignedFloatBuffer CorrelationBuffer;
199 Вызывает CorrelationBuffer.AddUninitialized(NumValuesInFFTRealBuffer)
202 Вызывает CyclicAutoCorrelate(NormalizationBuffer, CorrelationBuffer)
204 Объявляет — float* NormData = NormalizationBuffer.GetData();
205 Объявляет — const float* CorrData = CorrelationBuffer.GetData();
207 Цикл — for (int32 i = 0; i < NumValuesInFFTRealBuffer; i++)
209   Если (CorrData[i] > SMALL_NUMBER)
212     Записывает в NormData[i] значение 1.f / CorrData[i]
214   Иначе
217     Записывает в NormData[i] значение 0.f
```

<a id="sym-1550587"></a>

## Audio::FindDenormalized

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 14 · function

```
int32 Audio::FindDenormalized(TArrayView<const float> InBuffer)
```

AST · строки 14–17

```
16 Возвращает Algo::IndexOfByPredicate(InBuffer, [](const float InSample) { return IsDenormalized(InSample); })
```

<a id="sym-1550588"></a>

## Audio::FindDenormalized::__anon9708e1af0102

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 16 · function

```
Audio::FindDenormalized::__anon9708e1af0102(const float InSample)
```

Лямбда AST · строки 16–16

```
16 Захват лямбды — []
16 Возвращает IsDenormalized(InSample)
```

<a id="sym-1550589"></a>

## Audio::ContainsDenormalized

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 19 · function

```
bool Audio::ContainsDenormalized(TArrayView<const float> InBuffer)
```

AST · строки 19–22

```
21 Возвращает FindDenormalized(InBuffer) != INDEX_NONE
```

<a id="sym-1550590"></a>

## Audio::FindInfinity

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 25 · function

```
int32 Audio::FindInfinity(TArrayView<const float> InBuffer)
```

AST · строки 25–28

```
27 Возвращает Algo::IndexOfByPredicate(InBuffer, [](const float InSample) { return IsInfinity(InSample); })
```

<a id="sym-1550591"></a>

## Audio::FindInfinity::__anon9708e1af0202

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 27 · function

```
Audio::FindInfinity::__anon9708e1af0202(const float InSample)
```

Лямбда AST · строки 27–27

```
27 Захват лямбды — []
27 Возвращает IsInfinity(InSample)
```

<a id="sym-1550592"></a>

## Audio::ContainsInfinity

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 30 · function

```
bool Audio::ContainsInfinity(TArrayView<const float> InBuffer)
```

AST · строки 30–33

```
32 Возвращает FindInfinity(InBuffer) != INDEX_NONE
```

<a id="sym-1550593"></a>

## Audio::FindNan

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 36 · function

```
int32 Audio::FindNan(TArrayView<const float> InBuffer)
```

AST · строки 36–39

```
38 Возвращает Algo::IndexOfByPredicate(InBuffer, [](const float InSample) { return FMath::IsNaN(InSample); })
```

<a id="sym-1550594"></a>

## Audio::FindNan::__anon9708e1af0302

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 38 · function

```
Audio::FindNan::__anon9708e1af0302(const float InSample)
```

Лямбда AST · строки 38–38

```
38 Захват лямбды — []
38 Возвращает FMath::IsNaN(InSample)
```

<a id="sym-1550595"></a>

## Audio::ContainsNan

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 41 · function

```
bool Audio::ContainsNan(TArrayView<const float> InBuffer)
```

AST · строки 41–44

```
43 Возвращает FindNan(InBuffer) != INDEX_NONE
```

<a id="sym-1550596"></a>

## Audio::ClassifyFailure

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 47 · function

```
ECheckBufferFlags Audio::ClassifyFailure(TArrayView<const float> InBuffer,const int32 InIndexOfFailure)
```

AST · строки 47–69

```
49 Если (InIndexOfFailure == INDEX_NONE || InBuffer.Num() == 0)
51   Возвращает ECheckBufferFlags::None
54 Объявляет — ECheckBufferFlags FailFlags = ECheckBufferFlags::None;
55 Объявляет — const float BadValue = InBuffer[InIndexOfFailure];
56 Если (IsDenormalized(BadValue))
58   Обновляет FailFlags операцией |= с ECheckBufferFlags::Denormalized
60 Если (FMath::IsNaN(BadValue))
62   Обновляет FailFlags операцией |= с ECheckBufferFlags::Nan
64 Если (IsInfinity(BadValue))
66   Обновляет FailFlags операцией |= с ECheckBufferFlags::Infinity
68 Возвращает FailFlags
```

<a id="sym-1550597"></a>

## Audio::CheckBuffer

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 71 · function

```
bool Audio::CheckBuffer(TArrayView<const float> InBuffer,const ECheckBufferFlags InFlags,ECheckBufferFlags & OutFailedFlags)
```

AST · строки 71–126

```
74 Записывает в OutFailedFlags значение ECheckBufferFlags::None
77 Если (InFlags == ECheckBufferFlags::All)
79   Объявляет — const int32 IndexOf = Algo::IndexOfByPredicate(InBuffer, [](const float InSample) -> bool { return IsDenormalized(InSample) || !FMath::IsFinite(InSample); });
83   Записывает в OutFailedFlags значение ClassifyFailure(InBuffer, IndexOf)
84   Возвращает IndexOf == INDEX_NONE
88 Если (InFlags == (ECheckBufferFlags::Infinity | ECheckBufferFlags::Nan))
90   Объявляет — const int32 IndexOf = Algo::IndexOfByPredicate(InBuffer, [](const float InSample) -> bool { return !FMath::IsFinite(InSample); });
94   Записывает в OutFailedFlags значение ClassifyFailure(InBuffer, IndexOf)
95   Возвращает IndexOf == INDEX_NONE
99 Если ((InFlags & ECheckBufferFlags::Nan) != ECheckBufferFlags::None)
101   Если (ContainsNan(InBuffer))
103     Обновляет OutFailedFlags операцией |= с ECheckBufferFlags::Nan
104     Возвращает false
107 Если ((InFlags & ECheckBufferFlags::Denormalized) != ECheckBufferFlags::None)
109   Если (ContainsDenormalized(InBuffer))
111     Обновляет OutFailedFlags операцией |= с ECheckBufferFlags::Denormalized
112     Возвращает false
115 Если ((InFlags & ECheckBufferFlags::Infinity) != ECheckBufferFlags::None)
117   Если (ContainsInfinity(InBuffer))
119     Обновляет OutFailedFlags операцией |= с ECheckBufferFlags::Infinity
120     Возвращает false
125 Возвращает true
```

<a id="sym-1550598"></a>

## Audio::CheckBuffer::__anon9708e1af0402

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 80 · function

```
bool Audio::CheckBuffer::__anon9708e1af0402(const float InSample)
```

Лямбда AST · строки 80–82

```
79 Захват лямбды — []
81 Возвращает IsDenormalized(InSample) || !FMath::IsFinite(InSample)
```

<a id="sym-1550599"></a>

## Audio::CheckBuffer::__anon9708e1af0502

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 91 · function

```
bool Audio::CheckBuffer::__anon9708e1af0502(const float InSample)
```

Лямбда AST · строки 91–93

```
90 Захват лямбды — []
92 Возвращает !FMath::IsFinite(InSample)
```

<a id="sym-1550600"></a>

## Audio::FCheckedBufferState::FCheckedBufferState

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 132 · function

```
Audio::FCheckedBufferState::FCheckedBufferState(const int32 InLine,const TCHAR * InFile,const TCHAR * InName,const ECheckBufferFlags InCheckFlags,const EBufferCheckBehavior InCheckBehavior)
```

AST · строки 132–142

```
133 Инициализирует — : Name(InName) , Line(InLine) , File(InFile) , CheckFlags(InCheckFlags) , Behavior(InCheckBehavior)
139 Объявляет — FScopeLock Lock(&ListCs);
140 Записывает в Next значение Head
141 Записывает в Head значение this
```

<a id="sym-1550601"></a>

## Audio::FCheckedBufferState::ForEach

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 144 · function

```
void Audio::FCheckedBufferState::ForEach(TFunctionRef<void (FCheckedBufferState &)> InCmd)
```

AST · строки 144–151

```
146 Объявляет — FScopeLock Lock(&ListCs);
147 Цикл — for (FCheckedBufferState* i=Head; i; i=i->Next)
149   Вызывает InCmd(*i)
```

<a id="sym-1550602"></a>

## Audio::FCheckedBufferState::DoCheck

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 154 · function

```
bool Audio::FCheckedBufferState::DoCheck(TArrayView<const float> InBuffer)
```

AST · строки 154–168

```
158 Если (CheckFlags != ECheckBufferFlags::None && FailFlags == ECheckBufferFlags::None)
160   Если (!CheckBuffer(InBuffer, CheckFlags, FailFlags))
162     Возвращает false
167 Возвращает true
```

<a id="sym-1550603"></a>

## Audio::FCheckedBufferState::FailedBufferCheckImpl

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 170 · function

```
void Audio::FCheckedBufferState::FailedBufferCheckImpl(const TCHAR * InFormat,...) const
```

AST · строки 170–202

```
172 Объявляет — TCHAR Msg[512];
173 Вызывает GET_TYPED_VARARGS(TCHAR, Msg, UE_ARRAY_COUNT(Msg), UE_ARRAY_COUNT(Msg)-1, InFormat, InFormat)
175 Выбор ветви — switch (Behavior)
177   Ветка EBufferCheckBehavior::Ensure
179     Вызывает ensureMsgf(false, TEXT("Failed Buffer Check: '%s', Failure='%s', %s:%d, CheckFlags='%s', %s"),Name, *ToDelimitedString(FailFlags), File, Line, *ToDelimitedString(CheckFlags), Msg)
181     Выходит из ближайшего цикла или switch — break;
183   Ветка EBufferCheckBehavior::Log
185     Вызывает UE_LOGF(LogTemp, Warning, "Failed Buffer Check: '%ls', Failure='%ls', %ls:%d, CheckFlags='%ls', %ls", Name, *ToDelimitedString(FailFlags), File, Line, *ToDelimitedString(CheckFlags), Msg)
187     Выходит из ближайшего цикла или switch — break;
189   Ветка EBufferCheckBehavior::Break
191     Вызывает UE_LOGF(LogTemp, Warning, "Failed Buffer Check: '%ls', Failure='%ls', %ls:%d, CheckFlags='%ls', %ls", Name, *ToDelimitedString(FailFlags), File, Line, *ToDelimitedString(CheckFlags), Msg)
193     Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
194     Выходит из ближайшего цикла или switch — break;
196   Ветка EBufferCheckBehavior::Nothing
197   Ветка default
199     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550604"></a>

## BufferDiagnosticsPrivate::HandleDiagnosticsCmd

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 207 · prototype

```
void BufferDiagnosticsPrivate::HandleDiagnosticsCmd(const TArray<FString> & InArgs,FOutputDevice & InDevice)
```

[Разбор связанной реализации](symbols-1551.md#sym-1550618)

<a id="sym-1550605"></a>

## BufferDiagnosticsPrivate::ToShortEnumName

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 219 · function

```
const TCHAR * BufferDiagnosticsPrivate::ToShortEnumName(const TCHAR * InFullyQualifiedName)
```

AST · строки 219–230

```
221 Объявляет — const TCHAR* Iter = InFullyQualifiedName;
222 Цикл — for(; *Iter; ++Iter)
224   Если (*Iter == L':')
226     Возвращает Iter + 2
229 Возвращает InFullyQualifiedName
```

<a id="sym-1550606"></a>

## BufferDiagnosticsPrivate::LexToString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 249 · function

```
const TCHAR * BufferDiagnosticsPrivate::LexToString(const ECheckBufferFlags InEnum)
```

AST с фрагментами · строки 249–257

```
251 Выбор ветви — switch (InEnum)
253   Вызывает FOREACH_ECHECKBUFFERFLAGS(TEST_CASE_ENUM_RETURN_SHORTNAME)
254   Ветка default
254     Выходит из ближайшего цикла или switch — break;
256 Возвращает TEXT("Unknown ECheckBufferFlags")
```

<a id="sym-1550607"></a>

## BufferDiagnosticsPrivate::LexToString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 258 · function

```
const TCHAR * BufferDiagnosticsPrivate::LexToString(const EBufferCheckBehavior InEnum)
```

AST с фрагментами · строки 258–266

```
260 Выбор ветви — switch (InEnum)
262   Вызывает FOREACH_ECHECKBUFFERBEHAVIOR(TEST_CASE_ENUM_RETURN_SHORTNAME)
263   Ветка default
263     Выходит из ближайшего цикла или switch — break;
265 Возвращает TEXT("Unknown EBufferCheckBehavior")
```

<a id="sym-1550608"></a>

## BufferDiagnosticsPrivate::IsEnumEntry

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 267 · function

```
bool BufferDiagnosticsPrivate::IsEnumEntry(const TCHAR * InString,const EnumType InEnum)
```

AST · строки 267–270

```
269 Возвращает FCString::Stricmp(InString, LexToString(InEnum)) == 0
```

<a id="sym-1550609"></a>

## BufferDiagnosticsPrivate::TryLexFromString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 277 · function

```
bool BufferDiagnosticsPrivate::TryLexFromString(const TCHAR * InStr,ECheckBufferFlags & OutEnum)
```

AST · строки 277–281

```
279 Вызывает FOREACH_ECHECKBUFFERFLAGS(TEST_STRING_AGAINST_ENUM_AND_RETURN)
280 Возвращает false
```

<a id="sym-1550610"></a>

## BufferDiagnosticsPrivate::TryLexFromString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 282 · function

```
bool BufferDiagnosticsPrivate::TryLexFromString(const TCHAR * InStr,EBufferCheckBehavior & OutEnum)
```

AST с фрагментами · строки 282–286

```
284 Вызывает FOREACH_ECHECKBUFFERBEHAVIOR(TEST_STRING_AGAINST_ENUM_AND_RETURN)
285 Возвращает false
```

<a id="sym-1550611"></a>

## BufferDiagnosticsPrivate::BuildBitfieldString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 287 · function

```
void BufferDiagnosticsPrivate::BuildBitfieldString(const ECheckBufferFlags InBitfield,const ECheckBufferFlags InFlag,FString & OutString)
```

AST · строки 287–294

```
289 Если ((InBitfield & InFlag) == InFlag && static_cast<uint32>(InFlag) != 0)
291   Обновляет OutString операцией += с LexToString(InFlag)
292   Обновляет OutString операцией += с TEXT("|")
```

<a id="sym-1550612"></a>

## BufferDiagnosticsPrivate::ToDelimString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 301 · function

```
FString BufferDiagnosticsPrivate::ToDelimString(const ECheckBufferFlags InEnum)
```

AST с фрагментами · строки 301–310

```
303 Если (const TCHAR* ExactMatch = LexToString(InEnum))
305   Возвращает ExactMatch
307 Объявляет — FString String;
308 Вызывает FOREACH_ECHECKBUFFERFLAGS(TEST_AND_BUILD_BITFIELD_STRING)
309 Возвращает String
```

<a id="sym-1550613"></a>

## BufferDiagnosticsPrivate::TryParseDelimitedBitfield

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 319 · function

```
bool BufferDiagnosticsPrivate::TryParseDelimitedBitfield(const FString & InBitfieldString,Audio::ECheckBufferFlags & OutEnum)
```

AST · строки 319–339

```
321 Объявляет — using namespace Audio;
322 Объявляет — TArray<FString> Fields;
323 Объявляет — static const TCHAR* Delims[] = { TEXT("|"),TEXT(","),TEXT(" ") };
324 Вызывает InBitfieldString.ParseIntoArray(Fields, Delims, UE_ARRAY_COUNT(Delims), true)
325 Записывает в OutEnum значение Algo::TransformAccumulate( Fields, [](const FString& i) -> ECheckBufferFlags { Audio::ECheckBufferFlags Flags = ECheckBufferFlags::None; TryLexFromString(*i, Flags); return Flags; }, ECheckBufferFlags::None, [](const ECheckBufferFlags& A, const ECheckBufferFlags& B) -> ECheckBufferFlags { return A | B; })
338 Возвращает true
```

<a id="sym-1550614"></a>

## BufferDiagnosticsPrivate::TryParseDelimitedBitfield::__anon9708e1af0602

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 328 · function

```
ECheckBufferFlags BufferDiagnosticsPrivate::TryParseDelimitedBitfield::__anon9708e1af0602(const FString& i)
```

Лямбда AST · строки 328–332

```
327 Захват лямбды — []
329 Объявляет — Audio::ECheckBufferFlags Flags = ECheckBufferFlags::None;
330 Вызывает TryLexFromString(*i, Flags)
331 Возвращает Flags
```

<a id="sym-1550615"></a>

## BufferDiagnosticsPrivate::TryParseDelimitedBitfield::__anon9708e1af0702

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 335 · function

```
ECheckBufferFlags BufferDiagnosticsPrivate::TryParseDelimitedBitfield::__anon9708e1af0702(const ECheckBufferFlags& A, const ECheckBufferFlags& B)
```

Лямбда AST · строки 335–337

```
334 Захват лямбды — []
336 Возвращает A | B
```

<a id="sym-1550616"></a>

## BufferDiagnosticsPrivate::FindArg

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 341 · function

```
TOptional<FString> BufferDiagnosticsPrivate::FindArg(const TCHAR * InName,const TArray<FString> & InArgs)
```

AST · строки 341–350

```
343 Если (const FString* Found = Algo::FindByPredicate(InArgs, [=](const FString& InStr){ return InStr.StartsWith(InName); }) )
345   Объявляет — FString Result;
346   Вызывает Found->Split(InName, nullptr, &Result)
347   Возвращает Result
349 Возвращает {}
```

<a id="sym-1550617"></a>

## BufferDiagnosticsPrivate::FindArg::__anon9708e1af0802

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 343 · function

```
BufferDiagnosticsPrivate::FindArg::__anon9708e1af0802(const FString& InStr)
```

Лямбда AST · строки 343–343

```
343 Захват лямбды — [=]
343 Возвращает InStr.StartsWith(InName)
```

<a id="sym-1550618"></a>

## BufferDiagnosticsPrivate::HandleDiagnosticsCmd

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 352 · function

```
void BufferDiagnosticsPrivate::HandleDiagnosticsCmd(const TArray<FString> & InArgs,FOutputDevice & InDevice)
```

AST · строки 352–415

```
354 Объявляет — using namespace Audio;
356 Если (FindArg(TEXT("-Help"), InArgs).IsSet())
358   Вызывает InDevice.Logf(TEXT("-Filter=<match> -Behavior=Break|Log|Ensure|Nothing -Check=Nan|Infinity|Denormalized|All -Reset -Verbose -Help"))
359   Завершает вызов без значения
362 Объявляет — FString Filter;
363 Если (TOptional<FString> Arg = FindArg(TEXT("-Filter="),InArgs); Arg.IsSet())
365   Записывает в Filter значение *Arg
367 Объявляет — EBufferCheckBehavior Behavior = EBufferCheckBehavior::Ensure;
368 Если (TOptional<FString> Arg = FindArg(TEXT("-Behavior="),InArgs); Arg.IsSet())
370   Вызывает TryLexFromString(**Arg, Behavior)
372 Объявляет — ECheckBufferFlags CheckFlags = ECheckBufferFlags::All;
373 Если (TOptional<FString> Arg = FindArg(TEXT("-Checks="),InArgs); Arg.IsSet())
375   Вызывает TryParseDelimitedBitfield(*Arg, CheckFlags)
377 Объявляет — bool bVerbose = false;
378 Если (FindArg(TEXT("-Verbose"),InArgs).IsSet())
380   Записывает в bVerbose значение true
382 Объявляет — bool bReset = false;
383 Если (FindArg(TEXT("-Reset"),InArgs).IsSet())
385   Записывает в bReset значение true
388 Вызывает InDevice.Logf(TEXT("Submix Buffer Diagnostics. UsingFlags='%s', Behavior='%s'"), ToCStr(ToDelimitedString(CheckFlags)), ToCStr(LexToString(Behavior)) )
391 Объявляет — int32 Total = 0;
392 Объявляет — int32 FilterCount = 0;
393 Вызывает FCheckedBufferState::ForEach([&](Audio::FCheckedBufferState& i) { Total++; if (FString(i.Name).Contains(Filter) || Filter.IsEmpty()) { i.Behavior = Behavior; i.CheckFlags = CheckFlags; if (bReset) { i.FailFlags = ECheckBufferFlags::None; } FilterCount++; if (bVerbose) { InDevice.Logf(TEXT("Check='%s', File='%s:%d', Flags='%s', Behavior='%s'"), i.Name,i.File,i.Line, *ToDelimitedString(i.CheckFlags), ToCStr(LexToString(Behavior)) ); } } })
414 Вызывает InDevice.Logf(TEXT("TotalChecks=%d, Filtered=%d"), Total, FilterCount)
```

<a id="sym-1550619"></a>

## BufferDiagnosticsPrivate::HandleDiagnosticsCmd::__anon9708e1af0902

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 394 · function

```
BufferDiagnosticsPrivate::HandleDiagnosticsCmd::__anon9708e1af0902(Audio::FCheckedBufferState& i)
```

Лямбда AST · строки 394–413

```
393 Захват лямбды — [&]
395 Операция — Total++
396 Если (FString(i.Name).Contains(Filter) || Filter.IsEmpty())
398   Записывает в i.Behavior значение Behavior
399   Записывает в i.CheckFlags значение CheckFlags
401   Если (bReset)
403     Записывает в i.FailFlags значение ECheckBufferFlags::None
406   Операция — FilterCount++
407   Если (bVerbose)
409     Вызывает InDevice.Logf(TEXT("Check='%s', File='%s:%d', Flags='%s', Behavior='%s'"), i.Name,i.File,i.Line, *ToDelimitedString(i.CheckFlags), ToCStr(LexToString(Behavior)) )
```

<a id="sym-1550620"></a>

## Audio::ToDelimitedString

Source/Runtime/SignalProcessing/Private/BufferDiagnostics.cpp, строка 420 · function

```
FString Audio::ToDelimitedString(const ECheckBufferFlags InEnum)
```

Возвращает результат BufferDiagnosticsPrivate::ToDelimString с аргументами InEnum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 420–423

```
422 Возвращает BufferDiagnosticsPrivate::ToDelimString(InEnum)
```

<a id="sym-1550621"></a>

## Audio::FBufferOnePoleLPF::FBufferOnePoleLPF

Source/Runtime/SignalProcessing/Private/BufferOnePoleLPF.cpp, строка 9 · function

```
Audio::FBufferOnePoleLPF::FBufferOnePoleLPF(float InG)
```

AST · строки 9–16

```
10 Инициализирует — : CutoffFrequency(0.0f) , B1(0.0f) , A0(1.0f) , Z1(0.0f)
15 Вызывает SetG(InG)
```

<a id="sym-1550622"></a>

## Audio::FBufferOnePoleLPF::SetG

Source/Runtime/SignalProcessing/Private/BufferOnePoleLPF.cpp, строка 19 · function

```
void Audio::FBufferOnePoleLPF::SetG(float InG)
```

AST · строки 19–23

```
21 Записывает в B1 значение InG
22 Записывает в A0 значение 1.0f - B1
```

<a id="sym-1550623"></a>

## Audio::FBufferOnePoleLPF::Reset

Source/Runtime/SignalProcessing/Private/BufferOnePoleLPF.cpp, строка 26 · function

```
void Audio::FBufferOnePoleLPF::Reset()
```

AST · строки 26–30

```
28 Вызывает SetG(0.0f)
29 Вызывает FlushAudio()
```

<a id="sym-1550624"></a>

## Audio::FBufferOnePoleLPF::FlushAudio

Source/Runtime/SignalProcessing/Private/BufferOnePoleLPF.cpp, строка 32 · function

```
void Audio::FBufferOnePoleLPF::FlushAudio()
```

Выполняет присваивание Z1 из 0.0f. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 32–35

```
34 Записывает в Z1 значение 0.0f
```

<a id="sym-1550625"></a>

## Audio::FBufferOnePoleLPF::SetFrequency

Source/Runtime/SignalProcessing/Private/BufferOnePoleLPF.cpp, строка 38 · function

```
void Audio::FBufferOnePoleLPF::SetFrequency(const float InFrequency)
```

AST · строки 38–45

```
40 Если (!FMath::IsNearlyEqual(InFrequency, CutoffFrequency))
42   Записывает в CutoffFrequency значение InFrequency
43   Вызывает SetG(FMath::Exp(-PI * CutoffFrequency))
```

<a id="sym-1550626"></a>

## Audio::FBufferOnePoleLPF::ProcessAudio

Source/Runtime/SignalProcessing/Private/BufferOnePoleLPF.cpp, строка 47 · function

```
void Audio::FBufferOnePoleLPF::ProcessAudio(const Audio::FAlignedFloatBuffer & InSamples,Audio::FAlignedFloatBuffer & OutSamples)
```

AST · строки 47–68

```
49 Объявляет — int32 Index;
50 Объявляет — const int32 InNum = InSamples.Num();
51 Объявляет — const float* InSampleData = InSamples.GetData();
54 Вызывает OutSamples.Reset(InNum)
55 Вызывает OutSamples.AddUninitialized(InNum)
56 Объявляет — float* OutSampleData = OutSamples.GetData();
59 Объявляет — int32 DelayIndex;
60 Записывает в OutSampleData[0] значение InSampleData[0] * A0 + B1 * Z1
61 Цикл — for(Index = 1, DelayIndex = 0; Index < InNum; Index++, DelayIndex++)
63   Записывает в OutSampleData[Index] значение InSampleData[Index] * A0 + B1 * OutSampleData[DelayIndex]
67 Записывает в Z1 значение OutSampleData[InNum - 1]
```

<a id="sym-1550627"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 67 · function

```
void Audio::Apply2ChannelGain(FAlignedFloatBuffer & StereoBuffer,const float * RESTRICT Gains)
```

AST · строки 67–70

```
69 Вызывает Apply2ChannelGain(StereoBuffer.GetData(), StereoBuffer.Num(), Gains)
```

<a id="sym-1550628"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 72 · function

```
void Audio::Apply2ChannelGain(float * RESTRICT StereoBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

AST · строки 72–82

```
74 Объявляет — const VectorRegister4Float GainVector = VectorLoadFloat2(Gains);
76 Цикл — for (int32 i = 0; i < NumSamples; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
78   Объявляет — VectorRegister4Float Result = VectorLoad(&StereoBuffer[i]);
79   Записывает в Result значение VectorMultiply(Result, GainVector)
80   Вызывает VectorStore(Result, &StereoBuffer[i])
```

<a id="sym-1550629"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 84 · function

```
void Audio::Apply2ChannelGain(FAlignedFloatBuffer & StereoBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 84–87

```
86 Вызывает Apply2ChannelGain(StereoBuffer.GetData(), StereoBuffer.Num(), StartGains, EndGains)
```

<a id="sym-1550630"></a>

## Audio::Apply2ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 89 · function

```
void Audio::Apply2ChannelGain(float * RESTRICT StereoBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 89–105

```
92 Объявляет — VectorRegister4Float GainVector = VectorLoadFloat2(StartGains);
93 Объявляет — const VectorRegister4Float DestinationVector = VectorLoadFloat2(EndGains);
94 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumSamples / 4.0f);
95 Объявляет — const VectorRegister4Float GainDeltasVector = VectorDivide(VectorSubtract(DestinationVector, GainVector), NumFramesVector);
97 Цикл — for (int32 i = 0; i < NumSamples; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
99   Объявляет — VectorRegister4Float Result = VectorLoad(&StereoBuffer[i]);
100   Записывает в Result значение VectorMultiply(Result, GainVector)
101   Вызывает VectorStore(Result, &StereoBuffer[i])
103   Записывает в GainVector значение VectorAdd(GainVector, GainDeltasVector)
```

<a id="sym-1550631"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 107 · function

```
void Audio::MixMonoTo2ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 107–110

```
109 Вызывает MixMonoTo2ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 2, Gains)
```

<a id="sym-1550632"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 125 · function

```
void Audio::MixMonoTo2ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 125–134

```
127 Объявляет — const VectorRegister4Float GainVector = VectorLoadFloat2(Gains);
128 Цикл — for (int32 i = 0; i < NumFrames; i += 2)
130   Объявляет — VectorRegister4Float Result = VectorSet(MonoBuffer[i], MonoBuffer[i], MonoBuffer[i + 1], MonoBuffer[i + 1]);
131   Записывает в Result значение VectorMultiply(Result, GainVector)
132   Вызывает VectorStore(Result, &DestinationBuffer[i*2])
```

<a id="sym-1550633"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 136 · function

```
void Audio::MixMonoTo2ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 136–139

```
138 Вызывает MixMonoTo2ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 2, StartGains, EndGains)
```

<a id="sym-1550634"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 154 · function

```
void Audio::MixMonoTo2ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 154–174

```
157 Объявляет — VectorRegister4Float GainVector = VectorLoadFloat2(StartGains);
158 Объявляет — const VectorRegister4Float DestinationVector = VectorLoadFloat2(EndGains);
159 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumFrames / 2.0f);
160 Объявляет — const VectorRegister4Float GainDeltasVector = VectorDivide(VectorSubtract(DestinationVector, GainVector), NumFramesVector);
163 Объявляет — const VectorRegister4Float VectorOfHalf = VectorSet(0.5f, 0.5f, 1.0f, 1.0f);
164 Записывает в GainVector значение VectorMultiplyAdd(GainDeltasVector, VectorOfHalf, GainVector)
166 Цикл — for (int32 i = 0; i < NumFrames; i += 2)
168   Объявляет — VectorRegister4Float Result = VectorSet(MonoBuffer[i], MonoBuffer[i], MonoBuffer[i + 1], MonoBuffer[i + 1]);
169   Записывает в Result значение VectorMultiply(Result, GainVector)
170   Вызывает VectorStore(Result, &DestinationBuffer[i*2])
172   Записывает в GainVector значение VectorAdd(GainVector, GainDeltasVector)
```

<a id="sym-1550635"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 176 · function

```
void Audio::MixMonoTo2ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer)
```

AST · строки 176–179

```
178 Вызывает MixMonoTo2ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), MonoBuffer.Num())
```

<a id="sym-1550636"></a>

## Audio::MixMonoTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 192 · function

```
void Audio::MixMonoTo2ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 InNumFrames)
```

AST · строки 192–208

```
194 Вызывает checkf(InNumFrames >= AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, TEXT("Buffer must have at least %i elements."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
195 Вызывает checkf(0 == (InNumFrames % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER), TEXT("Buffer length be a multiple of %i."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
197 Объявляет — int32 OutPos = 0;
198 Цикл — for (int32 i = 0; i < InNumFrames; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
200   Объявляет — VectorRegister4Float Input = VectorLoad(&MonoBuffer[i]);
201   Объявляет — VectorRegister4Float Output = VectorSwizzle(Input, 0, 0, 1, 1);
202   Вызывает VectorStore(Output, &DestinationBuffer[OutPos])
203   Обновляет OutPos операцией += с AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
204   Записывает в Output значение VectorSwizzle(Input, 2, 2, 3, 3)
205   Вызывает VectorStore(Output, &DestinationBuffer[OutPos])
206   Обновляет OutPos операцией += с AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
```

<a id="sym-1550637"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 210 · function

```
void Audio::Mix2ChannelsTo2ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 210–213

```
212 Вызывает Mix2ChannelsTo2ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 2, Gains)
```

<a id="sym-1550638"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 233 · function

```
void Audio::Mix2ChannelsTo2ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 233–248

```
235 Объявляет — const VectorRegister4Float GainVector1 = VectorLoadFloat2(Gains);
236 Объявляет — const VectorRegister4Float GainVector2 = VectorLoadFloat2(Gains + 2);
238 Цикл — for (int32 i = 0; i < NumFrames; i += 2)
240   Объявляет — const VectorRegister4Float Input1 = VectorSet(SourceBuffer[i * 2], SourceBuffer[i * 2], SourceBuffer[i * 2 + 2], SourceBuffer[i * 2 + 2]);
241   Объявляет — const VectorRegister4Float Input2 = VectorSet(SourceBuffer[i * 2 + 1], SourceBuffer[i * 2 + 1], SourceBuffer[i * 2 + 3], SourceBuffer[i * 2 + 3]);
243   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector1);
244   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector2, Result)
246   Вызывает VectorStore(Result, &DestinationBuffer[i * 2])
```

<a id="sym-1550639"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 250 · function

```
void Audio::Mix2ChannelsTo2ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 250–253

```
252 Вызывает Mix2ChannelsTo2ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 2, StartGains, EndGains)
```

<a id="sym-1550640"></a>

## Audio::Mix2ChannelsTo2ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 273 · function

```
void Audio::Mix2ChannelsTo2ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 273–305

```
275 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumFrames / 2.0f);
277 Объявляет — VectorRegister4Float GainVector1 = VectorLoadFloat2(StartGains);
278 Объявляет — const VectorRegister4Float DestinationVector1 = VectorLoadFloat2(EndGains);
279 Объявляет — const VectorRegister4Float GainDeltasVector1 = VectorDivide(VectorSubtract(DestinationVector1, GainVector1), NumFramesVector);
282 Объявляет — const VectorRegister4Float VectorOfHalf = VectorSet(0.5f, 0.5f, 1.0f, 1.0f);
284 Записывает в GainVector1 значение VectorMultiplyAdd(GainDeltasVector1, VectorOfHalf, GainVector1)
286 Объявляет — VectorRegister4Float GainVector2 = VectorLoadFloat2(StartGains + 2);
287 Объявляет — const VectorRegister4Float DestinationVector2 = VectorLoadFloat2(EndGains + 2);
288 Объявляет — const VectorRegister4Float GainDeltasVector2 = VectorDivide(VectorSubtract(DestinationVector2, GainVector2), NumFramesVector);
290 Записывает в GainVector2 значение VectorMultiplyAdd(GainDeltasVector2, VectorOfHalf, GainVector2)
292 Цикл — for (int32 i = 0; i < NumFrames; i += 2)
294   Объявляет — const VectorRegister4Float Input1 = VectorSet(SourceBuffer[i * 2], SourceBuffer[i * 2], SourceBuffer[i * 2 + 2], SourceBuffer[i * 2 + 2]);
295   Объявляет — const VectorRegister4Float Input2 = VectorSet(SourceBuffer[i * 2 + 1], SourceBuffer[i * 2 + 1], SourceBuffer[i * 2 + 3], SourceBuffer[i * 2 + 3]);
297   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector1);
298   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector2, Result)
300   Вызывает VectorStore(Result, &DestinationBuffer[i * 2])
302   Записывает в GainVector1 значение VectorAdd(GainVector1, GainDeltasVector1)
303   Записывает в GainVector2 значение VectorAdd(GainVector2, GainDeltasVector2)
```

<a id="sym-1550641"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 307 · function

```
void Audio::Apply4ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT Gains)
```

AST · строки 307–310

```
309 Вызывает Apply4ChannelGain(InterleavedBuffer.GetData(), InterleavedBuffer.Num(), Gains)
```

<a id="sym-1550642"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 312 · function

```
void Audio::Apply4ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

AST · строки 312–322

```
314 Объявляет — const VectorRegister4Float GainVector = VectorLoad(Gains);
316 Цикл — for (int32 i = 0; i < NumSamples; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
318   Объявляет — VectorRegister4Float Result = VectorLoad(&InterleavedBuffer[i]);
319   Записывает в Result значение VectorMultiply(Result, GainVector)
320   Вызывает VectorStore(Result, &InterleavedBuffer[i])
```

<a id="sym-1550643"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 324 · function

```
void Audio::Apply4ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 324–327

```
326 Вызывает Apply4ChannelGain(InterleavedBuffer.GetData(), InterleavedBuffer.Num(), StartGains, EndGains)
```

<a id="sym-1550644"></a>

## Audio::Apply4ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 329 · function

```
void Audio::Apply4ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 329–345

```
332 Объявляет — VectorRegister4Float GainVector = VectorLoad(StartGains);
333 Объявляет — const VectorRegister4Float DestinationVector = VectorLoad(EndGains);
334 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumSamples / (float)AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER);
335 Объявляет — const VectorRegister4Float GainDeltasVector = VectorDivide(VectorSubtract(DestinationVector, GainVector), NumFramesVector);
337 Цикл — for (int32 i = 0; i < NumSamples; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
339   Объявляет — VectorRegister4Float Result = VectorLoad(&InterleavedBuffer[i]);
340   Записывает в Result значение VectorMultiply(Result, GainVector)
341   Вызывает VectorStore(Result, &InterleavedBuffer[i])
343   Записывает в GainVector значение VectorAdd(GainVector, GainDeltasVector)
```

<a id="sym-1550645"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 347 · function

```
void Audio::MixMonoTo4ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 347–350

```
349 Вызывает MixMonoTo4ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, Gains)
```

<a id="sym-1550646"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 366 · function

```
void Audio::MixMonoTo4ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 366–376

```
368 Объявляет — const VectorRegister4Float GainVector = VectorLoad(Gains);
370 Цикл — for (int32 i = 0; i < NumFrames; i++)
372   Объявляет — VectorRegister4Float Result = VectorLoadFloat1(&MonoBuffer[i]);
373   Записывает в Result значение VectorMultiply(Result, GainVector)
374   Вызывает VectorStore(Result, &DestinationBuffer[i*4])
```

<a id="sym-1550647"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 378 · function

```
void Audio::MixMonoTo4ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 378–381

```
380 Вызывает MixMonoTo4ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, StartGains, EndGains)
```

<a id="sym-1550648"></a>

## Audio::MixMonoTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 397 · function

```
void Audio::MixMonoTo4ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 397–412

```
399 Объявляет — VectorRegister4Float GainVector = VectorLoad(StartGains);
400 Объявляет — const VectorRegister4Float DestinationVector = VectorLoad(EndGains);
401 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1((float) NumFrames);
402 Объявляет — const VectorRegister4Float GainDeltasVector = VectorDivide(VectorSubtract(DestinationVector, GainVector), NumFramesVector);
404 Цикл — for (int32 i = 0; i < NumFrames; i++)
406   Объявляет — VectorRegister4Float Result = VectorLoadFloat1(&MonoBuffer[i]);
407   Записывает в Result значение VectorMultiply(Result, GainVector)
408   Вызывает VectorStore(Result, &DestinationBuffer[i * 4])
410   Записывает в GainVector значение VectorAdd(GainVector, GainDeltasVector)
```

<a id="sym-1550649"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 414 · function

```
void Audio::Mix2ChannelsTo4ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 414–417

```
416 Вызывает Mix2ChannelsTo4ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, Gains)
```

<a id="sym-1550650"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 437 · function

```
void Audio::Mix2ChannelsTo4ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 437–451

```
439 Объявляет — const VectorRegister4Float GainVector1 = VectorLoad(Gains);
440 Объявляет — const VectorRegister4Float GainVector2 = VectorLoad(Gains + 4);
442 Цикл — for (int32 i = 0; i < NumFrames; i++)
444   Объявляет — const VectorRegister4Float Input1 = VectorLoadFloat1(&SourceBuffer[i * 2]);
445   Объявляет — const VectorRegister4Float Input2 = VectorLoadFloat1(&SourceBuffer[i * 2 + 1]);
447   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector1);
448   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector2, Result)
449   Вызывает VectorStore(Result, &DestinationBuffer[i * 4])
```

<a id="sym-1550651"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 453 · function

```
void Audio::Mix2ChannelsTo4ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 453–456

```
455 Вызывает Mix2ChannelsTo4ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, StartGains, EndGains)
```

<a id="sym-1550652"></a>

## Audio::Mix2ChannelsTo4ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 475 · function

```
void Audio::Mix2ChannelsTo4ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 475–499

```
477 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1((float) NumFrames);
479 Объявляет — VectorRegister4Float GainVector1 = VectorLoad(StartGains);
480 Объявляет — const VectorRegister4Float DestinationVector1 = VectorLoad(EndGains);
481 Объявляет — const VectorRegister4Float GainDeltasVector1 = VectorDivide(VectorSubtract(DestinationVector1, GainVector1), NumFramesVector);
483 Объявляет — VectorRegister4Float GainVector2 = VectorLoad(StartGains + 4);
484 Объявляет — const VectorRegister4Float DestinationVector2 = VectorLoad(EndGains + 4);
485 Объявляет — const VectorRegister4Float GainDeltasVector2 = VectorDivide(VectorSubtract(DestinationVector2, GainVector2), NumFramesVector);
487 Цикл — for (int32 i = 0; i < NumFrames; i++)
489   Объявляет — const VectorRegister4Float Input1 = VectorLoadFloat1(&SourceBuffer[i * 2]);
490   Объявляет — const VectorRegister4Float Input2 = VectorLoadFloat1(&SourceBuffer[i * 2 + 1]);
492   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector1);
493   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector2, Result)
494   Вызывает VectorStore(Result, &DestinationBuffer[i * 4])
496   Записывает в GainVector1 значение VectorAdd(GainVector1, GainDeltasVector1)
497   Записывает в GainVector2 значение VectorAdd(GainVector2, GainDeltasVector2)
```

<a id="sym-1550653"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 501 · function

```
void Audio::Apply6ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT Gains)
```

AST · строки 501–504

```
503 Вызывает Apply6ChannelGain(InterleavedBuffer.GetData(), InterleavedBuffer.Num(), Gains)
```

<a id="sym-1550654"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 506 · function

```
void Audio::Apply6ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

AST · строки 506–526

```
508 Объявляет — const VectorRegister4Float GainVector1 = VectorLoad(Gains);
509 Объявляет — const VectorRegister4Float GainVector2 = VectorSet(Gains[4], Gains[5], Gains[0], Gains[1]);
510 Объявляет — const VectorRegister4Float GainVector3 = VectorLoad(&Gains[2]);
512 Цикл — for (int32 i = 0; i < NumSamples; i += 12)
514   Объявляет — VectorRegister4Float Result = VectorLoad(&InterleavedBuffer[i]);
515   Записывает в Result значение VectorMultiply(Result, GainVector1)
516   Вызывает VectorStore(Result, &InterleavedBuffer[i])
518   Записывает в Result значение VectorLoad(&InterleavedBuffer[i + 4])
519   Записывает в Result значение VectorMultiply(Result, GainVector2)
520   Вызывает VectorStore(Result, &InterleavedBuffer[i + 4])
522   Записывает в Result значение VectorLoad(&InterleavedBuffer[i + 8])
523   Записывает в Result значение VectorMultiply(Result, GainVector3)
524   Вызывает VectorStore(Result, &InterleavedBuffer[i + 8])
```

<a id="sym-1550655"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 528 · function

```
void Audio::Apply6ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 528–531

```
530 Вызывает Apply6ChannelGain(InterleavedBuffer.GetData(), InterleavedBuffer.Num(), StartGains, EndGains)
```

<a id="sym-1550656"></a>

## Audio::Apply6ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 533 · function

```
void Audio::Apply6ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 533–569

```
535 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumSamples / 12.0f);
537 Объявляет — VectorRegister4Float GainVector1 = VectorLoad(StartGains);
538 Объявляет — const VectorRegister4Float DestinationVector1 = VectorLoad(EndGains);
539 Объявляет — const VectorRegister4Float GainDeltasVector1 = VectorDivide(VectorSubtract(DestinationVector1, GainVector1), NumFramesVector);
541 Объявляет — VectorRegister4Float GainVector2 = VectorSet(StartGains[4], StartGains[5], StartGains[0], StartGains[1]);
542 Объявляет — const VectorRegister4Float DestinationVector2 = VectorSet(EndGains[4], EndGains[5], EndGains[0], EndGains[1]);
543 Объявляет — const VectorRegister4Float GainDeltasVector2 = VectorDivide(VectorSubtract(DestinationVector2, GainVector2), NumFramesVector);
545 Объявляет — VectorRegister4Float GainVector3 = VectorLoad(&StartGains[2]);
546 Объявляет — const VectorRegister4Float DestinationVector3 = VectorLoad(&EndGains[2]);
547 Объявляет — const VectorRegister4Float GainDeltasVector3 = VectorDivide(VectorSubtract(DestinationVector3, GainVector3), NumFramesVector);
549 Цикл — for (int32 i = 0; i < NumSamples; i += 12)
551   Объявляет — VectorRegister4Float Result = VectorLoad(&InterleavedBuffer[i]);
552   Записывает в Result значение VectorMultiply(Result, GainVector1)
553   Вызывает VectorStore(Result, &InterleavedBuffer[i])
555   Записывает в GainVector1 значение VectorAdd(GainVector1, GainDeltasVector1)
557   Записывает в Result значение VectorLoad(&InterleavedBuffer[i + 4])
558   Записывает в Result значение VectorMultiply(Result, GainVector2)
559   Вызывает VectorStore(Result, &InterleavedBuffer[i + 4])
561   Записывает в GainVector2 значение VectorAdd(GainVector2, GainDeltasVector2)
563   Записывает в Result значение VectorLoad(&InterleavedBuffer[i + 8])
564   Записывает в Result значение VectorMultiply(Result, GainVector3)
565   Вызывает VectorStore(Result, &InterleavedBuffer[i + 8])
567   Записывает в GainVector3 значение VectorAdd(GainVector3, GainDeltasVector3)
```

<a id="sym-1550657"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 571 · function

```
void Audio::MixMonoTo6ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 571–574

```
573 Вызывает MixMonoTo6ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 6, Gains)
```

<a id="sym-1550658"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 591 · function

```
void Audio::MixMonoTo6ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 591–612

```
593 Объявляет — const VectorRegister4Float GainVector1 = VectorLoad(Gains);
594 Объявляет — const VectorRegister4Float GainVector2 = VectorSet(Gains[4], Gains[5], Gains[0], Gains[1]);
595 Объявляет — const VectorRegister4Float GainVector3 = VectorLoad(&Gains[2]);
597 Цикл — for (int32 i = 0; i < NumFrames; i += 2)
599   Объявляет — const VectorRegister4Float Input1 = VectorLoadFloat1(&MonoBuffer[i]);
600   Объявляет — const VectorRegister4Float Input2 = VectorSet(MonoBuffer[i], MonoBuffer[i], MonoBuffer[i + 1], MonoBuffer[i + 1]);
601   Объявляет — const VectorRegister4Float Input3 = VectorLoadFloat1(&MonoBuffer[i + 1]);
603   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector1);
604   Вызывает VectorStore(Result, &DestinationBuffer[i * 6])
606   Записывает в Result значение VectorMultiply(Input2, GainVector2)
607   Вызывает VectorStore(Result, &DestinationBuffer[i * 6 + 4])
609   Записывает в Result значение VectorMultiply(Input3, GainVector3)
610   Вызывает VectorStore(Result, &DestinationBuffer[i * 6 + 8])
```

<a id="sym-1550659"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 614 · function

```
void Audio::MixMonoTo6ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 614–617

```
616 Вызывает MixMonoTo6ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 6, StartGains, EndGains)
```

<a id="sym-1550660"></a>

## Audio::MixMonoTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 634 · function

```
void Audio::MixMonoTo6ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 634–671

```
636 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumFrames / 2.0f);
638 Объявляет — VectorRegister4Float GainVector1 = VectorLoad(StartGains);
639 Объявляет — const VectorRegister4Float DestinationVector1 = VectorLoad(EndGains);
640 Объявляет — const VectorRegister4Float GainDeltasVector1 = VectorDivide(VectorSubtract(DestinationVector1, GainVector1), NumFramesVector);
642 Объявляет — VectorRegister4Float GainVector2 = VectorSet(StartGains[4], StartGains[5], StartGains[0], StartGains[1]);
643 Объявляет — const VectorRegister4Float DestinationVector2 = VectorSet(EndGains[4], EndGains[5], EndGains[0], EndGains[1]);
644 Объявляет — const VectorRegister4Float GainDeltasVector2 = VectorDivide(VectorSubtract(DestinationVector2, GainVector2), NumFramesVector);
646 Объявляет — VectorRegister4Float GainVector3 = VectorLoad(&StartGains[2]);
647 Объявляет — const VectorRegister4Float DestinationVector3 = VectorLoad(&EndGains[2]);
648 Объявляет — const VectorRegister4Float GainDeltasVector3 = VectorDivide(VectorSubtract(DestinationVector3, GainVector3), NumFramesVector);
650 Цикл — for (int32 i = 0; i < NumFrames; i += 2)
652   Объявляет — const VectorRegister4Float Input1 = VectorLoadFloat1(&MonoBuffer[i]);
653   Объявляет — const VectorRegister4Float Input2 = VectorSet(MonoBuffer[i], MonoBuffer[i], MonoBuffer[i + 1], MonoBuffer[i + 1]);
654   Объявляет — const VectorRegister4Float Input3 = VectorLoadFloat1(&MonoBuffer[i + 1]);
656   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector1);
657   Вызывает VectorStore(Result, &DestinationBuffer[i * 6])
659   Записывает в GainVector1 значение VectorAdd(GainVector1, GainDeltasVector1)
661   Записывает в Result значение VectorMultiply(Input2, GainVector2)
662   Вызывает VectorStore(Result, &DestinationBuffer[i * 6 + 4])
664   Записывает в GainVector2 значение VectorAdd(GainVector2, GainDeltasVector2)
666   Записывает в Result значение VectorMultiply(Input3, GainVector3)
667   Вызывает VectorStore(Result, &DestinationBuffer[i * 6 + 8])
669   Записывает в GainVector3 значение VectorAdd(GainVector3, GainDeltasVector3)
```

<a id="sym-1550661"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 673 · function

```
void Audio::Mix2ChannelsTo6ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 673–676

```
675 Вызывает Mix2ChannelsTo6ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 6, Gains)
```

<a id="sym-1550662"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 697 · function

```
void Audio::Mix2ChannelsTo6ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 697–732

```
699 Объявляет — const VectorRegister4Float GainVector11 = VectorLoad(Gains);
700 Объявляет — const VectorRegister4Float GainVector21 = VectorSet(Gains[4], Gains[5], Gains[0], Gains[1]);
701 Объявляет — const VectorRegister4Float GainVector31 = VectorLoad(&Gains[2]);
703 Объявляет — const VectorRegister4Float GainVector12 = VectorLoad(Gains + 6);
704 Объявляет — const VectorRegister4Float GainVector22 = VectorSet(Gains[10], Gains[11], Gains[6], Gains[7]);
705 Объявляет — const VectorRegister4Float GainVector32 = VectorLoad(&Gains[8]);
707 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex += 2)
709   Объявляет — const int32 InputIndex = FrameIndex * 2;
710   Объявляет — const int32 OutputIndex = FrameIndex * 6;
712   Объявляет — const VectorRegister4Float Input11 = VectorLoadFloat1(&SourceBuffer[InputIndex]);
713   Объявляет — const VectorRegister4Float Input21 = VectorSet(SourceBuffer[InputIndex], SourceBuffer[InputIndex], SourceBuffer[InputIndex + 2], SourceBuffer[InputIndex + 2]);
714   Объявляет — const VectorRegister4Float Input31 = VectorLoadFloat1(&SourceBuffer[InputIndex + 2]);
716   Объявляет — const VectorRegister4Float Input12 = VectorLoadFloat1(&SourceBuffer[InputIndex + 1]);
717   Объявляет — const VectorRegister4Float Input22 = VectorSet(SourceBuffer[InputIndex + 1], SourceBuffer[InputIndex + 1], SourceBuffer[InputIndex + 3], SourceBuffer[InputIndex + 3]);
718   Объявляет — const VectorRegister4Float Input32 = VectorLoadFloat1(&SourceBuffer[InputIndex + 3]);
720   Объявляет — VectorRegister4Float Result = VectorMultiply(Input11, GainVector11);
721   Записывает в Result значение VectorMultiplyAdd(Input12, GainVector12, Result)
722   Вызывает VectorStore(Result, &DestinationBuffer[OutputIndex])
724   Записывает в Result значение VectorMultiply(Input21, GainVector21)
725   Записывает в Result значение VectorMultiplyAdd(Input22, GainVector22, Result)
726   Вызывает VectorStore(Result, &DestinationBuffer[OutputIndex + 4])
728   Записывает в Result значение VectorMultiply(Input31, GainVector31)
729   Записывает в Result значение VectorMultiplyAdd(Input32, GainVector32, Result)
730   Вызывает VectorStore(Result, &DestinationBuffer[OutputIndex + 8])
```

<a id="sym-1550663"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 734 · function

```
void Audio::Mix2ChannelsTo6ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 734–737

```
736 Вызывает Mix2ChannelsTo6ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 6, StartGains, EndGains)
```

<a id="sym-1550664"></a>

## Audio::Mix2ChannelsTo6ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 758 · function

```
void Audio::Mix2ChannelsTo6ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 758–830

```
760 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumFrames / 2.0f);
762 Объявляет — VectorRegister4Float GainVector11 = VectorLoad(StartGains);
763 Объявляет — const VectorRegister4Float DestinationVector11 = VectorLoad(EndGains);
764 Объявляет — const VectorRegister4Float GainDeltasVector11 = VectorDivide(VectorSubtract(DestinationVector11, GainVector11), NumFramesVector);
766 Объявляет — VectorRegister4Float GainVector21 = VectorSet(StartGains[4], StartGains[5], StartGains[0], StartGains[1]);
767 Объявляет — const VectorRegister4Float DestinationVector21 = VectorSet(EndGains[4], EndGains[5], EndGains[0], EndGains[1]);
768 Объявляет — const VectorRegister4Float GainDeltasVector21 = VectorDivide(VectorSubtract(DestinationVector21, GainVector21), NumFramesVector);
772 Объявляет — const VectorRegister4Float DeltaHalf21 = VectorSet(0.0f, 0.0f, 0.5f, 0.5f);
773 Записывает в GainVector21 значение VectorMultiplyAdd(GainDeltasVector21, DeltaHalf21, GainVector21)
775 Объявляет — VectorRegister4Float GainVector31 = VectorLoad(&StartGains[2]);
776 Объявляет — const VectorRegister4Float DestinationVector31 = VectorLoad(&EndGains[2]);
777 Объявляет — const VectorRegister4Float GainDeltasVector31 = VectorDivide(VectorSubtract(DestinationVector31, GainVector31), NumFramesVector);
779 Объявляет — const VectorRegister4Float DeltaHalf31 = VectorSetFloat1(0.5f);
780 Записывает в GainVector31 значение VectorMultiplyAdd(GainDeltasVector31, DeltaHalf31, GainVector31)
782 Объявляет — VectorRegister4Float GainVector12 = VectorLoad(StartGains + 6);
783 Объявляет — const VectorRegister4Float DestinationVector12 = VectorLoad(EndGains + 6);
784 Объявляет — const VectorRegister4Float GainDeltasVector12 = VectorDivide(VectorSubtract(DestinationVector12, GainVector12), NumFramesVector);
786 Объявляет — VectorRegister4Float GainVector22 = VectorSet(StartGains[10], StartGains[11], StartGains[6], StartGains[7]);
787 Объявляет — const VectorRegister4Float DestinationVector22 = VectorSet(EndGains[10], EndGains[11], EndGains[6], EndGains[7]);
788 Объявляет — const VectorRegister4Float GainDeltasVector22 = VectorDivide(VectorSubtract(DestinationVector22, GainVector22), NumFramesVector);
789 Записывает в GainVector22 значение VectorMultiplyAdd(GainDeltasVector22, DeltaHalf21, GainVector22)
791 Объявляет — VectorRegister4Float GainVector32 = VectorLoad(StartGains + 8);
792 Объявляет — const VectorRegister4Float DestinationVector32 = VectorLoad(EndGains + 8);
793 Объявляет — const VectorRegister4Float GainDeltasVector32 = VectorDivide(VectorSubtract(DestinationVector32, GainVector32), NumFramesVector);
794 Записывает в GainVector32 значение VectorMultiplyAdd(GainDeltasVector32, DeltaHalf31, GainVector32)
796 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex += 2)
798   Объявляет — const int32 InputIndex = FrameIndex * 2;
799   Объявляет — const int32 OutputIndex = FrameIndex * 6;
801   Объявляет — const VectorRegister4Float Input11 = VectorLoadFloat1(&SourceBuffer[InputIndex]);
802   Объявляет — const VectorRegister4Float Input21 = VectorSet(SourceBuffer[InputIndex], SourceBuffer[InputIndex], SourceBuffer[InputIndex + 2], SourceBuffer[InputIndex + 2]);
803   Объявляет — const VectorRegister4Float Input31 = VectorLoadFloat1(&SourceBuffer[InputIndex + 2]);
805   Объявляет — const VectorRegister4Float Input12 = VectorLoadFloat1(&SourceBuffer[InputIndex + 1]);
806   Объявляет — const VectorRegister4Float Input22 = VectorSet(SourceBuffer[InputIndex + 1], SourceBuffer[InputIndex + 1], SourceBuffer[InputIndex + 3], SourceBuffer[InputIndex + 3]);
807   Объявляет — const VectorRegister4Float Input32 = VectorLoadFloat1(&SourceBuffer[InputIndex + 3]);
809   Объявляет — VectorRegister4Float Result = VectorMultiply(Input11, GainVector11);
810   Записывает в Result значение VectorMultiplyAdd(Input12, GainVector12, Result)
811   Вызывает VectorStore(Result, &DestinationBuffer[OutputIndex])
813   Записывает в GainVector11 значение VectorAdd(GainVector11, GainDeltasVector11)
814   Записывает в GainVector12 значение VectorAdd(GainVector12, GainDeltasVector12)
816   Записывает в Result значение VectorMultiply(Input21, GainVector21)
817   Записывает в Result значение VectorMultiplyAdd(Input22, GainVector22, Result)
818   Вызывает VectorStore(Result, &DestinationBuffer[OutputIndex + 4])
820   Записывает в GainVector21 значение VectorAdd(GainVector21, GainDeltasVector21)
821   Записывает в GainVector22 значение VectorAdd(GainVector22, GainDeltasVector22)
823   Записывает в Result значение VectorMultiply(Input31, GainVector31)
824   Записывает в Result значение VectorMultiplyAdd(Input32, GainVector31, Result)
825   Вызывает VectorStore(Result, &DestinationBuffer[OutputIndex + 8])
827   Записывает в GainVector31 значение VectorAdd(GainVector31, GainDeltasVector31)
828   Записывает в GainVector32 значение VectorAdd(GainVector32, GainDeltasVector32)
```

<a id="sym-1550665"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 832 · function

```
void Audio::Apply8ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT Gains)
```

AST · строки 832–835

```
834 Вызывает Apply8ChannelGain(InterleavedBuffer.GetData(), InterleavedBuffer.Num(), Gains)
```

<a id="sym-1550666"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 837 · function

```
void Audio::Apply8ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT Gains)
```

AST · строки 837–852

```
839 Объявляет — const VectorRegister4Float GainVector1 = VectorLoad(Gains);
840 Объявляет — const VectorRegister4Float GainVector2 = VectorLoad(Gains + 4);
842 Цикл — for (int32 i = 0; i < NumSamples; i += 8)
844   Объявляет — VectorRegister4Float Result = VectorLoad(&InterleavedBuffer[i]);
845   Записывает в Result значение VectorMultiply(Result, GainVector1)
846   Вызывает VectorStore(Result, &InterleavedBuffer[i])
848   Записывает в Result значение VectorLoad(&InterleavedBuffer[i + 4])
849   Записывает в Result значение VectorMultiply(Result, GainVector2)
850   Вызывает VectorStore(Result, &InterleavedBuffer[i + 4])
```

<a id="sym-1550667"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 854 · function

```
void Audio::Apply8ChannelGain(FAlignedFloatBuffer & InterleavedBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 854–857

```
856 Вызывает Apply8ChannelGain(InterleavedBuffer.GetData(), InterleavedBuffer.Num(), StartGains, EndGains)
```

<a id="sym-1550668"></a>

## Audio::Apply8ChannelGain

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 859 · function

```
void Audio::Apply8ChannelGain(float * RESTRICT InterleavedBuffer,int32 NumSamples,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 859–885

```
861 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1(NumSamples / 8.0f);
863 Объявляет — VectorRegister4Float GainVector1 = VectorLoad(StartGains);
864 Объявляет — const VectorRegister4Float DestinationVector1 = VectorLoad(EndGains);
865 Объявляет — const VectorRegister4Float GainDeltasVector1 = VectorDivide(VectorSubtract(DestinationVector1, GainVector1), NumFramesVector);
867 Объявляет — VectorRegister4Float GainVector2 = VectorLoad(StartGains + 4);
868 Объявляет — const VectorRegister4Float DestinationVector2 = VectorLoad(EndGains + 4);
869 Объявляет — const VectorRegister4Float GainDeltasVector2 = VectorDivide(VectorSubtract(DestinationVector2, GainVector2), NumFramesVector);
871 Цикл — for (int32 i = 0; i < NumSamples; i += 8)
873   Объявляет — VectorRegister4Float Result = VectorLoad(&InterleavedBuffer[i]);
874   Записывает в Result значение VectorMultiply(Result, GainVector1)
875   Вызывает VectorStore(Result, &InterleavedBuffer[i])
877   Записывает в GainVector1 значение VectorAdd(GainVector1, GainDeltasVector1)
879   Записывает в Result значение VectorLoad(&InterleavedBuffer[i + 4])
880   Записывает в Result значение VectorMultiply(Result, GainVector2)
881   Вызывает VectorStore(Result, &InterleavedBuffer[i + 4])
883   Записывает в GainVector2 значение VectorAdd(GainVector2, GainDeltasVector2)
```

<a id="sym-1550669"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 887 · function

```
void Audio::MixMonoTo8ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 887–890

```
889 Вызывает MixMonoTo8ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 8, Gains)
```

<a id="sym-1550670"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 906 · function

```
void Audio::MixMonoTo8ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 906–921

```
908 Объявляет — const VectorRegister4Float GainVector1 = VectorLoad(Gains);
909 Объявляет — const VectorRegister4Float GainVector2 = VectorLoad(Gains + 4);
911 Цикл — for (int32 i = 0; i < NumFrames; i++)
913   Объявляет — VectorRegister4Float Result = VectorLoadFloat1(&MonoBuffer[i]);
914   Записывает в Result значение VectorMultiply(Result, GainVector1)
915   Вызывает VectorStore(Result, &DestinationBuffer[i * 8])
917   Записывает в Result значение VectorLoadFloat1(&MonoBuffer[i])
918   Записывает в Result значение VectorMultiply(Result, GainVector2)
919   Вызывает VectorStore(Result, &DestinationBuffer[i * 8 + 4])
```

<a id="sym-1550671"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 923 · function

```
void Audio::MixMonoTo8ChannelsFast(const FAlignedFloatBuffer & MonoBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 923–926

```
925 Вызывает MixMonoTo8ChannelsFast(MonoBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 8, StartGains, EndGains)
```

<a id="sym-1550672"></a>

## Audio::MixMonoTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 941 · function

```
void Audio::MixMonoTo8ChannelsFast(const float * RESTRICT MonoBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 941–966

```
943 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1((float) NumFrames);
945 Объявляет — VectorRegister4Float GainVector1 = VectorLoad(StartGains);
946 Объявляет — const VectorRegister4Float DestinationVector1 = VectorLoad(EndGains);
947 Объявляет — const VectorRegister4Float GainDeltasVector1 = VectorDivide(VectorSubtract(DestinationVector1, GainVector1), NumFramesVector);
949 Объявляет — VectorRegister4Float GainVector2 = VectorLoad(StartGains + 4);
950 Объявляет — const VectorRegister4Float DestinationVector2 = VectorLoad(EndGains + 4);
951 Объявляет — const VectorRegister4Float GainDeltasVector2 = VectorDivide(VectorSubtract(DestinationVector2, GainVector2), NumFramesVector);
953 Цикл — for (int32 i = 0; i < NumFrames; i++)
955   Объявляет — const VectorRegister4Float Input = VectorLoadFloat1(&MonoBuffer[i]);
956   Объявляет — VectorRegister4Float Result = VectorMultiply(Input, GainVector1);
957   Вызывает VectorStore(Result, &DestinationBuffer[i * 8])
959   Записывает в GainVector1 значение VectorAdd(GainVector1, GainDeltasVector1)
961   Записывает в Result значение VectorMultiply(Input, GainVector2)
962   Вызывает VectorStore(Result, &DestinationBuffer[i * 8 + 4])
964   Записывает в GainVector2 значение VectorAdd(GainVector2, GainDeltasVector2)
```

<a id="sym-1550673"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 968 · function

```
void Audio::Mix2ChannelsTo8ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 968–971

```
970 Вызывает Mix2ChannelsTo8ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 8, Gains)
```

<a id="sym-1550674"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 992 · function

```
void Audio::Mix2ChannelsTo8ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST · строки 992–1013

```
994 Объявляет — const VectorRegister4Float GainVector11 = VectorLoad(Gains);
995 Объявляет — const VectorRegister4Float GainVector21 = VectorLoad(Gains + 4);
996 Объявляет — const VectorRegister4Float GainVector12 = VectorLoad(Gains + 8);
997 Объявляет — const VectorRegister4Float GainVector22 = VectorLoad(Gains + 12);
999 Цикл — for (int32 i = 0; i < NumFrames; i++)
1001   Объявляет — const VectorRegister4Float Input1 = VectorLoadFloat1(&SourceBuffer[i*2]);
1002   Объявляет — const VectorRegister4Float Input2 = VectorLoadFloat1(&SourceBuffer[i * 2 + 1]);
1004   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector11);
1005   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector12, Result)
1007   Вызывает VectorStore(Result, &DestinationBuffer[i * 8])
1009   Записывает в Result значение VectorMultiply(Input1, GainVector21)
1010   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector22, Result)
1011   Вызывает VectorStore(Result, &DestinationBuffer[i * 8 + 4])
```

<a id="sym-1550675"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1015 · function

```
void Audio::Mix2ChannelsTo8ChannelsFast(const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 1015–1018

```
1017 Вызывает Mix2ChannelsTo8ChannelsFast(SourceBuffer.GetData(), DestinationBuffer.GetData(), DestinationBuffer.Num() / 8, StartGains, EndGains)
```

<a id="sym-1550676"></a>

## Audio::Mix2ChannelsTo8ChannelsFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1039 · function

```
void Audio::Mix2ChannelsTo8ChannelsFast(const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 1039–1078

```
1041 Объявляет — const VectorRegister4Float NumFramesVector = VectorSetFloat1((float) NumFrames);
1043 Объявляет — VectorRegister4Float GainVector11 = VectorLoad(StartGains);
1044 Объявляет — const VectorRegister4Float DestinationVector11 = VectorLoad(EndGains);
1045 Объявляет — const VectorRegister4Float GainDeltasVector11 = VectorDivide(VectorSubtract(DestinationVector11, GainVector11), NumFramesVector);
1047 Объявляет — VectorRegister4Float GainVector21 = VectorLoad(StartGains + 4);
1048 Объявляет — const VectorRegister4Float DestinationVector21 = VectorLoad(EndGains + 4);
1049 Объявляет — const VectorRegister4Float GainDeltasVector21 = VectorDivide(VectorSubtract(DestinationVector21, GainVector21), NumFramesVector);
1051 Объявляет — VectorRegister4Float GainVector12 = VectorLoad(StartGains + 8);
1052 Объявляет — const VectorRegister4Float DestinationVector12 = VectorLoad(EndGains + 8);
1053 Объявляет — const VectorRegister4Float GainDeltasVector12 = VectorDivide(VectorSubtract(DestinationVector12, GainVector12), NumFramesVector);
1055 Объявляет — VectorRegister4Float GainVector22 = VectorLoad(StartGains + 12);
1056 Объявляет — const VectorRegister4Float DestinationVector22 = VectorLoad(EndGains + 12);
1057 Объявляет — const VectorRegister4Float GainDeltasVector22 = VectorDivide(VectorSubtract(DestinationVector22, GainVector22), NumFramesVector);
1059 Цикл — for (int32 i = 0; i < NumFrames; i++)
1061   Объявляет — const VectorRegister4Float Input1 = VectorLoadFloat1(&SourceBuffer[i*2]);
1062   Объявляет — const VectorRegister4Float Input2 = VectorLoadFloat1(&SourceBuffer[i * 2 + 1]);
1064   Объявляет — VectorRegister4Float Result = VectorMultiply(Input1, GainVector11);
1065   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector12, Result)
1066   Вызывает VectorStore(Result, &DestinationBuffer[i * 8])
1068   Записывает в GainVector11 значение VectorAdd(GainVector11, GainDeltasVector11)
1069   Записывает в GainVector12 значение VectorAdd(GainVector12, GainDeltasVector12)
1071   Записывает в Result значение VectorMultiply(Input1, GainVector21)
1072   Записывает в Result значение VectorMultiplyAdd(Input2, GainVector22, Result)
1073   Вызывает VectorStore(Result, &DestinationBuffer[i * 8 + 4])
1075   Записывает в GainVector21 значение VectorAdd(GainVector21, GainDeltasVector21)
1076   Записывает в GainVector22 значение VectorAdd(GainVector22, GainDeltasVector22)
```

<a id="sym-1550677"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1083 · function

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,const float * RESTRICT Gains)
```

AST · строки 1083–1086

```
1085 Вызывает DownmixBuffer(NumSourceChannels, NumDestinationChannels, SourceBuffer.GetData(), DestinationBuffer.GetData(), SourceBuffer.Num() / NumSourceChannels, Gains)
```

<a id="sym-1550678"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1088 · function

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,const float * RESTRICT Gains)
```

AST с фрагментами · строки 1088–1105

```
1090 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
1092   Объявляет — float* RESTRICT OutputFrame = &DestinationBuffer[FrameIndex * NumDestinationChannels];
1093   Объявляет — const float* RESTRICT InputFrame = &SourceBuffer[FrameIndex * NumSourceChannels];
1095   Цикл — for (int32 OutputChannelIndex = 0; OutputChannelIndex < NumDestinationChannels; OutputChannelIndex++)
1097     Объявляет — float Value = 0.f;
1098     Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < NumSourceChannels; InputChannelIndex++)
1100       Обновляет Value операцией += с InputFrame[InputChannelIndex] * Gains[InputChannelIndex * NumDestinationChannels + OutputChannelIndex]
1102     Записывает в OutputFrame[OutputChannelIndex] значение Value
```

<a id="sym-1550679"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1107 · function

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & DestinationBuffer,float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST · строки 1107–1110

```
1109 Вызывает DownmixBuffer(NumSourceChannels, NumDestinationChannels, SourceBuffer.GetData(), DestinationBuffer.GetData(), SourceBuffer.Num() / NumSourceChannels, StartGains, EndGains)
```

<a id="sym-1550680"></a>

## Audio::DownmixBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1112 · function

```
void Audio::DownmixBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const float * RESTRICT SourceBuffer,float * RESTRICT DestinationBuffer,int32 NumFrames,float * RESTRICT StartGains,const float * RESTRICT EndGains)
```

AST с фрагментами · строки 1112–1144

```
1115 Вызывает check(NumSourceChannels <= 8 && NumDestinationChannels <= 8)
1116 Объявляет — alignas(16) float GainDeltas[8 * 8];
1118 Цикл — for (int32 OutputChannelIndex = 0; OutputChannelIndex < NumDestinationChannels; OutputChannelIndex++)
1120   Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < NumSourceChannels; InputChannelIndex++)
1122     Объявляет — const int32 GainMatrixIndex = InputChannelIndex * NumDestinationChannels + OutputChannelIndex;
1123     Записывает в GainDeltas[GainMatrixIndex] значение (EndGains[GainMatrixIndex] - StartGains[GainMatrixIndex]) / NumFrames
1127 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
1129   Объявляет — float* RESTRICT OutputFrame = &DestinationBuffer[FrameIndex * NumDestinationChannels];
1130   Объявляет — const float* RESTRICT InputFrame = &SourceBuffer[FrameIndex * NumSourceChannels];
1132   Цикл — for (int32 OutputChannelIndex = 0; OutputChannelIndex < NumDestinationChannels; OutputChannelIndex++)
1134     Объявляет — float Value = 0.f;
1135     Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < NumSourceChannels; InputChannelIndex++)
1137       Объявляет — const int32 GainMatrixIndex = InputChannelIndex * NumDestinationChannels + OutputChannelIndex;
1138       Обновляет Value операцией += с InputFrame[InputChannelIndex] * StartGains[GainMatrixIndex]
1139       Обновляет StartGains[GainMatrixIndex] операцией += с GainDeltas[GainMatrixIndex]
1141     Записывает в OutputFrame[OutputChannelIndex] значение Value
```

<a id="sym-1550681"></a>

## Audio::DownmixAndSumIntoBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1147 · function

```
void Audio::DownmixAndSumIntoBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const FAlignedFloatBuffer & SourceBuffer,FAlignedFloatBuffer & BufferToSumTo,const float * RESTRICT Gains)
```

AST · строки 1147–1150

```
1149 Вызывает DownmixAndSumIntoBuffer(NumSourceChannels, NumDestinationChannels, SourceBuffer.GetData(), BufferToSumTo.GetData(), SourceBuffer.Num() / NumSourceChannels, Gains)
```

<a id="sym-1550682"></a>

## Audio::DownmixAndSumIntoBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1152 · function

```
void Audio::DownmixAndSumIntoBuffer(int32 NumSourceChannels,int32 NumDestinationChannels,const float * RESTRICT SourceBuffer,float * RESTRICT BufferToSumTo,int32 NumFrames,const float * RESTRICT Gains)
```

AST с фрагментами · строки 1152–1169

```
1154 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumFrames; FrameIndex++)
1156   Объявляет — float* RESTRICT OutputFrame = &BufferToSumTo[FrameIndex * NumDestinationChannels];
1157   Объявляет — const float* RESTRICT InputFrame = &SourceBuffer[FrameIndex * NumSourceChannels];
1159   Цикл — for (int32 OutputChannelIndex = 0; OutputChannelIndex < NumDestinationChannels; OutputChannelIndex++)
1161     Объявляет — float Value = 0.f;
1162     Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < NumSourceChannels; InputChannelIndex++)
1164       Обновляет Value операцией += с InputFrame[InputChannelIndex] * Gains[InputChannelIndex * NumDestinationChannels + OutputChannelIndex]
1166     Обновляет OutputFrame[OutputChannelIndex] операцией += с Value
```

<a id="sym-1550683"></a>

## Audio::BufferInterleave2ChannelFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1172 · function

```
void Audio::BufferInterleave2ChannelFast(const FAlignedFloatBuffer & InBuffer1,const FAlignedFloatBuffer & InBuffer2,FAlignedFloatBuffer & OutBuffer)
```

AST · строки 1172–1182

```
1174 Вызывает checkf(InBuffer1.Num() == InBuffer2.Num(), TEXT("InBuffer1 Num not equal to InBuffer2 Num"))
1176 Объявляет — const int32 InNum = InBuffer1.Num();
1178 Вызывает OutBuffer.Reset(2 * InNum)
1179 Вызывает OutBuffer.AddUninitialized(2 * InNum)
1181 Вызывает BufferInterleave2ChannelFast(InBuffer1.GetData(), InBuffer2.GetData(), OutBuffer.GetData(), InNum)
```

<a id="sym-1550684"></a>

## Audio::BufferInterleave2ChannelFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1185 · function

```
void Audio::BufferInterleave2ChannelFast(const float * RESTRICT InBuffer1,const float * RESTRICT InBuffer2,float * RESTRICT OutBuffer,const int32 InNum)
```

AST · строки 1185–1214

```
1187 Вызывает checkf(InNum >= 4, TEXT("Buffer must have at least %i elements."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1188 Вызывает checkf(0 == (InNum % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER), TEXT("Buffer length be a multiple of %i."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1190 Объявляет — const int32 OutNum = 2 * InNum;
1192 Объявляет — int32 OutPos = 0;
1193 Цикл — for (int32 i = 0; i < InNum; i += AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1196   Объявляет — VectorRegister4Float Vector1 = VectorLoad(&InBuffer1[i]);
1198   Объявляет — VectorRegister4Float Vector2 = VectorLoad(&InBuffer2[i]);
1201   Объявляет — VectorRegister4Float HalfInterleaved = VectorShuffle(Vector1, Vector2, 0, 1, 0, 1);
1203   Объявляет — VectorRegister4Float Interleaved = VectorSwizzle(HalfInterleaved, 0, 2, 1, 3);
1204   Вызывает VectorStore(Interleaved, &OutBuffer[OutPos])
1205   Обновляет OutPos операцией += с AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
1208   Записывает в HalfInterleaved значение VectorShuffle(Vector1, Vector2, 2, 3, 2, 3)
1210   Записывает в Interleaved значение VectorSwizzle(HalfInterleaved, 0, 2, 1, 3)
1211   Вызывает VectorStore(Interleaved, &OutBuffer[OutPos])
1212   Обновляет OutPos операцией += с AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
```

<a id="sym-1550685"></a>

## Audio::BufferDeinterleave2ChannelFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1217 · function

```
void Audio::BufferDeinterleave2ChannelFast(const FAlignedFloatBuffer & InBuffer,FAlignedFloatBuffer & OutBuffer1,FAlignedFloatBuffer & OutBuffer2)
```

AST · строки 1217–1229

```
1219 Объявляет — const int32 InNum = InBuffer.Num();
1220 Объявляет — const int32 InNumFrames = InNum / 2;
1221 Объявляет — const int32 OutNum = InNumFrames;
1223 Вызывает OutBuffer1.Reset(OutNum)
1224 Вызывает OutBuffer2.Reset(OutNum)
1225 Вызывает OutBuffer1.AddUninitialized(OutNum)
1226 Вызывает OutBuffer2.AddUninitialized(OutNum)
1228 Вызывает BufferDeinterleave2ChannelFast(InBuffer.GetData(), OutBuffer1.GetData(), OutBuffer2.GetData(), InNumFrames)
```

<a id="sym-1550686"></a>

## Audio::BufferDeinterleave2ChannelFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1232 · function

```
void Audio::BufferDeinterleave2ChannelFast(const float * RESTRICT InBuffer,float * RESTRICT OutBuffer1,float * RESTRICT OutBuffer2,const int32 InNumFrames)
```

AST · строки 1232–1255

```
1234 Вызывает checkf(InNumFrames >= AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, TEXT("Buffer must have at least %i elements."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1235 Вызывает checkf(0 == (InNumFrames % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER), TEXT("Buffer length be a multiple of %i."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1237 Объявляет — int32 InNum = InNumFrames * 2;
1238 Объявляет — int32 OutPos = 0;
1239 Цикл — for (int32 InPos = 0; InPos < InNum; InPos += 8)
1242   Объявляет — VectorRegister4Float InVector1 = VectorLoad(&InBuffer[InPos]);
1243   Объявляет — VectorRegister4Float InVector2 = VectorLoad(&InBuffer[InPos + 4]);
1246   Объявляет — VectorRegister4Float OutVector = VectorShuffle(InVector1, InVector2, 0, 2, 0, 2);
1247   Вызывает VectorStore(OutVector, &OutBuffer1[OutPos])
1250   Записывает в OutVector значение VectorShuffle(InVector1, InVector2, 1, 3, 1, 3)
1251   Вызывает VectorStore(OutVector, &OutBuffer2[OutPos])
1253   Обновляет OutPos операцией += с AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
```

<a id="sym-1550687"></a>

## Audio::BufferSum2ChannelToMonoFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1258 · function

```
void Audio::BufferSum2ChannelToMonoFast(const FAlignedFloatBuffer & InSamples,FAlignedFloatBuffer & OutSamples)
```

AST · строки 1258–1267

```
1260 Объявляет — const int32 InNum = InSamples.Num();
1261 Объявляет — const int32 Frames = InNum / 2;
1263 Вызывает OutSamples.Reset(Frames)
1264 Вызывает OutSamples.AddUninitialized(Frames)
1266 Вызывает BufferSum2ChannelToMonoFast(InSamples.GetData(), OutSamples.GetData(), Frames)
```

<a id="sym-1550688"></a>

## Audio::BufferSum2ChannelToMonoFast

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1270 · function

```
void Audio::BufferSum2ChannelToMonoFast(const float * RESTRICT InSamples,float * RESTRICT OutSamples,const int32 InNumFrames)
```

AST · строки 1270–1298

```
1272 Вызывает checkf(InNumFrames >= AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER, TEXT("Buffer must have at least %i elements."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1273 Вызывает checkf(0 == (InNumFrames % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER), TEXT("Buffer length be a multiple of %i."), AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
1275 Объявляет — const int32 InNum = InNumFrames * 2;
1276 Объявляет — int32 OutPos = 0;
1277 Цикл — for (int32 i = 0; i < InNum; i += 8)
1281   Объявляет — VectorRegister4Float Buffer1 = VectorLoad(&InSamples[i]);
1283   Объявляет — VectorRegister4Float Buffer2 = VectorLoad(&InSamples[i + 4]);
1287   Объявляет — VectorRegister4Float Channel0 = VectorShuffle(Buffer1, Buffer2, 0, 2, 0, 2);
1289   Объявляет — VectorRegister4Float Channel1 = VectorShuffle(Buffer1, Buffer2, 1, 3, 1, 3);
1293   Объявляет — VectorRegister4Float Out = VectorAdd(Channel0, Channel1);
1295   Вызывает VectorStore(Out, &OutSamples[OutPos])
1296   Обновляет OutPos операцией += с AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER
```

<a id="sym-1550689"></a>

## Audio::FBufferLinearEase::FBufferLinearEase

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1301 · function

```
Audio::FBufferLinearEase::FBufferLinearEase()
```

AST · строки 1301–1301

```
1301 Пустое тело функции.
```

<a id="sym-1550690"></a>

## Audio::FBufferLinearEase::FBufferLinearEase

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1302 · function

```
Audio::FBufferLinearEase::FBufferLinearEase(const FAlignedFloatBuffer & InSourceValues,const FAlignedFloatBuffer & InTargetValues,int32 InLerpLength)
```

Передаёт управление Init с аргументами InSourceValues, InTargetValues, InLerpLength. Сам вызов записан как отдельная инструкция.

AST · строки 1302–1305

```
1304 Вызывает Init(InSourceValues, InTargetValues, InLerpLength)
```

<a id="sym-1550691"></a>

## Audio::FBufferLinearEase::~FBufferLinearEase

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1307 · function

```
Audio::FBufferLinearEase::~FBufferLinearEase()
```

AST · строки 1307–1307

```
1307 Пустое тело функции.
```

<a id="sym-1550692"></a>

## Audio::FBufferLinearEase::Init

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1309 · function

```
void Audio::FBufferLinearEase::Init(const FAlignedFloatBuffer & InSourceValues,const FAlignedFloatBuffer & InTargetValues,int32 InLerpLength)
```

AST · строки 1309–1329

```
1311 Вызывает check(InSourceValues.Num())
1312 Вызывает check(InTargetValues.Num())
1313 Вызывает check(InLerpLength > 0)
1315 Записывает в BufferLength значение InSourceValues.Num()
1317 Вызывает check(InTargetValues.Num() == BufferLength)
1318 Записывает в LerpLength значение InLerpLength
1319 Записывает в CurrentLerpStep значение 0
1322 Вызывает DeltaBuffer.Reset()
1323 Вызывает DeltaBuffer.AddZeroed(BufferLength)
1325 Объявляет — const float OneOverLerpLength = 1.0f / static_cast<float>(LerpLength);
1327 Вызывает ArraySubtract(InTargetValues, InSourceValues, DeltaBuffer)
1328 Вызывает ArrayMultiplyByConstantInPlace(DeltaBuffer, OneOverLerpLength)
```

<a id="sym-1550693"></a>

## Audio::FBufferLinearEase::Update

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1331 · function

```
bool Audio::FBufferLinearEase::Update(FAlignedFloatBuffer & InSourceValues)
```

AST · строки 1331–1344

```
1333 Вызывает check(InSourceValues.Num() == BufferLength)
1334 Вызывает check(CurrentLerpStep != LerpLength)
1336 Вызывает ArrayMixIn(DeltaBuffer, InSourceValues)
1338 Если (++CurrentLerpStep == LerpLength)
1340   Возвращает true
1343 Возвращает false
```

<a id="sym-1550694"></a>

## Audio::FBufferLinearEase::Update

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1346 · function

```
bool Audio::FBufferLinearEase::Update(uint32 StepsToJumpForward,FAlignedFloatBuffer & InSourceValues)
```

AST · строки 1346–1364

```
1348 Вызывает check(InSourceValues.Num() == BufferLength)
1349 Вызывает check(CurrentLerpStep != LerpLength)
1350 Вызывает check(StepsToJumpForward)
1352 Объявляет — bool bIsComplete = false;
1353 Если ((CurrentLerpStep += StepsToJumpForward) >= LerpLength)
1355   Обновляет StepsToJumpForward операцией -= с (CurrentLerpStep - LerpLength)
1356   Записывает в CurrentLerpStep значение LerpLength
1357   Записывает в bIsComplete значение true
1360 Вызывает ArrayMixIn(DeltaBuffer, InSourceValues, static_cast<float>(StepsToJumpForward))
1362 Возвращает bIsComplete
```

<a id="sym-1550695"></a>

## Audio::FBufferLinearEase::GetDeltaBuffer

Source/Runtime/SignalProcessing/Private/BufferVectorOperations.cpp, строка 1365 · function

```
const FAlignedFloatBuffer & Audio::FBufferLinearEase::GetDeltaBuffer()
```

Границы Ctags · строки 1365–1368

```
1367 Возвращает DeltaBuffer
```

<a id="sym-1550696"></a>

## Audio::ChannelMapPrivate::Create2DGenericInputChannelMap

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 219 · function

```
bool Audio::ChannelMapPrivate::Create2DGenericInputChannelMap(int32 InNumInputChannels,int32 InNumOutputChannels,TArray<float> & OutChannelMap)
```

AST с фрагментами · строки 219–238

```
221 Объявляет — const int32 OutputChannelMapIndex = InNumOutputChannels - 1;
222 Вызывает check(OutputChannelMapIndex >= 0)
223 Вызывает check(OutputChannelMapIndex < ChannelMapMaxNumChannels)
225 Объявляет — const float* RESTRICT Matrix = OutputChannelMaps[OutputChannelMapIndex];
226 Вызывает check(Matrix != nullptr)
228 Цикл — for (int32 InputChannel = 0; InputChannel < InNumInputChannels; ++InputChannel)
230   Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
232     Объявляет — const int32 Index = OutputChannel * ChannelMapMaxNumChannels + InputChannel;
233     Вызывает OutChannelMap.Add(Matrix[Index])
237 Возвращает true
```

<a id="sym-1550697"></a>

## Audio::ChannelMapPrivate::Create2DMonoInputChannelMap

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 248 · function

```
bool Audio::ChannelMapPrivate::Create2DMonoInputChannelMap(int32 InNumOutputChannels,EChannelMapMonoUpmixMethod InMonoChannelUpmixMethod,bool bInIsCenterChannelOnly,TArray<float> & OutChannelMap)
```

AST с фрагментами · строки 248–311

```
250 Объявляет — const int32 OutputChannelMapIndex = InNumOutputChannels - 1;
251 Вызывает check(OutputChannelMapIndex >= 0)
252 Вызывает check(OutputChannelMapIndex < ChannelMapMaxNumChannels)
255 Если (InNumOutputChannels == 1)
257   Вызывает OutChannelMap.Add(1.0f)
259 Иначе
263   Если ((InNumOutputChannels == 3 || InNumOutputChannels > 4) && bInIsCenterChannelOnly)
265     Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
268       Если (OutputChannel == 2)
270         Вызывает OutChannelMap.Add(1.0f)
272       Иначе
274         Вызывает OutChannelMap.Add(0.0f)
278   Иначе
281     Выбор ветви — switch (InMonoChannelUpmixMethod)
283       Ветка EChannelMapMonoUpmixMethod::Linear
284         Вызывает OutChannelMap.Add(Audio::MonoUpmixLinear)
285         Вызывает OutChannelMap.Add(Audio::MonoUpmixLinear)
286         Выходит из ближайшего цикла или switch — break;
288       Ветка EChannelMapMonoUpmixMethod::EqualPower
289         Вызывает OutChannelMap.Add(Audio::MonoUpmixEqualPower)
290         Вызывает OutChannelMap.Add(Audio::MonoUpmixEqualPower)
291         Выходит из ближайшего цикла или switch — break;
293       Ветка EChannelMapMonoUpmixMethod::FullVolume
294         Вызывает OutChannelMap.Add(Audio::MonoUpmixFullVolume)
295         Вызывает OutChannelMap.Add(Audio::MonoUpmixFullVolume)
296         Выходит из ближайшего цикла или switch — break;
299     Объявляет — const float* RESTRICT Matrix = OutputChannelMaps[OutputChannelMapIndex];
300     Вызывает check(Matrix != nullptr)
302     Цикл — for (int32 OutputChannel = 2; OutputChannel < InNumOutputChannels; ++OutputChannel)
304       Объявляет — const int32 Index = OutputChannel * ChannelMapMaxNumChannels;
305       Вызывает OutChannelMap.Add(Matrix[Index])
310 Возвращает true
```

<a id="sym-1550698"></a>

## Audio::ChannelMapPrivate::Create2DQuadInputChannelMap

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 319 · function

```
bool Audio::ChannelMapPrivate::Create2DQuadInputChannelMap(int32 InNumOutputChannels,TArray<float> & OutChannelMap)
```

AST с фрагментами · строки 319–359

```
321 Объявляет — const int32 OutputChannelMapIndex = InNumOutputChannels - 1;
323 Вызывает check(OutputChannelMapIndex >= 0)
324 Вызывает check(OutputChannelMapIndex < ChannelMapMaxNumChannels)
326 Объявляет — const float* RESTRICT Matrix = OutputChannelMaps[OutputChannelMapIndex];
327 Вызывает check(Matrix != nullptr)
330 Объявляет — const int32 FrontLeftChannel = 0;
331 Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
333   Объявляет — const int32 Index = OutputChannel * ChannelMapMaxNumChannels + FrontLeftChannel;
334   Вызывает OutChannelMap.Add(Matrix[Index])
337 Объявляет — const int32 FrontRightChannel = 1;
338 Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
340   Объявляет — const int32 Index = OutputChannel * ChannelMapMaxNumChannels + FrontRightChannel;
341   Вызывает OutChannelMap.Add(Matrix[Index])
344 Объявляет — const int32 SurroundLeftChannel = 4;
345 Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
347   Объявляет — const int32 Index = OutputChannel * ChannelMapMaxNumChannels + SurroundLeftChannel;
348   Вызывает OutChannelMap.Add(Matrix[Index])
351 Объявляет — const int32 SurroundRightChannel = 5;
352 Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
354   Объявляет — const int32 Index = OutputChannel * ChannelMapMaxNumChannels + SurroundRightChannel;
355   Вызывает OutChannelMap.Add(Matrix[Index])
358 Возвращает true
```

<a id="sym-1550699"></a>

## Audio::ChannelMapPrivate::EnsureValidChannelCounts

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 362 · function

```
bool Audio::ChannelMapPrivate::EnsureValidChannelCounts(int32 InNumInputChannels,int32 InNumOutputChannels)
```

AST · строки 362–375

```
364 Объявляет — const bool bIsValidNumOutputChannels = (InNumOutputChannels > 0) && (InNumOutputChannels <= ChannelMapMaxNumChannels);
365 Если (ensureMsgf(bIsValidNumOutputChannels, TEXT("Invalid number of output channels: %d"), InNumOutputChannels))
367   Объявляет — const bool bIsValidNumInputChannels = (InNumInputChannels > 0) && (InNumInputChannels <= ChannelMapMaxNumChannels);
368   Если (ensureMsgf(bIsValidNumInputChannels, TEXT("Invalid number of input channels: %d"), InNumInputChannels))
370     Возвращает true
374 Возвращает false
```

<a id="sym-1550700"></a>

## Audio::ChannelMapPrivate::TransposeOutputMajorOrderToInputMajorOrder

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 379 · function

```
void Audio::ChannelMapPrivate::TransposeOutputMajorOrderToInputMajorOrder(int32 InNumInputChannels,int32 InNumOutputChannels,TArray<float> & OutChannelMap)
```

AST · строки 379–396

```
381 Вызывает check(OutChannelMap.Num() == (InNumInputChannels * InNumOutputChannels))
384 Объявляет — TArray<float> CopyOfMap = OutChannelMap;
385 Цикл — for (int32 InputChannelIndex = 0; InputChannelIndex < InNumInputChannels; InputChannelIndex++)
387   Объявляет — int32 OriginalIndex = InputChannelIndex * InNumOutputChannels;
388   Объявляет — int32 NewIndex = InputChannelIndex;
389   Цикл — for (int32 OutputChannelIndex = 0; OutputChannelIndex < InNumOutputChannels; OutputChannelIndex++)
391     Записывает в OutChannelMap[NewIndex] значение CopyOfMap[OriginalIndex]
392     Операция — OriginalIndex++
393     Обновляет NewIndex операцией += с InNumInputChannels
```

<a id="sym-1550701"></a>

## Audio::Create2DChannelMap

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 400 · function

```
bool Audio::Create2DChannelMap(const FChannelMapParams & InParams,TArray<float> & OutChannelMap)
```

AST · строки 400–433

```
402 Объявляет — using namespace ChannelMapPrivate;
404 Если (!EnsureValidChannelCounts(InParams.NumInputChannels, InParams.NumOutputChannels))
406   Возвращает false
409 Объявляет — bool bSuccess = false;
412 Если (InParams.NumInputChannels == 1)
414   Записывает в bSuccess значение Create2DMonoInputChannelMap(InParams.NumOutputChannels, InParams.MonoUpmixMethod, InParams.bIsCenterChannelOnly, OutChannelMap)
416 Иначе
416   Если (InParams.NumInputChannels == 4)
418     Записывает в bSuccess значение Create2DQuadInputChannelMap(InParams.NumOutputChannels, OutChannelMap)
420   Иначе
422     Записывает в bSuccess значение Create2DGenericInputChannelMap(InParams.NumInputChannels, InParams.NumOutputChannels, OutChannelMap)
427 Если (bSuccess && (InParams.Order == EChannelMapOrder::InputMajorOrder))
429   Вызывает TransposeOutputMajorOrderToInputMajorOrder(InParams.NumInputChannels, InParams.NumOutputChannels, OutChannelMap)
432 Возвращает bSuccess
```

<a id="sym-1550702"></a>

## Audio::CreateVorbis2DChannelMap

Source/Runtime/SignalProcessing/Private/ChannelMap.cpp, строка 435 · function

```
bool Audio::CreateVorbis2DChannelMap(int32 InNumOutputChannels,EChannelMapOrder InOrder,TArray<float> & OutVorbisChannelMap)
```

AST · строки 435–466

```
437 Объявляет — using namespace ChannelMapPrivate;
439 Если (!ensureMsgf((InNumOutputChannels > 0) && (InNumOutputChannels <= ChannelMapMaxNumChannels), TEXT("Invalid number of output channels: %d"), InNumOutputChannels))
441   Возвращает false
445 Объявляет — const int32 OutputChannelMapIndex = InNumOutputChannels - 1;
446 Объявляет — const float* VorbisMatrix = VorbisChannelMaps[OutputChannelMapIndex];
447 Вызывает check(nullptr != VorbisMatrix)
450 Цикл — for (int32 InputChannel = 0; InputChannel < ChannelMapVorbisNumChannels; ++InputChannel)
452   Цикл — for (int32 OutputChannel = 0; OutputChannel < InNumOutputChannels; ++OutputChannel)
454     Объявляет — const int32 Index = OutputChannel * ChannelMapVorbisNumChannels + InputChannel;
455     Вызывает OutVorbisChannelMap.Add(VorbisMatrix[Index])
460 Если (InOrder == EChannelMapOrder::InputMajorOrder)
462   Вызывает TransposeOutputMajorOrderToInputMajorOrder(ChannelMapVorbisNumChannels, InNumOutputChannels, OutVorbisChannelMap)
465 Возвращает true
```

<a id="sym-1550703"></a>

## Audio::FCheckedAudioBuffer::operator =

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 12 · function

```
void Audio::FCheckedAudioBuffer::operator =(const FAlignedFloatBuffer & InOther)
```

AST · строки 12–17

```
14 Вызывает DoCheck(Buffer)
15 Вызывает DoCheck(InOther)
16 Записывает в Buffer значение InOther
```

<a id="sym-1550704"></a>

## Audio::FCheckedAudioBuffer::GetData

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 19 · function

```
float * Audio::FCheckedAudioBuffer::GetData()
```

AST · строки 19–23

```
21 Вызывает DoCheck(Buffer)
22 Возвращает Buffer.GetData()
```

<a id="sym-1550705"></a>

## Audio::FCheckedAudioBuffer::Num

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 25 · function

```
int32 Audio::FCheckedAudioBuffer::Num() const
```

AST · строки 25–29

```
27 Вызывает DoCheck(Buffer)
28 Возвращает Buffer.Num()
```

<a id="sym-1550706"></a>

## Audio::FCheckedAudioBuffer::Reserve

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 31 · function

```
void Audio::FCheckedAudioBuffer::Reserve(const int32 InSize)
```

Передаёт управление Buffer.Reserve с аргументами InSize. Сам вызов записан как отдельная инструкция.

AST · строки 31–34

```
33 Вызывает Buffer.Reserve(InSize)
```

<a id="sym-1550707"></a>

## Audio::FCheckedAudioBuffer::Reset

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 36 · function

```
void Audio::FCheckedAudioBuffer::Reset(const int32 InSize)
```

AST · строки 36–41

```
38 Вызывает Buffer.Reset(InSize)
39 Записывает в bFailedChecks значение false
40 Записывает в FailedFlags значение ECheckBufferFlags::None
```

<a id="sym-1550708"></a>

## Audio::FCheckedAudioBuffer::AddZeroed

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 43 · function

```
void Audio::FCheckedAudioBuffer::AddZeroed(const int32 InSize)
```

AST · строки 43–47

```
45 Вызывает DoCheck(Buffer)
46 Вызывает Buffer.AddZeroed(InSize)
```

<a id="sym-1550709"></a>

## Audio::FCheckedAudioBuffer::SetNumZeroed

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 49 · function

```
void Audio::FCheckedAudioBuffer::SetNumZeroed(const int32 InSize)
```

AST · строки 49–53

```
51 Вызывает DoCheck(Buffer)
52 Вызывает Buffer.SetNumZeroed(InSize)
```

<a id="sym-1550710"></a>

## Audio::FCheckedAudioBuffer::SetNumUninitialized

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 55 · function

```
void Audio::FCheckedAudioBuffer::SetNumUninitialized(const int32 InNum)
```

Возвращает результат Buffer.SetNumUninitialized с аргументами InNum. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Buffer.SetNumUninitialized(InNum)
```

<a id="sym-1550711"></a>

## Audio::FCheckedAudioBuffer::GetBuffer

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 60 · function

```
Audio::FAlignedFloatBuffer & Audio::FCheckedAudioBuffer::GetBuffer()
```

Границы Ctags · строки 60–64

```
62 Вызывает DoCheck(Buffer)
63 Возвращает Buffer
```

<a id="sym-1550712"></a>

## Audio::FCheckedAudioBuffer::GetBuffer

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 66 · function

```
const Audio::FAlignedFloatBuffer & Audio::FCheckedAudioBuffer::GetBuffer() const
```

Границы Ctags · строки 66–70

```
68 Вызывает DoCheck(Buffer)
69 Возвращает Buffer
```

<a id="sym-1550713"></a>

## Audio::FCheckedAudioBuffer::Append

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 72 · function

```
void Audio::FCheckedAudioBuffer::Append(const FCheckedAudioBuffer & InBuffer)
```

AST · строки 72–77

```
74 Вызывает DoCheck(InBuffer )
75 Вызывает DoCheck(Buffer)
76 Вызывает Buffer.Append(InBuffer.GetBuffer())
```

<a id="sym-1550714"></a>

## Audio::FCheckedAudioBuffer::Append

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 79 · function

```
void Audio::FCheckedAudioBuffer::Append(TArrayView<const float> InView)
```

AST · строки 79–84

```
81 Вызывает DoCheck(InView)
82 Вызывает DoCheck(Buffer)
83 Вызывает Buffer.Append(InView)
```

<a id="sym-1550715"></a>

## Audio::FCheckedAudioBuffer::Append

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 86 · function

```
void Audio::FCheckedAudioBuffer::Append(const FAlignedFloatBuffer & InBuffer)
```

AST · строки 86–91

```
88 Вызывает DoCheck(InBuffer)
89 Вызывает DoCheck(Buffer)
90 Вызывает Buffer.Append(InBuffer)
```

<a id="sym-1550716"></a>

## Audio::FCheckedAudioBuffer::DoCheck

Source/Runtime/SignalProcessing/Private/CheckedAudioBuffer.cpp, строка 93 · function

```
void Audio::FCheckedAudioBuffer::DoCheck(TArrayView<const float> InBuffer) const
```

AST · строки 93–134

```
95 Ветка препроцессора — #if WITH_AUDIO_BUFFER_CHECKS
97   Если (!bFailedChecks && CheckFlags != ECheckBufferFlags::None)
99     Записывает в bFailedChecks значение CheckBuffer(InBuffer, CheckFlags, FailedFlags)
100     Если (bFailedChecks)
102       Выбор ветви — switch (Behavior)
105         Ветка ECheckBehavior::Ensure
107           Вызывает ensureMsgf(false, TEXT("Buffer Check Ensure. CheckFlags='%s', Failed='%s', Buffer=%s"), *ToDelimitedString(CheckFlags), *ToDelimitedString(FailedFlags), *DescriptiveName)
109           Выходит из ближайшего цикла или switch — break;
111         Ветка ECheckBehavior::Log
113           Вызывает UE_LOGF(LogInit, Warning, "Buffer Check Failed. CheckFlags='%ls', Failed='%ls', Buffer=%ls", *ToDelimitedString(CheckFlags), *ToDelimitedString(FailedFlags), *DescriptiveName)
115           Выходит из ближайшего цикла или switch — break;
117         Ветка ECheckBehavior::Break
119           Вызывает UE_LOGF(LogInit, Warning, "Buffer Check Failed. CheckFlags='%ls', Failed='%ls', Buffer=%ls", *ToDelimitedString(CheckFlags), *ToDelimitedString(FailedFlags), *DescriptiveName)
122           Вызывает UE_DEBUG_BREAK_AND_PROMPT_FOR_REMOTE()
123           Выходит из ближайшего цикла или switch — break;
125         Ветка ECheckBehavior::Nothing
126         Ветка default
128           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550717"></a>

## Audio::FChorus::FChorus

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 7 · function

```
Audio::FChorus::FChorus()
```

AST · строки 7–18

```
8 Инициализирует — : MinDelayMsec(5.0f) , MaxDelayMsec(50.0f) , DelayRangeMsec(MaxDelayMsec - MinDelayMsec) , Spread(0.0f) , MaxFrequencySpread(10.0f) , WetLevel(0.5f) , DryLevel(0.5f) , NumChannels(0)
17 Вызывает FMemory::Memzero(Feedback, sizeof(float)*EChorusDelays::NumDelayTypes)
```

<a id="sym-1550718"></a>

## Audio::FChorus::~FChorus

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 20 · function

```
Audio::FChorus::~FChorus()
```

AST · строки 20–22

```
21 Пустое тело функции.
```

<a id="sym-1550719"></a>

## Audio::FChorus::Init

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 24 · function

```
void Audio::FChorus::Init(const float InSampleRate,const int32 InNumChannels,const float InBufferLengthSec,const int32 InControlSamplePeriod)
```

AST · строки 24–39

```
26 Записывает в NumChannels значение InNumChannels
28 Цикл — for (int32 i = 0; i < EChorusDelays::NumDelayTypes; ++i)
30   Вызывает Delays[i].Init(InSampleRate, InBufferLengthSec)
31   Вызывает Depth[i].Init(InSampleRate)
32   Вызывает Depth[i].SetValue(0.5f)
34   Вызывает LFOs[i].Init(InSampleRate)
35   Вызывает LFOs[i].SetType(ELFO::Triangle)
36   Вызывает LFOs[i].Update()
37   Вызывает LFOs[i].Start()
```

<a id="sym-1550720"></a>

## Audio::FChorus::SetDepth

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 41 · function

```
void Audio::FChorus::SetDepth(const EChorusDelays::Type InType,const float InDepth)
```

AST · строки 41–44

```
43 Вызывает Depth[InType].SetValue(FMath::Clamp(InDepth, 0.0f, 1.0f), 20.0f)
```

<a id="sym-1550721"></a>

## Audio::FChorus::SetFrequency

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 46 · function

```
void Audio::FChorus::SetFrequency(const EChorusDelays::Type InType,const float InFrequency)
```

AST · строки 46–50

```
48 Вызывает LFOs[InType].SetFrequency(InFrequency)
49 Вызывает LFOs[InType].Update()
```

<a id="sym-1550722"></a>

## Audio::FChorus::SetFeedback

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 52 · function

```
void Audio::FChorus::SetFeedback(const EChorusDelays::Type InType,const float InFeedback)
```

AST · строки 52–55

```
54 Записывает в Feedback[InType] значение FMath::Clamp(InFeedback, 0.0f, 1.0f)
```

<a id="sym-1550723"></a>

## Audio::FChorus::SetWetLevel

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 57 · function

```
void Audio::FChorus::SetWetLevel(const float InWetLevel)
```

Выполняет присваивание WetLevel из InWetLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 57–60

```
59 Записывает в WetLevel значение InWetLevel
```

<a id="sym-1550724"></a>

## Audio::FChorus::SetDryLevel

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 62 · function

```
void Audio::FChorus::SetDryLevel(const float InDryLevel)
```

Выполняет присваивание DryLevel из InDryLevel. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в DryLevel значение InDryLevel
```

<a id="sym-1550725"></a>

## Audio::FChorus::SetSpread

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 67 · function

```
void Audio::FChorus::SetSpread(const float InSpread)
```

AST · строки 67–76

```
69 Записывает в Spread значение FMath::Clamp(InSpread, 0.0f, 1.0f)
71 Вызывает LFOs[EChorusDelays::Left].SetFrequencyMod(-Spread * MaxFrequencySpread)
72 Вызывает LFOs[EChorusDelays::Right].SetFrequencyMod(Spread * MaxFrequencySpread)
74 Вызывает LFOs[EChorusDelays::Left].Update()
75 Вызывает LFOs[EChorusDelays::Right].Update()
```

<a id="sym-1550726"></a>

## Audio::FChorus::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 78 · function

```
void Audio::FChorus::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 78–147

```
80 Объявляет — float LFONormalPhaseOut = 0.0f;
81 Объявляет — float LFOQuadPhaseOut = 0.0f;
82 Объявляет — float LFOQuadPhaseOut2 = 0.0f;
84 Цикл — for (int32 i = 0; i < EChorusDelays::NumDelayTypes; ++i)
86   Записывает в LFONormalPhaseOut значение LFOs[i].Generate(&LFOQuadPhaseOut)
87   Записывает в LFONormalPhaseOut значение Audio::GetUnipolar(LFONormalPhaseOut)
89   Записывает в LFOQuadPhaseOut2 значение Audio::GetUnipolar(-LFOQuadPhaseOut)
90   Записывает в LFOQuadPhaseOut значение Audio::GetUnipolar(LFOQuadPhaseOut)
92   Объявляет — float DepthValue = Depth[i].GetNextValue();
94   Если (i == EChorusDelays::Left)
96     Объявляет — float Phase = LFOQuadPhaseOut - Spread;
97     Объявляет — const float NewDelay = LFOQuadPhaseOut * DepthValue * DelayRangeMsec + MinDelayMsec;
98     Вызывает Delays[i].SetDelayMsec(NewDelay)
100   Иначе
100     Если (i == EChorusDelays::Center)
102       Объявляет — const float NewDelay = LFONormalPhaseOut * DepthValue * DelayRangeMsec + MinDelayMsec;
103       Вызывает Delays[i].SetDelayMsec(NewDelay)
105     Иначе
107       Объявляет — const float NewDelay = LFOQuadPhaseOut2 * DepthValue * DelayRangeMsec + MinDelayMsec;
108       Вызывает Delays[i].SetDelayMsec(NewDelay)
112 Объявляет — float DelayInputs[EChorusDelays::NumDelayTypes];
114 Если (NumChannels == 2)
116   Записывает в DelayInputs[EChorusDelays::Left] значение InFrame[0]
117   Записывает в DelayInputs[EChorusDelays::Center] значение 0.5f * InFrame[0] + 0.5f * InFrame[1]
118   Записывает в DelayInputs[EChorusDelays::Right] значение InFrame[1]
120 Иначе
122   Записывает в DelayInputs[EChorusDelays::Left] значение InFrame[0]
123   Записывает в DelayInputs[EChorusDelays::Center] значение InFrame[0]
124   Записывает в DelayInputs[EChorusDelays::Right] значение InFrame[0]
127 Объявляет — float DelayOutputs[EChorusDelays::NumDelayTypes];
129 Цикл — for (int32 i = 0; i < EChorusDelays::NumDelayTypes; ++i)
131   Записывает в DelayOutputs[i] значение Delays[i].Read()
133   Вызывает Delays[i].WriteDelayAndInc(DelayInputs[i] + DelayOutputs[i] * Feedback[i])
136 Если (NumChannels == 2)
138   Записывает в OutFrame[0] значение InFrame[0] * DryLevel + WetLevel * (DelayOutputs[EChorusDelays::Left] + 0.5f * DelayOutputs[EChorusDelays::Center])
139   Записывает в OutFrame[1] значение InFrame[1] * DryLevel + WetLevel * (DelayOutputs[EChorusDelays::Right] + 0.5f * DelayOutputs[EChorusDelays::Center])
141 Иначе
143   Записывает в OutFrame[0] значение InFrame[0] * DryLevel + WetLevel * (DelayOutputs[EChorusDelays::Left] + 0.5f * DelayOutputs[EChorusDelays::Center])
144   Обновляет OutFrame[0] операцией += с InFrame[0] * DryLevel + WetLevel * (DelayOutputs[EChorusDelays::Right] + 0.5f * DelayOutputs[EChorusDelays::Center])
145   Обновляет OutFrame[0] операцией *= с 0.5f
```

<a id="sym-1550727"></a>

## Audio::FChorus::ProcessAudio

Source/Runtime/SignalProcessing/Private/Chorus.cpp, строка 149 · function

```
void Audio::FChorus::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 149–155

```
151 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
153   Вызывает ProcessAudioFrame(&InBuffer[SampleIndex], &OutBuffer[SampleIndex])
```

<a id="sym-1550728"></a>

## Audio::PseudoConstantQIntrinsics::FillArrayWithTruncatedGaussian

Source/Runtime/SignalProcessing/Private/ConstantQ.cpp, строка 11 · function

```
void Audio::PseudoConstantQIntrinsics::FillArrayWithTruncatedGaussian(const float InCenterFreq,const float InBandWidth,const int32 InFFTSize,const float InSampleRate,FAlignedFloatBuffer & OutOffsetArray,int32 & OutOffsetIndex)
```

AST · строки 11–54

```
13 Вызывает check(InBandWidth > 0.f)
14 Вызывает check(InFFTSize > 0)
15 Вызывает check(InCenterFreq >= 0.f)
16 Вызывает check(InSampleRate > 0.f)
20 Объявляет — const float SignificantHalfBandWidth = InBandWidth * FMath::Sqrt(-2.f * FMath::Loge(SMALL_NUMBER));
21 Объявляет — const float LowestSignificantFreq = FMath::Clamp(InCenterFreq - SignificantHalfBandWidth, 0.f, InSampleRate / 2.f);
22 Объявляет — const float HighestSignificantFreq = FMath::Clamp(InCenterFreq + SignificantHalfBandWidth, 0.f, InSampleRate / 2.f);
23 Объявляет — int32 LowestSignificantIndex = FMath::CeilToInt(InFFTSize * LowestSignificantFreq / InSampleRate);
24 Объявляет — int32 HighestSignificantIndex = FMath::FloorToInt(InFFTSize * HighestSignificantFreq / InSampleRate);
25 Объявляет — int32 Num = HighestSignificantIndex - LowestSignificantIndex + 1;
27 Если (Num < 1)
29   Записывает в Num значение 1
33 Записывает в OutOffsetIndex значение LowestSignificantIndex
34 Вызывает OutOffsetArray.Reset(Num)
35 Вызывает OutOffsetArray.AddUninitialized(Num)
38 Объявляет — const float BandWidthSquared = InBandWidth * InBandWidth;
39 Цикл — for (int32 i = 0; i < Num; i++)
41   Объявляет — float FFTBinHz = static_cast<float>(i + LowestSignificantIndex) * InSampleRate / InFFTSize;
42   Объявляет — float DeltaHz = FFTBinHz - InCenterFreq;
43   Записывает в OutOffsetArray[i] значение FMath::Exp(-0.5 * (DeltaHz * DeltaHz) / BandWidthSquared)
47 Цикл — for (int32 i = 0; i < OutOffsetArray.Num(); i++)
49   Если (!FMath::IsFinite(OutOffsetArray[i]))
51     Записывает в OutOffsetArray[i] значение 0.f
```

<a id="sym-1550729"></a>

## Audio::FPseudoConstantQ::GetConstantQCenterFrequency

Source/Runtime/SignalProcessing/Private/ConstantQ.cpp, строка 58 · function

```
float Audio::FPseudoConstantQ::GetConstantQCenterFrequency(const int32 InBandIndex,const float InBaseFrequency,const float InBandsPerOctave)
```

AST · строки 58–62

```
60 Вызывает check(InBandsPerOctave > 0.f)
61 Возвращает InBaseFrequency * FMath::Pow(2.f, static_cast<float>(InBandIndex) / InBandsPerOctave)
```

<a id="sym-1550730"></a>

## Audio::FPseudoConstantQ::GetConstantQBandWidth

Source/Runtime/SignalProcessing/Private/ConstantQ.cpp, строка 64 · function

```
float Audio::FPseudoConstantQ::GetConstantQBandWidth(const float InBandCenter,const float InBandsPerOctave,const float InBandWidthStretch)
```

AST · строки 64–68

```
66 Вызывает check(InBandsPerOctave > 0.f)
67 Возвращает InBandWidthStretch * InBandCenter * (FMath::Pow(2.f, 1.f / InBandsPerOctave) - 1.f)
```

<a id="sym-1550731"></a>

## Audio::FPseudoConstantQ::FillArrayWithConstantQBand

Source/Runtime/SignalProcessing/Private/ConstantQ.cpp, строка 71 · function

```
void Audio::FPseudoConstantQ::FillArrayWithConstantQBand(const FPseudoConstantQBandSettings & InSettings,FAlignedFloatBuffer & OutOffsetArray,int32 & OutOffsetIndex)
```

AST · строки 71–157

```
73 Вызывает check(InSettings.SampleRate > 0.f)
74 Вызывает check(InSettings.FFTSize > 0)
76 Объявляет — const int32 NumUsefulFFTBins = (InSettings.FFTSize / 2) + 1;
79 Записывает в OutOffsetIndex значение 0
80 Объявляет — float BandWidth = FMath::Max(SMALL_NUMBER, InSettings.BandWidth);
81 Вызывает PseudoConstantQIntrinsics::FillArrayWithTruncatedGaussian(InSettings.CenterFreq, BandWidth, InSettings.FFTSize, InSettings.SampleRate, OutOffsetArray, OutOffsetIndex)
84 Объявляет — float DigitalBandWidth = FMath::Max(1.f / static_cast<float>(InSettings.FFTSize), BandWidth / InSettings.SampleRate);
87 Если (OutOffsetArray.Num() > 0)
89   Объявляет — float GaussianSum = 0.f;
90   Вызывает Audio::ArraySum(OutOffsetArray, GaussianSum)
92   Если (GaussianSum < 0.95f)
98     Вызывает FMemory::Memset(OutOffsetArray.GetData(), 0, OutOffsetArray.Num() * sizeof(float))
99     Объявляет — float Position = (InSettings.FFTSize * InSettings.CenterFreq / InSettings.SampleRate) - static_cast<float>(OutOffsetIndex);
100     Объявляет — int32 LowerIndex = FMath::FloorToInt(Position);
101     Объявляет — int32 UpperIndex = LowerIndex + 1;
103     Если ((LowerIndex >= 0) && (UpperIndex < OutOffsetArray.Num()))
105       Записывает в OutOffsetArray[LowerIndex] значение 1.f - (Position - static_cast<float>(LowerIndex))
106       Записывает в OutOffsetArray[UpperIndex] значение 1.f - OutOffsetArray[LowerIndex]
109       Записывает в DigitalBandWidth значение 1.f / static_cast<float>(InSettings.FFTSize)
111     Иначе
111       Если ((LowerIndex >= 0) && (LowerIndex < OutOffsetArray.Num()))
113         Записывает в OutOffsetArray[LowerIndex] значение 1.f
114         Записывает в DigitalBandWidth значение 1.f / static_cast<float>(InSettings.FFTSize)
116       Иначе
116         Если ((UpperIndex >= 0) && (UpperIndex < OutOffsetArray.Num()))
118           Записывает в OutOffsetArray[UpperIndex] значение 1.f
119           Записывает в DigitalBandWidth значение 1.f / static_cast<float>(InSettings.FFTSize)
125 Объявляет — float NormDenom = 1.f;
126 Выбор ветви — switch (InSettings.Normalization)
128   Ветка EPseudoConstantQNormalization::EqualAmplitude
129     Записывает в NormDenom значение 1.f
130     Выходит из ближайшего цикла или switch — break;
132   Ветка EPseudoConstantQNormalization::EqualEuclideanNorm
133     Записывает в NormDenom значение FMath::Sqrt(DigitalBandWidth * InSettings.FFTSize * FMath::Sqrt(PI * 2.f))
134     Выходит из ближайшего цикла или switch — break;
136   Ветка EPseudoConstantQNormalization::EqualEnergy
137   Ветка default
138     Записывает в NormDenom значение DigitalBandWidth * InSettings.FFTSize * FMath::Sqrt(PI * 2.f)
139     Выходит из ближайшего цикла или switch — break;
142 Если ((NormDenom > 0.f) && (NormDenom != 1.f))
144   Вызывает ArrayMultiplyByConstantInPlace(OutOffsetArray, 1.f / NormDenom)
148 Если (OutOffsetIndex >= NumUsefulFFTBins)
150   Записывает в OutOffsetIndex значение 0
151   Вызывает OutOffsetArray.Empty()
153 Иначе
153   Если ((OutOffsetIndex + OutOffsetArray.Num()) > NumUsefulFFTBins)
155     Вызывает OutOffsetArray.SetNum(NumUsefulFFTBins - OutOffsetIndex)
```

<a id="sym-1550732"></a>

## Audio::NewPseudoConstantQKernelTransform

Source/Runtime/SignalProcessing/Private/ConstantQ.cpp, строка 159 · function

```
TUniquePtr<FContiguousSparse2DKernelTransform> Audio::NewPseudoConstantQKernelTransform(const FPseudoConstantQKernelSettings & InSettings,const int32 InFFTSize,const float InSampleRate)
```

AST · строки 159–200

```
161 Вызывает check(InSampleRate > 0.f)
162 Вызывает check(InFFTSize > 0)
164 Объявляет — const int32 NumUsefulFFTBins = (InFFTSize / 2) + 1;
166 Объявляет — TUniquePtr<FContiguousSparse2DKernelTransform> Transform = MakeUnique<FContiguousSparse2DKernelTransform>(NumUsefulFFTBins, InSettings.NumBands);
168 Объявляет — FPseudoConstantQBandSettings BandSettings;
169 Записывает в BandSettings.FFTSize значение InFFTSize
170 Записывает в BandSettings.SampleRate значение InSampleRate
171 Записывает в BandSettings.Normalization значение InSettings.Normalization
173 Цикл — for (int32 CQTBandIndex = 0; CQTBandIndex < InSettings.NumBands; CQTBandIndex++)
176   Записывает в BandSettings.CenterFreq значение FPseudoConstantQ::GetConstantQCenterFrequency(CQTBandIndex, InSettings.KernelLowestCenterFreq, InSettings.NumBandsPerOctave)
177   Записывает в BandSettings.BandWidth значение FPseudoConstantQ::GetConstantQBandWidth(BandSettings.CenterFreq, InSettings.NumBandsPerOctave, InSettings.BandWidthStretch)
179   Если ((BandSettings.CenterFreq - BandSettings.BandWidth) > InSampleRate)
181     Переходит к следующей итерации — continue;
184   Если (BandSettings.CenterFreq > (2.f * InSampleRate))
186     Переходит к следующей итерации — continue;
190   Объявляет — FAlignedFloatBuffer OffsetBandWeights;
191   Объявляет — int32 OffsetBandWeightsIndex = 0;
193   Вызывает FPseudoConstantQ::FillArrayWithConstantQBand(BandSettings, OffsetBandWeights, OffsetBandWeightsIndex)
196   Вызывает Transform->SetRow(CQTBandIndex, OffsetBandWeightsIndex, OffsetBandWeights)
199 Возвращает Transform
```

<a id="sym-1550733"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::TConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 29 · function

```
Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::TConvertDeinterleave(const FConvertDeinterleaveParams & InParams)
```

AST · строки 29–46

```
31 Объявляет — using namespace Audio;
33 Вызывает check(InParams.NumInputChannels == NumInputChannels)
34 Вызывает check(InParams.NumOutputChannels == NumOutputChannels)
36 Объявляет — FChannelMapParams ChannelMapParams;
37 Записывает в ChannelMapParams.NumInputChannels значение NumInputChannels
38 Записывает в ChannelMapParams.NumOutputChannels значение NumOutputChannels
39 Записывает в ChannelMapParams.Order значение EChannelMapOrder::InputMajorOrder
40 Записывает в ChannelMapParams.MonoUpmixMethod значение InParams.MonoUpmixMethod
41 Записывает в ChannelMapParams.bIsCenterChannelOnly значение false
43 Объявляет — bool bSuccess = Create2DChannelMap(ChannelMapParams, ChannelGains);
44 Вызывает check(bSuccess)
45 Вызывает checkf(ChannelGains.Num() == (NumInputChannels * NumOutputChannels), TEXT("Expected channel array of %d elements. Actual num elements: %d"), (NumInputChannels * NumOutputChannels), ChannelGains.Num())
```

<a id="sym-1550734"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::~TConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 48 · prototype

```
Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::~TConvertDeinterleave()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550735"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::GetChannelGains

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 50 · function

```
const float * Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::GetChannelGains(int32 InOutputChannelIndex) const
```

AST · строки 50–53

```
52 Возвращает &ChannelGains.GetData()[InOutputChannelIndex * NumInputChannels]
```

<a id="sym-1550736"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::ProcessAudio

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 55 · function

```
void Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::ProcessAudio(TArrayView<const float> InSamples,const TArray<TArrayView<float>> & OutMultiChannelAudio) const
```

AST · строки 55–89

```
57 Вызывает checkf((InSamples.Num() % NumInputChannels) == 0, TEXT("Input sample buffer contains partial audio frame."))
58 Вызывает checkf((InSamples.Num() / NumInputChannels) == GetMultichannelBufferNumFrames(OutMultiChannelAudio), TEXT("Audio buffer frame count mismatch."))
59 Вызывает checkf(NumOutputChannels == OutMultiChannelAudio.Num(), TEXT("Output audio buffer not initialized to expected channel count."))
61 Объявляет — const int32 NumFrames = GetMultichannelBufferNumFrames(OutMultiChannelAudio);
62 Объявляет — const float* InSampleData = InSamples.GetData();
64 Объявляет — float* OutputChannelDataPtrs[NumOutputChannels];
65 Цикл — for (int32 OutChannelIndex = 0; OutChannelIndex < NumOutputChannels; OutChannelIndex++)
67   Записывает в OutputChannelDataPtrs[OutChannelIndex] значение OutMultiChannelAudio[OutChannelIndex].GetData()
70 Цикл — for (int32 Frame = 0; Frame < NumFrames; Frame++)
72   Объявляет — const float* InSampleFrameStart = &InSampleData[Frame * NumInputChannels];
73   Цикл — for (int32 OutChannelIndex = 0; OutChannelIndex < NumOutputChannels; OutChannelIndex++)
75     Объявляет — float Value = 0.f;
76     Объявляет — const float* Gains = GetChannelGains(OutChannelIndex);
80     Цикл — for (int32 InChannelIndex = 0; InChannelIndex < NumInputChannels; InChannelIndex++)
82       Обновляет Value операцией += с InSampleFrameStart[InChannelIndex] * Gains[InChannelIndex]
85     Записывает в *OutputChannelDataPtrs[OutChannelIndex] значение Value
86     Операция — OutputChannelDataPtrs[OutChannelIndex]++
```

<a id="sym-1550737"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::TConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 102 · function

```
Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::TConvertDeinterleave(const FConvertDeinterleaveParams & InParams)
```

AST · строки 102–119

```
104 Объявляет — using namespace Audio;
106 Вызывает check(InParams.NumInputChannels == 1)
107 Вызывает check(InParams.NumOutputChannels == NumOutputChannels)
109 Объявляет — FChannelMapParams ChannelMapParams;
110 Записывает в ChannelMapParams.NumInputChannels значение 1
111 Записывает в ChannelMapParams.NumOutputChannels значение NumOutputChannels
112 Записывает в ChannelMapParams.Order значение EChannelMapOrder::InputMajorOrder
113 Записывает в ChannelMapParams.MonoUpmixMethod значение InParams.MonoUpmixMethod
114 Записывает в ChannelMapParams.bIsCenterChannelOnly значение false
116 Объявляет — bool bSuccess = Create2DChannelMap(ChannelMapParams, ChannelGains);
117 Вызывает check(bSuccess)
118 Вызывает checkf(ChannelGains.Num() == NumOutputChannels, TEXT("Expected channel array of %d elements. Actual num elements: %d"), NumOutputChannels, ChannelGains.Num())
```

<a id="sym-1550738"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::~TConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 121 · prototype

```
Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::~TConvertDeinterleave()
```

Явное объявление · строки 121–121

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550739"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::ProcessAudio

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 123 · function

```
void Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::ProcessAudio(TArrayView<const float> InSamples,const TArray<TArrayView<float>> & OutMultiChannelAudio) const
```

AST · строки 123–149

```
125 Вызывает checkf(InSamples.Num() == GetMultichannelBufferNumFrames(OutMultiChannelAudio), TEXT("Audio buffer frame count mismatch."))
126 Вызывает checkf(NumOutputChannels == OutMultiChannelAudio.Num(), TEXT("Output audio buffer not initialized to expected channel count."))
128 Объявляет — const int32 NumFrames = GetMultichannelBufferNumFrames(OutMultiChannelAudio);
130 Цикл — for (int32 OutChannelIndex = 0; OutChannelIndex < NumOutputChannels; OutChannelIndex++)
132   Объявляет — const float Gain = ChannelGains[OutChannelIndex];
133   Если (Gain == 1.f)
136     Вызывает FMemory::Memcpy(OutMultiChannelAudio[OutChannelIndex].GetData(), InSamples.GetData(), NumFrames * sizeof(float))
138   Иначе
138     Если (Gain != 0.f)
141       Вызывает Audio::ArrayMultiplyByConstant(InSamples, ChannelGains[OutChannelIndex], OutMultiChannelAudio[OutChannelIndex])
143     Иначе
146       Вызывает FMemory::Memset(OutMultiChannelAudio[OutChannelIndex].GetData(), 0, NumFrames * sizeof(float))
```

<a id="sym-1550740"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::TConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 160 · function

```
Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::TConvertDeinterleave(const FConvertDeinterleaveParams & InParams)
```

AST · строки 160–164

```
162 Вызывает check(InParams.NumInputChannels == 1)
163 Вызывает check(InParams.NumOutputChannels == 1)
```

<a id="sym-1550741"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::~TConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 166 · prototype

```
Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::~TConvertDeinterleave()
```

Явное объявление · строки 166–166

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550742"></a>

## Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::ProcessAudio

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 167 · function

```
void Audio::ConvertDeinterleavePrivate::TConvertDeinterleave::ProcessAudio(TArrayView<const float> InSamples,const TArray<TArrayView<float>> & OutMultiChannelAudio) const
```

AST · строки 167–175

```
169 Вызывает checkf(InSamples.Num() == GetMultichannelBufferNumFrames(OutMultiChannelAudio), TEXT("Audio buffer frame count mismatch."))
170 Вызывает checkf(1 == OutMultiChannelAudio.Num(), TEXT("Output audio buffer not initialized to expected channel count."))
172 Объявляет — const int32 NumFrames = GetMultichannelBufferNumFrames(OutMultiChannelAudio);
173 Объявляет — const float* InSampleData = InSamples.GetData();
174 Вызывает FMemory::Memcpy(OutMultiChannelAudio[0].GetData(), InSampleData, NumFrames * sizeof(float))
```

<a id="sym-1550743"></a>

## Audio::ConvertDeinterleavePrivate::CreateConvertDeinterleave

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 179 · function

```
TUniquePtr<IConvertDeinterleave> Audio::ConvertDeinterleavePrivate::CreateConvertDeinterleave(const FConvertDeinterleaveParams & InParams)
```

AST · строки 179–220

```
185 Операция — static_assert(ChannelMapMaxNumChannels == 8);
188 Выбор ветви — switch (InParams.NumOutputChannels)
190   Ветка 1
191     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 1>>(InParams)
192     Выходит из ближайшего цикла или switch — break;
193   Ветка 2
194     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 2>>(InParams)
195     Выходит из ближайшего цикла или switch — break;
196   Ветка 3
197     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 3>>(InParams)
198     Выходит из ближайшего цикла или switch — break;
199   Ветка 4
200     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 4>>(InParams)
201     Выходит из ближайшего цикла или switch — break;
202   Ветка 5
203     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 5>>(InParams)
204     Выходит из ближайшего цикла или switch — break;
205   Ветка 6
206     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 6>>(InParams)
207     Выходит из ближайшего цикла или switch — break;
208   Ветка 7
209     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 7>>(InParams)
210     Выходит из ближайшего цикла или switch — break;
211   Ветка 8
212     Возвращает MakeUnique<TConvertDeinterleave<NumInputChannels, 8>>(InParams)
213     Выходит из ближайшего цикла или switch — break;
214   Ветка default
216     Вызывает checkf(false, TEXT("Unsupported output channel count: %d"), InParams.NumOutputChannels)
217     Возвращает TUniquePtr<IConvertDeinterleave>(nullptr)
```

<a id="sym-1550744"></a>

## Audio::IConvertDeinterleave::Create

Source/Runtime/SignalProcessing/Private/ConvertDeinterleave.cpp, строка 224 · function

```
TUniquePtr<IConvertDeinterleave> Audio::IConvertDeinterleave::Create(const FConvertDeinterleaveParams & InParams)
```

AST · строки 224–267

```
226 Объявляет — using namespace ConvertDeinterleavePrivate;
232 Операция — static_assert(ChannelMapMaxNumChannels == 8);
235 Выбор ветви — switch (InParams.NumInputChannels)
237   Ветка 1
238     Возвращает CreateConvertDeinterleave<1>(InParams)
240   Ветка 2
241     Возвращает CreateConvertDeinterleave<2>(InParams)
243   Ветка 3
244     Возвращает CreateConvertDeinterleave<3>(InParams)
246   Ветка 4
247     Возвращает CreateConvertDeinterleave<4>(InParams)
249   Ветка 5
250     Возвращает CreateConvertDeinterleave<5>(InParams)
252   Ветка 6
253     Возвращает CreateConvertDeinterleave<6>(InParams)
255   Ветка 7
256     Возвращает CreateConvertDeinterleave<7>(InParams)
258   Ветка 8
259     Возвращает CreateConvertDeinterleave<8>(InParams)
261   Ветка default
263     Вызывает checkf(false, TEXT("Unsupported input channel count: %d"), InParams.NumInputChannels)
264     Возвращает TUniquePtr<IConvertDeinterleave>(nullptr)
```

<a id="sym-1550745"></a>

## Audio::IConvolutionAlgorithmFactory::~IConvolutionAlgorithmFactory

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 11 · function

```
Audio::IConvolutionAlgorithmFactory::~IConvolutionAlgorithmFactory()
```

AST · строки 11–12

```
12 Пустое тело функции.
```

<a id="sym-1550746"></a>

## Audio::IConvolutionAlgorithmFactory::GetModularFeatureName

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 14 · function

```
const FName Audio::IConvolutionAlgorithmFactory::GetModularFeatureName()
```

AST · строки 14–18

```
16 Объявляет — static const FName ModularFeatureName = FName("AudioConvolutionAlgorithmFactory");
17 Возвращает ModularFeatureName
```

<a id="sym-1550747"></a>

## Audio::FConvolutionFactory::NewConvolutionAlgorithm

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 22 · function

```
TUniquePtr<IConvolutionAlgorithm> Audio::FConvolutionFactory::NewConvolutionAlgorithm(const FConvolutionSettings & InSettings,const FName & InAlgorithmFactoryName)
```

AST · строки 22–99

```
25 Вызывает IModularFeatures::Get().LockModularFeatureList()
26 Объявляет — TArray<IConvolutionAlgorithmFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IConvolutionAlgorithmFactory>(IConvolutionAlgorithmFactory::GetModularFeatureName());
27 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
30 Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IConvolutionAlgorithmFactory* Factory) { return (nullptr != Factory); })
35 Если (0 == Factories.Num())
37   Вызывает UE_LOGF(LogSignalProcessing, Warning, "No registered IConvolutionAlgorithmFactories exist.")
38   Возвращает TUniquePtr<IConvolutionAlgorithm>()
41 Если (AnyAlgorithmFactory != InAlgorithmFactoryName)
44   Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IConvolutionAlgorithmFactory* Factory) { return (InAlgorithmFactoryName == Factory->GetFactoryName()); })
49   Если (0 == Factories.Num())
51     Вызывает UE_LOGF(LogSignalProcessing, Warning, "No IConvolutionAlgorithmFactories named \"%ls\" found.", *InAlgorithmFactoryName.ToString())
52     Возвращает TUniquePtr<IConvolutionAlgorithm>()
56 Если (!InSettings.bEnableHardwareAcceleration)
59   Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IConvolutionAlgorithmFactory* Factory) { return !Factory->IsHardwareAccelerated(); })
66 Вызывает Factories.Sort([](const IConvolutionAlgorithmFactory& InFactoryA, const IConvolutionAlgorithmFactory& InFactoryB) { // If InFactoryA has hardware acceleration and InFactoryB does not, then InFactoryA goes earlier. if (InFactoryA.IsHardwareAccelerated() && !InFactoryB.IsHardwareAccelerated()) { return true; } // InFactoryA does not need to be placed before InFactoryB return false; })
80 Перебор — for (IConvolutionAlgorithmFactory* Factory : Factories)
82   Если (Factory->AreConvolutionSettingsSupported(InSettings))
84     Объявляет — TUniquePtr<IConvolutionAlgorithm> ConvolutionAlgorithm = Factory->NewConvolutionAlgorithm(InSettings);
86     Если (!ConvolutionAlgorithm.IsValid())
88       Вызывает UE_LOGF(LogSignalProcessing, Warning, "IConvolutionAlgorithmFactory failed to create IConvolutionAlgorithm despite supporting ConvolutionReverb Settings.")
90     Иначе
92       Возвращает ConvolutionAlgorithm
97 Вызывает UE_LOGF(LogSignalProcessing, Warning, "No IConvolutionAlgorithmFactories can create IConvolutionAlgorithm for given settings.")
98 Возвращает TUniquePtr<IConvolutionAlgorithm>()
```

<a id="sym-1550748"></a>

## Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40102

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 31 · function

```
Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40102(const IConvolutionAlgorithmFactory* Factory)
```

Лямбда AST · строки 31–33

```
30 Захват лямбды — [InAlgorithmFactoryName]
32 Возвращает (nullptr != Factory)
```

<a id="sym-1550749"></a>

## Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40202

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 45 · function

```
Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40202(const IConvolutionAlgorithmFactory* Factory)
```

Лямбда AST · строки 45–47

```
44 Захват лямбды — [InAlgorithmFactoryName]
46 Возвращает (InAlgorithmFactoryName == Factory->GetFactoryName())
```

<a id="sym-1550750"></a>

## Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40302

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 60 · function

```
Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40302(const IConvolutionAlgorithmFactory* Factory)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [InAlgorithmFactoryName]
61 Возвращает !Factory->IsHardwareAccelerated()
```

<a id="sym-1550751"></a>

## Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40402

Source/Runtime/SignalProcessing/Private/ConvolutionAlgorithm.cpp, строка 67 · function

```
Audio::FConvolutionFactory::NewConvolutionAlgorithm::__anon74cf17c40402(const IConvolutionAlgorithmFactory& InFactoryA, const IConvolutionAlgorithmFactory& InFactoryB)
```

Лямбда AST · строки 67–76

```
66 Захват лямбды — []
69 Если (InFactoryA.IsHardwareAccelerated() && !InFactoryB.IsHardwareAccelerated())
71   Возвращает true
75 Возвращает false
```

<a id="sym-1550752"></a>

## Audio::FDelay::FDelay

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 27 · function

```
Audio::FDelay::FDelay()
```

AST · строки 27–39

```
28 Инициализирует — : AudioBufferSize(0) , ReadIndex(0) , WriteIndex(0) , SampleRate(0) , DelayInSamples(0.0f) , MaxBufferLengthSamples(0) , EaseDelayMsec(0.0f, 0.0001f) , OutputAttenuation(1.0f) , OutputAttenuationDB(0.0f)
38 Вызывает Reset()
```

<a id="sym-1550753"></a>

## Audio::FDelay::~FDelay

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 41 · prototype

```
Audio::FDelay::~FDelay()
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1550754"></a>

## Audio::FDelay::Init

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 44 · function

```
void Audio::FDelay::Init(const float InSampleRate,const float InBufferLengthSec)
```

AST · строки 44–60

```
46 Записывает в SampleRate значение InSampleRate
49 Записывает в MaxBufferLengthSamples значение InBufferLengthSec * (float)InSampleRate + 1
51 Объявляет — float InitialBufferSizeSeconds = InBufferLengthSec;
53 Если (FDelayInitialAllocationSecondsCVar > 0.f)
55   Записывает в InitialBufferSizeSeconds значение FMath::Min(InBufferLengthSec, FDelayInitialAllocationSecondsCVar)
58 Записывает в AudioBufferSize значение (int32)(InitialBufferSizeSeconds * (float)InSampleRate) + 1
59 Вызывает Reset()
```

<a id="sym-1550755"></a>

## Audio::FDelay::Reset

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 63 · function

```
void Audio::FDelay::Reset()
```

AST · строки 63–72

```
65 Вызывает AudioBuffer.Reset(AudioBufferSize)
66 Вызывает AudioBuffer.AddZeroed(AudioBufferSize)
68 Записывает в WriteIndex значение 0
69 Записывает в ReadIndex значение 0
71 Вызывает Update(true)
```

<a id="sym-1550756"></a>

## Audio::FDelay::ResetWithFade

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 74 · function

```
void Audio::FDelay::ResetWithFade()
```

AST · строки 74–165

```
76 Объявляет — const int32 NumSamplesToFade = FMath::Min(DelayResetFadeLengthSamplesCVar, static_cast<int32>(DelayInSamples - 1));
78 Если (DelayResetFadeLengthSamplesCVar == 0 || NumSamplesToFade < 2)
80   Вызывает Reset()
81   Завершает вызов без значения
84 Объявляет — const bool bIsReadRegionSplit = WriteIndex < ReadIndex;
89 Записывает в InputFadeGainStep значение 1.f / static_cast<float>(NumSamplesToFade)
90 Записывает в InputAttenuation значение -1.0f - InputFadeGainStep
94 Если (!bIsReadRegionSplit)
96   Объявляет — const int32 NumSamplesToZero = WriteIndex - ReadIndex - NumSamplesToFade;
98   Объявляет — const TArrayView<float> FadeRegion(AudioBuffer.GetData() + ReadIndex, NumSamplesToFade);
99   Объявляет — const TArrayView<float> ZeroRegion(AudioBuffer.GetData() + ReadIndex + NumSamplesToFade, NumSamplesToZero);
101   Вызывает ArrayFade(FadeRegion, 1.0f, 0.0f)
102   Вызывает FMemory::Memzero(ZeroRegion.GetData(), ZeroRegion.NumBytes())
104   Завершает вызов без значения
108 Объявляет — const int32 NumSamplesToZero = (AudioBufferSize - ReadIndex) + WriteIndex - NumSamplesToFade;
109 Объявляет — const int32 ReadRegion1Num = AudioBufferSize - ReadIndex;
110 Объявляет — const int32 ReadRegion2Num = WriteIndex;
121 Если (NumSamplesToFade < ReadRegion1Num)
123   Объявляет — const int32 ZeroRegion1Size = NumSamplesToZero - ReadRegion2Num;
124   Объявляет — const int32 ZeroRegion2Size = NumSamplesToZero - ZeroRegion1Size;
126   Объявляет — const TArrayView<float> FadeRegion(AudioBuffer.GetData() + ReadIndex, NumSamplesToFade);
127   Объявляет — const TArrayView<float> ZeroRegion1(AudioBuffer.GetData() + ReadIndex + NumSamplesToFade, ZeroRegion1Size);
128   Объявляет — const TArrayView<float> ZeroRegion2(AudioBuffer.GetData(), ZeroRegion2Size);
130   Вызывает ArrayFade(FadeRegion, 1.0f, 0.0f)
131   Вызывает FMemory::Memzero(ZeroRegion1.GetData(), ZeroRegion1.NumBytes())
132   Вызывает FMemory::Memzero(ZeroRegion2.GetData(), ZeroRegion2.NumBytes())
134   Завершает вызов без значения
138 Если (NumSamplesToFade > ReadRegion1Num)
140   Объявляет — const int32 FadeRegion1Size = AudioBufferSize - ReadIndex;
141   Объявляет — const int32 FadeRegion2Size = NumSamplesToFade - FadeRegion1Size;
142   Объявляет — const int32 ZeroRegionSize = WriteIndex - FadeRegion2Size;
144   Объявляет — const TArrayView<float> FadeRegion1(AudioBuffer.GetData() + ReadIndex, FadeRegion1Size);
145   Объявляет — const TArrayView<float> FadeRegion2(AudioBuffer.GetData(), FadeRegion2Size);
146   Объявляет — const TArrayView<float> ZeroRegion(AudioBuffer.GetData() + FadeRegion2Size, ZeroRegionSize);
150   Объявляет — const float MidGain = FadeRegion2Size / static_cast<float>(NumSamplesToFade);
152   Вызывает ArrayFade(FadeRegion1, 1.0f, MidGain)
153   Вызывает ArrayFade(FadeRegion2, MidGain, 0.0f)
154   Вызывает FMemory::Memzero(ZeroRegion.GetData(), ZeroRegion.NumBytes())
156   Завершает вызов без значения
160 Объявляет — const TArrayView<float> FadeRegion(AudioBuffer.GetData() + ReadIndex, AudioBufferSize - ReadIndex);
161 Объявляет — const TArrayView<float> ZeroRegion(AudioBuffer.GetData(), WriteIndex);
163 Вызывает ArrayFade(FadeRegion, 1.0f, 0.0f)
164 Вызывает FMemory::Memzero(ZeroRegion.GetData(), ZeroRegion.NumBytes())
```

<a id="sym-1550757"></a>

## Audio::FDelay::SetDelayMsec

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 167 · function

```
void Audio::FDelay::SetDelayMsec(const float InDelayMsec)
```

AST · строки 167–174

```
170 Объявляет — const float NewDelayInSamples = InDelayMsec * SampleRate * 0.001f;
171 Записывает в DelayInSamples значение FMath::Min(NewDelayInSamples, MaxBufferLengthSamples - 1)
172 Вызывает ResizeIfNeeded(DelayInSamples)
173 Вызывает Update(true)
```

<a id="sym-1550758"></a>

## Audio::FDelay::SetDelaySamples

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 176 · function

```
void Audio::FDelay::SetDelaySamples(const float InDelaySamples)
```

AST · строки 176–181

```
178 Записывает в DelayInSamples значение FMath::Min(InDelaySamples, MaxBufferLengthSamples - 1)
179 Вызывает ResizeIfNeeded(DelayInSamples)
180 Вызывает Update(true)
```

<a id="sym-1550759"></a>

## Audio::FDelay::SetEasedDelayMsec

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 183 · function

```
void Audio::FDelay::SetEasedDelayMsec(const float InDelayMsec,const bool bIsInit)
```

AST · строки 183–203

```
185 Объявляет — const float DesiredDelayInSamples = InDelayMsec * SampleRate * 0.001f;
186 Объявляет — const float TargetDelayInSamples = FMath::Min(DesiredDelayInSamples, MaxBufferLengthSamples - 1);
188 Если (FMath::IsNearlyEqual(TargetDelayInSamples, DesiredDelayInSamples))
190   Вызывает SetDelaySamples(TargetDelayInSamples)
191   Завершает вызов без значения
194 Вызывает ResizeIfNeeded(TargetDelayInSamples)
196 Вызывает EaseDelayMsec.SetValue(InDelayMsec, bIsInit)
197 Если (bIsInit)
199   Объявляет — const float NewDelayInSamples = InDelayMsec * SampleRate * 0.001f;
200   Записывает в DelayInSamples значение TargetDelayInSamples
202 Вызывает Update(bIsInit)
```

<a id="sym-1550760"></a>

## Audio::FDelay::SetEaseFactor

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 205 · function

```
void Audio::FDelay::SetEaseFactor(const float InEaseFactor)
```

Передаёт управление EaseDelayMsec.SetEaseFactor с аргументами InEaseFactor. Сам вызов записан как отдельная инструкция.

AST · строки 205–208

```
207 Вызывает EaseDelayMsec.SetEaseFactor(InEaseFactor)
```

<a id="sym-1550761"></a>

## Audio::FDelay::SetOutputAttenuationDB

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 210 · function

```
void Audio::FDelay::SetOutputAttenuationDB(const float InDelayAttenDB)
```

AST · строки 210–216

```
212 Записывает в OutputAttenuationDB значение InDelayAttenDB
215 Записывает в OutputAttenuation значение FMath::Pow(10.0f, OutputAttenuationDB / 20.0f)
```

<a id="sym-1550762"></a>

## Audio::FDelay::Read

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 218 · function

```
float Audio::FDelay::Read() const
```

AST · строки 218–237

```
221 Объявляет — const float Yn = AudioBuffer[ReadIndex];
224 Объявляет — int32 ReadIndexPrev = ReadIndex - 1;
225 Если (ReadIndexPrev < 0)
227   Записывает в ReadIndexPrev значение AudioBufferSize - 1
231 Объявляет — const float YnPrev = AudioBuffer[ReadIndexPrev];
234 Объявляет — const float Fraction = DelayInSamples - (int32)DelayInSamples;
236 Возвращает FMath::Lerp(Yn, YnPrev, Fraction)
```

<a id="sym-1550763"></a>

## Audio::FDelay::ReadDelayAt

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 239 · function

```
float Audio::FDelay::ReadDelayAt(const float InReadMsec) const
```

AST · строки 239–268

```
241 Объявляет — const float ReadAtDelayInSamples = InReadMsec*((float)SampleRate) / 1000.0f;
244 Объявляет — int32 ReadAtReadIndex = WriteIndex - (int32)ReadAtDelayInSamples;
246 Если (ReadAtReadIndex < 0)
248   Обновляет ReadAtReadIndex операцией += с AudioBufferSize
252 Объявляет — float Yn = AudioBuffer[ReadAtReadIndex];
255 Объявляет — int32 ReadAtReadIndexPrev = ReadAtReadIndex - 1;
256 Если (ReadAtReadIndexPrev < 0)
258   Записывает в ReadAtReadIndexPrev значение AudioBufferSize - 1
262 Объявляет — const float YnPrev = AudioBuffer[ReadAtReadIndexPrev];
265 Объявляет — float Fraction = ReadAtDelayInSamples - (int32)ReadAtDelayInSamples;
267 Возвращает FMath::Lerp(Yn, YnPrev, Fraction)
```

<a id="sym-1550764"></a>

## Audio::FDelay::WriteToBuffer

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 270 · function

```
void Audio::FDelay::WriteToBuffer(const float InInput)
```

AST · строки 270–274

```
272 Записывает в InputAttenuation значение FMath::Min(InputAttenuation + InputFadeGainStep, 1.f)
273 Записывает в AudioBuffer[WriteIndex] значение InInput * FMath::Max(InputAttenuation, 0.f)
```

<a id="sym-1550765"></a>

## Audio::FDelay::AdvanceIndices

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 276 · function

```
void Audio::FDelay::AdvanceIndices()
```

AST · строки 276–287

```
278 Если (++WriteIndex >= AudioBufferSize)
280   Записывает в WriteIndex значение 0
283 Если (++ReadIndex >= AudioBufferSize)
285   Записывает в ReadIndex значение 0
```

<a id="sym-1550766"></a>

## Audio::FDelay::WriteDelayAndInc

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 289 · function

```
void Audio::FDelay::WriteDelayAndInc(const float InDelayInput)
```

AST · строки 289–293

```
291 Вызывает WriteToBuffer(InDelayInput)
292 Вызывает AdvanceIndices()
```

<a id="sym-1550767"></a>

## Audio::FDelay::ProcessAudioSample

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 295 · function

```
float Audio::FDelay::ProcessAudioSample(const float InAudio)
```

AST · строки 295–302

```
297 Вызывает Update()
298 Вызывает WriteToBuffer(InAudio)
299 Объявляет — const float Yn = Read();
300 Вызывает AdvanceIndices()
301 Возвращает OutputAttenuation * Yn
```

<a id="sym-1550768"></a>

## Audio::FDelay::ProcessAudioBuffer

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 304 · function

```
void Audio::FDelay::ProcessAudioBuffer(const float * InAudio,int32 InNumSamples,float * OutAudio)
```

AST · строки 304–313

```
306 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
308   Вызывает Update()
309   Вызывает WriteToBuffer(InAudio[SampleIndex])
310   Записывает в OutAudio[SampleIndex] значение OutputAttenuation * Read()
311   Вызывает AdvanceIndices()
```

<a id="sym-1550769"></a>

## Audio::FDelay::Update

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 315 · function

```
void Audio::FDelay::Update(bool bForce)
```

AST · строки 315–337

```
317 Если (!EaseDelayMsec.IsDone() || bForce)
321   Если (!EaseDelayMsec.IsDone())
323     Записывает в DelayInSamples значение EaseDelayMsec.GetNextValue() * SampleRate * 0.001f
326   Записывает в DelayInSamples значение FMath::Clamp(DelayInSamples, 0.0f, (float)(MaxBufferLengthSamples - 1))
329   Записывает в ReadIndex значение WriteIndex - (int32)DelayInSamples
332   Если (ReadIndex < 0)
334     Обновляет ReadIndex операцией += с AudioBufferSize
```

<a id="sym-1550770"></a>

## Audio::FDelay::ResizeIfNeeded

Source/Runtime/SignalProcessing/Private/Delay.cpp, строка 339 · function

```
void Audio::FDelay::ResizeIfNeeded(const int32 InNewNumSamples)
```

AST · строки 339–372

```
342 Вызывает ensure(InNewNumSamples <= MaxBufferLengthSamples)
345 Если (InNewNumSamples <= AudioBufferSize)
347   Завершает вызов без значения
351 Объявляет — const int32 OldBufferSize = AudioBufferSize;
352 Записывает в AudioBufferSize значение FMath::Min(AudioBufferSize * 2, MaxBufferLengthSamples)
353 Вызывает AudioBuffer.SetNumUninitialized(AudioBufferSize)
356 Если (ReadIndex < WriteIndex)
360   Завершает вызов без значения
368 Объявляет — const int32 SamplesToCopy = OldBufferSize - WriteIndex;
369 Объявляет — const int32 OldReadIndex = ReadIndex;
370 Записывает в ReadIndex значение AudioBufferSize - SamplesToCopy
371 Вызывает FMemory::Memmove(&AudioBuffer[WriteIndex], &AudioBuffer[AudioBufferSize - OldBufferSize], SamplesToCopy * sizeof(float))
```

<a id="sym-1550771"></a>

## Audio::FDelayStereo::FDelayStereo

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 7 · function

```
Audio::FDelayStereo::FDelayStereo()
```

AST · строки 7–9

```
8 Пустое тело функции.
```

<a id="sym-1550772"></a>

## Audio::FDelayStereo::~FDelayStereo

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 11 · function

```
Audio::FDelayStereo::~FDelayStereo()
```

AST · строки 11–13

```
12 Пустое тело функции.
```

<a id="sym-1550773"></a>

## Audio::FDelayStereo::SetMode

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 15 · function

```
void Audio::FDelayStereo::SetMode(const EStereoDelayMode::Type InMode)
```

Выполняет присваивание DelayMode из InMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 15–18

```
17 Записывает в DelayMode значение InMode
```

<a id="sym-1550774"></a>

## Audio::FDelayStereo::SetDelayTimeMsec

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 20 · function

```
void Audio::FDelayStereo::SetDelayTimeMsec(const float InDelayTimeMsec)
```

AST · строки 20–24

```
22 Записывает в DelayTimeMsec значение InDelayTimeMsec
23 Вызывает UpdateDelays()
```

<a id="sym-1550775"></a>

## Audio::FDelayStereo::SetFeedback

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 26 · function

```
void Audio::FDelayStereo::SetFeedback(const float InFeedback)
```

AST · строки 26–29

```
28 Записывает в Feedback значение FMath::Clamp(InFeedback, 0.0f, 1.0f)
```

<a id="sym-1550776"></a>

## Audio::FDelayStereo::SetDelayRatio

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 31 · function

```
void Audio::FDelayStereo::SetDelayRatio(const float InDelayRatio)
```

AST · строки 31–35

```
33 Записывает в DelayRatio значение FMath::Clamp(InDelayRatio, -1.0f, 1.0f)
34 Вызывает UpdateDelays()
```

<a id="sym-1550777"></a>

## Audio::FDelayStereo::SetWetLevel

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 37 · function

```
void Audio::FDelayStereo::SetWetLevel(const float InWetLevel)
```

AST · строки 37–40

```
39 Записывает в WetLevel значение FMath::Clamp(InWetLevel, 0.0f, 1.0f)
39 Операция — ;
```

<a id="sym-1550778"></a>

## Audio::FDelayStereo::SetDryLevel

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 42 · function

```
void Audio::FDelayStereo::SetDryLevel(const float InDryLevel)
```

AST · строки 42–45

```
44 Записывает в DryLevel значение FMath::Clamp(InDryLevel, 0.0f, 1.0f)
44 Операция — ;
```

<a id="sym-1550779"></a>

## Audio::FDelayStereo::SetFilterEnabled

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 47 · function

```
void Audio::FDelayStereo::SetFilterEnabled(bool bInEnabled)
```

Выполняет присваивание bIsFilterEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 47–50

```
49 Записывает в bIsFilterEnabled значение bInEnabled
```

<a id="sym-1550780"></a>

## Audio::FDelayStereo::SetFilterSettings

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 52 · function

```
void Audio::FDelayStereo::SetFilterSettings(EBiquadFilter::Type InFilterType,const float InCutoffFrequency,const float InQ)
```

AST · строки 52–61

```
54 Записывает в FilterFreq значение InCutoffFrequency
55 Записывает в FilterQ значение InQ
57 Перебор — for (FBiquadFilter& Filter : BiquadFilters)
59   Вызывает Filter.SetParams(InFilterType, InCutoffFrequency, GetBandwidthFromQ(FilterQ), 0.0f)
```

<a id="sym-1550781"></a>

## Audio::FDelayStereo::Init

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 63 · function

```
void Audio::FDelayStereo::Init(const float InSampleRate,int32 InNumChannels,const float InDelayLengthSec)
```

AST · строки 63–78

```
65 Записывает в NumChannels значение InNumChannels
68 Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
70   Объявляет — int32 Index = Delays.Add(FDelay());
71   Вызывает Delays[Index].Init(InSampleRate, 2.0f * InDelayLengthSec)
73   Записывает в Index значение BiquadFilters.Add(FBiquadFilter())
74   Вызывает BiquadFilters[Index].Init(InSampleRate, 1, FilterType, FilterFreq, GetBandwidthFromQ(FilterQ))
77 Вызывает Reset()
```

<a id="sym-1550782"></a>

## Audio::FDelayStereo::Reset

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 80 · function

```
void Audio::FDelayStereo::Reset()
```

AST · строки 80–87

```
82 Записывает в bIsInit значение true
83 Перебор — for (FDelay& Delay : Delays)
85   Вызывает Delay.Reset()
```

<a id="sym-1550783"></a>

## Audio::FDelayStereo::UpdateDelays

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 89 · function

```
void Audio::FDelayStereo::UpdateDelays()
```

AST · строки 89–101

```
92 Если (NumChannels == 1)
94   Вызывает Delays[0].SetEasedDelayMsec(DelayTimeMsec * (1.0f + DelayRatio), bIsInit)
96 Иначе
98   Вызывает Delays[0].SetEasedDelayMsec(DelayTimeMsec * (1.0f + DelayRatio), bIsInit)
99   Вызывает Delays[1].SetEasedDelayMsec(DelayTimeMsec * (1.0f - DelayRatio), bIsInit)
```

<a id="sym-1550784"></a>

## Audio::FDelayStereo::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 103 · function

```
void Audio::FDelayStereo::ProcessAudioFrame(const float * InFrame,float * OutFrame)
```

AST · строки 103–167

```
105 Записывает в bIsInit значение false
108 Если (NumChannels == 1)
110   Объявляет — FDelay& Delay = Delays[0];
111   Объявляет — float DelayOut = Delay.Read();
113   Объявляет — float DelayIn = InFrame[0] + DelayOut * Feedback;
116   Если (bIsFilterEnabled)
118     Объявляет — FBiquadFilter& Biquad = BiquadFilters[0];
119     Вызывает Biquad.ProcessAudioFrame(&DelayIn, &DelayIn)
122   Записывает в DelayOut значение Delay.ProcessAudioSample(DelayIn)
123   Записывает в OutFrame[0] значение DryLevel * InFrame[0] + WetLevel * DelayOut
125 Иначе
127   Объявляет — float LeftDelayOut = Delays[0].Read();
128   Объявляет — float RightDelayOut = Delays[1].Read();
130   Объявляет — float LeftDelayIn = 0.0f;
131   Объявляет — float RightDelayIn = 0.0f;
133   Если (DelayMode == EStereoDelayMode::Normal)
135     Записывает в LeftDelayIn значение InFrame[0] + LeftDelayOut * Feedback
136     Записывает в RightDelayIn значение InFrame[1] + RightDelayOut * Feedback
138   Иначе
138     Если (DelayMode == EStereoDelayMode::Cross)
140       Записывает в LeftDelayIn значение InFrame[1] + LeftDelayOut * Feedback
141       Записывает в RightDelayIn значение InFrame[0] + RightDelayOut * Feedback
143     Иначе
143       Если (DelayMode == EStereoDelayMode::PingPong)
145         Записывает в LeftDelayIn значение InFrame[1] + RightDelayOut * Feedback
146         Записывает в RightDelayIn значение InFrame[0] + LeftDelayOut * Feedback
150   Если (bIsFilterEnabled)
152     Объявляет — FBiquadFilter& BiquadLeft = BiquadFilters[0];
153     Вызывает BiquadLeft.ProcessAudioFrame(&LeftDelayIn, &LeftDelayIn)
155     Объявляет — FBiquadFilter& BiquadRight = BiquadFilters[1];
156     Вызывает BiquadLeft.ProcessAudioFrame(&RightDelayIn, &RightDelayIn)
159   Объявляет — float WetLeftOut = 0.0f;
160   Объявляет — float WetRightOut = 0.0f;
161   Записывает в WetLeftOut значение Delays[0].ProcessAudioSample(LeftDelayIn)
162   Записывает в WetRightOut значение Delays[1].ProcessAudioSample(RightDelayIn)
164   Записывает в OutFrame[0] значение DryLevel * InFrame[0] + WetLevel * WetLeftOut
165   Записывает в OutFrame[1] значение DryLevel * InFrame[1] + WetLevel * WetRightOut
```

<a id="sym-1550785"></a>

## Audio::FDelayStereo::ProcessAudio

Source/Runtime/SignalProcessing/Private/DelayStereo.cpp, строка 169 · function

```
void Audio::FDelayStereo::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer)
```

AST · строки 169–282

```
171 Записывает в bIsInit значение false
173 Если (NumChannels == 1)
175   Объявляет — FDelay& Delay = Delays[0];
177   Если (bIsFilterEnabled)
179     Объявляет — FBiquadFilter& BiquadLeft = BiquadFilters[0];
181     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
183       Объявляет — float DelayOut = Delay.Read();
184       Объявляет — float DelayIn = InBuffer[SampleIndex] + DelayOut * Feedback;
186       Вызывает BiquadLeft.ProcessAudioFrame(&DelayIn, &DelayIn)
188       Записывает в DelayOut значение Delay.ProcessAudioSample(DelayIn)
189       Записывает в OutBuffer[SampleIndex] значение DryLevel * InBuffer[SampleIndex] + WetLevel * DelayOut
192   Иначе
194     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
196       Объявляет — float DelayOut = Delay.Read();
197       Объявляет — float DelayIn = InBuffer[SampleIndex] + DelayOut * Feedback;
198       Записывает в DelayOut значение Delay.ProcessAudioSample(DelayIn)
199       Записывает в OutBuffer[SampleIndex] значение DryLevel * InBuffer[SampleIndex] + WetLevel * DelayOut
203 Иначе
205   Если (bIsFilterEnabled)
207     Объявляет — FBiquadFilter& BiquadLeft = BiquadFilters[0];
208     Объявляет — FBiquadFilter& BiquadRight = BiquadFilters[1];
210     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
212       Объявляет — float LeftDelayOut = Delays[0].Read();
213       Объявляет — float RightDelayOut = Delays[1].Read();
215       Объявляет — float LeftDelayIn = 0.0f;
216       Объявляет — float RightDelayIn = 0.0f;
218       Если (DelayMode == EStereoDelayMode::Normal)
220         Записывает в LeftDelayIn значение InBuffer[SampleIndex] + LeftDelayOut * Feedback
221         Записывает в RightDelayIn значение InBuffer[SampleIndex + 1] + RightDelayOut * Feedback
223       Иначе
223         Если (DelayMode == EStereoDelayMode::Cross)
225           Записывает в LeftDelayIn значение InBuffer[SampleIndex + 1] + LeftDelayOut * Feedback
226           Записывает в RightDelayIn значение InBuffer[SampleIndex] + RightDelayOut * Feedback
228         Иначе
228           Если (DelayMode == EStereoDelayMode::PingPong)
230             Записывает в LeftDelayIn значение InBuffer[SampleIndex + 1] + RightDelayOut * Feedback
231             Записывает в RightDelayIn значение InBuffer[SampleIndex] + LeftDelayOut * Feedback
234       Вызывает BiquadLeft.ProcessAudioFrame(&LeftDelayIn, &LeftDelayIn)
235       Вызывает BiquadRight.ProcessAudioFrame(&RightDelayIn, &RightDelayIn)
237       Объявляет — float WetLeftOut = 0.0f;
238       Объявляет — float WetRightOut = 0.0f;
239       Записывает в WetLeftOut значение Delays[0].ProcessAudioSample(LeftDelayIn)
240       Записывает в WetRightOut значение Delays[1].ProcessAudioSample(RightDelayIn)
242       Записывает в OutBuffer[SampleIndex] значение DryLevel * InBuffer[SampleIndex] + WetLevel * WetLeftOut
243       Записывает в OutBuffer[SampleIndex + 1] значение DryLevel * InBuffer[SampleIndex + 1] + WetLevel * WetRightOut
246   Иначе
248     Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; SampleIndex += NumChannels)
250       Объявляет — float LeftDelayOut = Delays[0].Read();
251       Объявляет — float RightDelayOut = Delays[1].Read();
253       Объявляет — float LeftDelayIn = 0.0f;
254       Объявляет — float RightDelayIn = 0.0f;
256       Если (DelayMode == EStereoDelayMode::Normal)
258         Записывает в LeftDelayIn значение InBuffer[SampleIndex] + LeftDelayOut * Feedback
259         Записывает в RightDelayIn значение InBuffer[SampleIndex + 1] + RightDelayOut * Feedback
261       Иначе
261         Если (DelayMode == EStereoDelayMode::Cross)
263           Записывает в LeftDelayIn значение InBuffer[SampleIndex + 1] + LeftDelayOut * Feedback
264           Записывает в RightDelayIn значение InBuffer[SampleIndex] + RightDelayOut * Feedback
266         Иначе
266           Если (DelayMode == EStereoDelayMode::PingPong)
268             Записывает в LeftDelayIn значение InBuffer[SampleIndex + 1] + RightDelayOut * Feedback
269             Записывает в RightDelayIn значение InBuffer[SampleIndex] + LeftDelayOut * Feedback
272       Объявляет — float WetLeftOut = 0.0f;
273       Объявляет — float WetRightOut = 0.0f;
274       Записывает в WetLeftOut значение Delays[0].ProcessAudioSample(LeftDelayIn)
275       Записывает в WetRightOut значение Delays[1].ProcessAudioSample(RightDelayIn)
277       Записывает в OutBuffer[SampleIndex] значение DryLevel * InBuffer[SampleIndex] + WetLevel * WetLeftOut
278       Записывает в OutBuffer[SampleIndex + 1] значение DryLevel * InBuffer[SampleIndex + 1] + WetLevel * WetRightOut
```

<a id="sym-1550786"></a>

## Audio::DirectedGraphAlgoPrivate::DepthFirstTopologicalSortVisit

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 22 · function

```
bool Audio::DirectedGraphAlgoPrivate::DepthFirstTopologicalSortVisit(int32 InVertex,TMap<int32,FDepthFirstSortInfo> & InSortInfos,TArray<int32> & OutReverseOrder)
```

AST · строки 22–55

```
24 Объявляет — FDepthFirstSortInfo& Info = InSortInfos[InVertex];
26 Если (Info.PermanentMark)
29   Возвращает true
31 Иначе
31   Если (Info.TemporaryMark)
34     Возвращает false
37 Записывает в Info.TemporaryMark значение true
39 Перебор — for (int32 Child : Info.Children)
41   Если (!DepthFirstTopologicalSortVisit(Child, InSortInfos, OutReverseOrder))
44     Возвращает false
48 Записывает в Info.TemporaryMark значение false
49 Записывает в Info.PermanentMark значение true
51 Вызывает OutReverseOrder.Add(InVertex)
54 Возвращает true
```

<a id="sym-1550787"></a>

## Audio::FDirectedGraphAlgo::BuildDirectedTree

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 59 · function

```
void Audio::FDirectedGraphAlgo::BuildDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

AST · строки 59–67

```
61 Перебор — for (const FDirectedEdge& Edge : InEdges)
63   Объявляет — FDirectedTreeElement& Element = OutTree.FindOrAdd(Edge.Get<0>());
65   Вызывает Element.Children.AddUnique(Edge.Get<1>())
```

<a id="sym-1550788"></a>

## Audio::FDirectedGraphAlgo::BuildTransposeDirectedTree

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 69 · function

```
void Audio::FDirectedGraphAlgo::BuildTransposeDirectedTree(TArrayView<const FDirectedEdge> InEdges,FDirectedTree & OutTree)
```

AST · строки 69–77

```
71 Перебор — for (const FDirectedEdge& Edge : InEdges)
73   Объявляет — FDirectedTreeElement& Element = OutTree.FindOrAdd(Edge.Get<1>());
75   Вызывает Element.Children.AddUnique(Edge.Get<0>())
```

<a id="sym-1550789"></a>

## Audio::FDirectedGraphAlgo::DepthFirstTraversal

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 79 · function

```
void Audio::FDirectedGraphAlgo::DepthFirstTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

AST · строки 79–108

```
83 Объявляет — TArray<int32> Stack({InInitialVertex});
84 Объявляет — TSet<int32> Visited;
86 Цикл с условием — while (Stack.Num() > 0)
88   Объявляет — int32 CurrentVertex = Stack.Pop();
89   Если (Visited.Contains(CurrentVertex))
91     Переходит к следующей итерации — continue;
94   Объявляет — bool bVisitChildren = InVisitFunc(CurrentVertex);
96   Вызывает Visited.Add(CurrentVertex)
98   Если (bVisitChildren)
100     Объявляет — const FDirectedTreeElement* Element = InTree.Find(CurrentVertex);
102     Если (nullptr != Element)
104       Вызывает Stack.Append(Element->Children)
```

<a id="sym-1550790"></a>

## Audio::FDirectedGraphAlgo::BreadthFirstTraversal

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 111 · function

```
void Audio::FDirectedGraphAlgo::BreadthFirstTraversal(int32 InInitialVertex,const FDirectedTree & InTree,TFunctionRef<bool (int32)> InVisitFunc)
```

AST · строки 111–144

```
115 Объявляет — TArray<int32> Queue({InInitialVertex});
116 Объявляет — TSet<int32> Visited;
118 Объявляет — bool bVisitChildren = true;
120 Цикл с условием — while (Queue.Num() > 0)
122   Объявляет — int32 CurrentVertex = Queue[0];
123   Вызывает Queue.RemoveAt(0)
125   Если (Visited.Contains(CurrentVertex))
127     Переходит к следующей итерации — continue;
130   Записывает в bVisitChildren значение InVisitFunc(CurrentVertex)
132   Вызывает Visited.Add(CurrentVertex)
134   Если (bVisitChildren)
136     Объявляет — const FDirectedTreeElement* Element = InTree.Find(CurrentVertex);
138     Если (nullptr != Element)
140       Вызывает Queue.Append(Element->Children)
```

<a id="sym-1550791"></a>

## Audio::FDirectedGraphAlgo::DepthFirstTopologicalSort

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 146 · function

```
bool Audio::FDirectedGraphAlgo::DepthFirstTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

AST · строки 146–192

```
148 Объявляет — using namespace DirectedGraphAlgoPrivate;
152 Объявляет — TMap<int32, FDepthFirstSortInfo> SortInfos;
154 Объявляет — const int32 MaxVertexNum = InUniqueVertices.Num();
155 Вызывает SortInfos.Reserve(SortInfos.Num() + MaxVertexNum)
156 Вызывает OutVertexOrder.Reserve(OutVertexOrder.Num() + MaxVertexNum)
158 Перебор — for (int32 Vertex : InUniqueVertices)
160   Вызывает SortInfos.Add(Vertex)
163 Перебор — for (const FDirectedEdge& Edge : InUniqueEdges)
165   Объявляет — FDepthFirstSortInfo& Info = SortInfos[Edge.Get<0>()];
166   Вызывает Info.Children.Add(Edge.Get<1>())
169 Объявляет — bool bSuccess = true;
172 Перебор — for (int32 Vertex : InUniqueVertices)
174   Объявляет — FDepthFirstSortInfo& OuterInfo = SortInfos[Vertex];
176   Если (!(OuterInfo.TemporaryMark || OuterInfo.PermanentMark))
178     Записывает в bSuccess значение DepthFirstTopologicalSortVisit(Vertex, SortInfos, OutVertexOrder)
180     Если (!bSuccess)
182       Выходит из ближайшего цикла или switch — break;
189 Вызывает Algo::Reverse(OutVertexOrder)
191 Возвращает bSuccess
```

<a id="sym-1550792"></a>

## Audio::FDirectedGraphAlgo::KahnTopologicalSort

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 194 · function

```
bool Audio::FDirectedGraphAlgo::KahnTopologicalSort(TArrayView<const int32> InUniqueVertices,TArrayView<const FDirectedEdge> InUniqueEdges,TArray<int32> & OutVertexOrder)
```

AST · строки 194–250

```
196 Операция — using FVertexMultiMap = TMultiMap<int32, int32>;
197 Операция — using FVertexPair = TMultiMap<int32, int32>::ElementType;
199 Объявляет — FVertexMultiMap Dependencies;
201 Перебор — for (const FDirectedEdge& Edge : InUniqueEdges)
207   Вызывает Dependencies.Add(Edge.Get<1>(), Edge.Get<0>())
210 Объявляет — TArray<int32> UniqueVertices(InUniqueVertices.GetData(), InUniqueVertices.Num());
211 Объявляет — TArray<int32> IndependentVertices;
214 Цикл с условием — while (UniqueVertices.Num() > 0)
216   Записывает в IndependentVertices значение UniqueVertices.FilterByPredicate([&](int32 InVertex) { return (Dependencies.Num(InVertex) == 0); })
220   Если (0 == IndependentVertices.Num())
224     Возвращает false
227   Объявляет — FVertexMultiMap UpdatedDependencies;
230   Перебор — for (FVertexPair& Element : Dependencies)
232     Если (!IndependentVertices.Contains(Element.Value))
234       Вызывает UpdatedDependencies.AddUnique(Element.Key, Element.Value)
237   Записывает в Dependencies значение UpdatedDependencies
240   Перебор — for (int32 Vertex : IndependentVertices)
242     Вызывает UniqueVertices.RemoveSwap(Vertex)
246   Вызывает OutVertexOrder.Append(IndependentVertices)
249 Возвращает true
```

<a id="sym-1550793"></a>

## Audio::FDirectedGraphAlgo::KahnTopologicalSort::__anon00c5fc560102

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 216 · function

```
Audio::FDirectedGraphAlgo::KahnTopologicalSort::__anon00c5fc560102(int32 InVertex)
```

Лямбда AST · строки 216–218

```
216 Захват лямбды — [&]
217 Возвращает (Dependencies.Num(InVertex) == 0)
```

<a id="sym-1550794"></a>

## Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::FTarjanAlgoImpl

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 283 · function

```
Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::FTarjanAlgoImpl(const FTarjanAlgoImplSettings & InSettings)
```

AST · строки 283–286

```
284 Инициализирует — : Settings(InSettings)
285 Пустое тело функции.
```

<a id="sym-1550795"></a>

## Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::FindStronglyConnectedComponents

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 288 · function

```
bool Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::FindStronglyConnectedComponents(const TSet<FDirectedEdge> & InEdges,TArray<FStronglyConnectedComponent> & OutComponents)
```

AST · строки 288–311

```
290 Операция — using FElement = TMap<int32, FTarjanVertexInfo>::ElementType;
293 Вызывает Init(InEdges)
295 Объявляет — int32 OriginalNumOutComponents = OutComponents.Num();
300 Перебор — for (FElement& Element : VertexInfos)
303   Если (Element.Value.Tag == INDEX_NONE)
305     Вызывает Update(Element.Key, Element.Value, OutComponents)
310 Возвращает OutComponents.Num() > OriginalNumOutComponents
```

<a id="sym-1550796"></a>

## Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::Init

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 315 · function

```
void Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::Init(const TSet<FDirectedEdge> & InEdges)
```

AST · строки 315–329

```
317 Записывает в CurrentTag значение 0
319 Вызывает VertexInfos.Reset()
320 Вызывает VertexStack.Reset()
322 Перебор — for (const FDirectedEdge& Edge : InEdges)
324   Объявляет — FTarjanVertexInfo& Info = VertexInfos.FindOrAdd(Edge.Get<0>());
325   Вызывает Info.Children.AddUnique(Edge.Get<1>())
327   Вызывает VertexInfos.FindOrAdd(Edge.Get<1>())
```

<a id="sym-1550797"></a>

## Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::Update

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 331 · function

```
void Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::Update(int32 InVertex,FTarjanVertexInfo & InVertexInfo,TArray<FStronglyConnectedComponent> & OutComponents)
```

AST · строки 331–374

```
333 Записывает в InVertexInfo.Tag значение CurrentTag
334 Записывает в InVertexInfo.LowLinkTag значение CurrentTag
335 Записывает в InVertexInfo.bIsOnStack значение true
336 Вызывает VertexStack.Add(InVertex)
340 Операция — CurrentTag++
345 Перебор — for (int32 ChildVertex : InVertexInfo.Children)
347   Объявляет — FTarjanVertexInfo& ChildInfo = VertexInfos[ChildVertex];
349   Если (ChildInfo.Tag == INDEX_NONE)
355     Вызывает Update(ChildVertex, ChildInfo, OutComponents)
358     Записывает в InVertexInfo.LowLinkTag значение FMath::Min(InVertexInfo.LowLinkTag, ChildInfo.LowLinkTag)
360   Иначе
360     Если (ChildInfo.bIsOnStack)
364       Записывает в InVertexInfo.LowLinkTag значение FMath::Min(InVertexInfo.LowLinkTag, ChildInfo.Tag)
368 Если (InVertexInfo.LowLinkTag == InVertexInfo.Tag)
372   Вызывает AddStronglyConnectedComponent(InVertex, OutComponents)
```

<a id="sym-1550798"></a>

## Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::AddStronglyConnectedComponent

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 378 · function

```
void Audio::DirectedGraphAlgoPrivate::FTarjanAlgoImpl::AddStronglyConnectedComponent(int32 InRootVertex,TArray<FStronglyConnectedComponent> & OutComponents)
```

AST · строки 378–434

```
383 Объявляет — bool bIsSingleVertex = (VertexStack.Top() == InRootVertex);
385 Если (bIsSingleVertex && Settings.bExcludeSingleVertex)
392   Объявляет — int32 TopVertex = VertexStack.Pop();
393   Объявляет — FTarjanVertexInfo& TopInfo = VertexInfos[TopVertex];
394   Записывает в TopInfo.bIsOnStack значение false
396 Иначе
398   Объявляет — bool bDidCompleteLoop = false;
401   Объявляет — FStronglyConnectedComponent& StronglyConnectedComponent = OutComponents.AddDefaulted_GetRef();
405   Цикл с условием — while (!bDidCompleteLoop)
407     Объявляет — int32 TopVertex = VertexStack.Pop();
409     Объявляет — FTarjanVertexInfo& TopInfo = VertexInfos[TopVertex];
410     Записывает в TopInfo.bIsOnStack значение false
412     Вызывает StronglyConnectedComponent.Vertices.Add(TopVertex)
416     Записывает в bDidCompleteLoop значение (TopVertex == InRootVertex)
421   Перебор — for (int32 ComponentVertex : StronglyConnectedComponent.Vertices)
423     Объявляет — FTarjanVertexInfo& ComponentInfo = VertexInfos[ComponentVertex];
425     Перебор — for (int32 ChildVertex : ComponentInfo.Children)
427       Если (StronglyConnectedComponent.Vertices.Contains(ChildVertex))
429         Вызывает StronglyConnectedComponent.Edges.Emplace(ComponentVertex, ChildVertex)
```

<a id="sym-1550799"></a>

## Audio::FDirectedGraphAlgo::TarjanStronglyConnectedComponents

Source/Runtime/SignalProcessing/Private/DirectedGraphAlgo.cpp, строка 446 · function

```
bool Audio::FDirectedGraphAlgo::TarjanStronglyConnectedComponents(const TSet<FDirectedEdge> & InEdges,TArray<FStronglyConnectedComponent> & OutComponents,bool bExcludeSingleVertex)
```

AST · строки 446–457

```
448 Объявляет — using namespace DirectedGraphAlgoPrivate;
451 Объявляет — FTarjanAlgoImplSettings Settings;
452 Записывает в Settings.bExcludeSingleVertex значение bExcludeSingleVertex
454 Объявляет — FTarjanAlgoImpl TarjanAlgo(Settings);
456 Возвращает TarjanAlgo.FindStronglyConnectedComponents(InEdges, OutComponents)
```

<a id="sym-1550800"></a>

## Audio::EncodeMidSide

Source/Runtime/SignalProcessing/Private/Dsp.cpp, строка 9 · function

```
void Audio::EncodeMidSide(const FAlignedFloatBuffer & InLeftChannel,const FAlignedFloatBuffer & InRightChannel,FAlignedFloatBuffer & OutMidChannel,FAlignedFloatBuffer & OutSideChannel)
```

AST · строки 9–35

```
15 Объявляет — const int32 LeftInNumElements = InLeftChannel.Num();
16 Объявляет — const int32 RightInNumElements = InRightChannel.Num();
17 Объявляет — const bool bInputChannelsEqual = LeftInNumElements == RightInNumElements;
18 Объявляет — const bool bOutputChannelsBigEnough = (OutMidChannel.Num() >= LeftInNumElements) && (OutSideChannel.Num() >= LeftInNumElements);
20 Если (!bInputChannelsEqual || !bOutputChannelsBigEnough)
22   Завершает вызов без значения
25 Вызывает OutMidChannel.Reset(LeftInNumElements)
26 Вызывает OutSideChannel.Reset(LeftInNumElements)
27 Вызывает OutMidChannel.AddUninitialized(LeftInNumElements)
28 Вызывает OutSideChannel.AddUninitialized(LeftInNumElements)
30 Вызывает ArraySubtract(InLeftChannel, InRightChannel, OutSideChannel)
33 Вызывает ArraySum(InLeftChannel, InRightChannel, OutMidChannel)
```

<a id="sym-1550801"></a>

## Audio::DecodeMidSide

Source/Runtime/SignalProcessing/Private/Dsp.cpp, строка 37 · function

```
void Audio::DecodeMidSide(const FAlignedFloatBuffer & InMidChannel,const FAlignedFloatBuffer & InSideChannel,FAlignedFloatBuffer & OutLeftChannel,FAlignedFloatBuffer & OutRightChannel)
```

AST · строки 37–65

```
43 Объявляет — const int32 LeftInNumElements = InMidChannel.Num();
44 Объявляет — const int32 RightInNumElements = InSideChannel.Num();
45 Объявляет — const bool bInputChannelsEqual = LeftInNumElements == RightInNumElements;
46 Объявляет — const bool bOutputChannelsBigEnough = (OutLeftChannel.Num() >= LeftInNumElements) && (OutRightChannel.Num() >= LeftInNumElements);
48 Если (!bInputChannelsEqual || !bOutputChannelsBigEnough)
50   Завершает вызов без значения
53 Вызывает OutLeftChannel.Reset(LeftInNumElements)
54 Вызывает OutRightChannel.Reset(LeftInNumElements)
55 Вызывает OutLeftChannel.AddUninitialized(InMidChannel.Num())
56 Вызывает OutRightChannel.AddUninitialized(InSideChannel.Num())
59 Объявляет — const float AverageScale = 0.5f;
60 Вызывает ArrayWeightedSum(InMidChannel, AverageScale, InSideChannel, AverageScale, OutLeftChannel)
62 Вызывает ArraySubtract(InMidChannel, InSideChannel, OutRightChannel)
63 Вызывает ArrayMultiplyByConstantInPlace(OutRightChannel, AverageScale)
```

<a id="sym-1550802"></a>

## Audio::FDynamicDelayAPF::FDynamicDelayAPF

Source/Runtime/SignalProcessing/Private/DynamicDelayAPF.cpp, строка 8 · function

```
Audio::FDynamicDelayAPF::FDynamicDelayAPF(float InG,int32 InMinDelay,int32 InMaxDelay,int32 InMaxNumInternalBufferSamples,float InSampleRate)
```

AST · строки 8–47

```
9 Инициализирует — : EaseTimeInSec(1.f) , MinDelay(InMinDelay) , MaxDelay(InMaxDelay) , NumDelaySamples(InMinDelay - 1) , NumInternalBufferSamples(InMaxNumInternalBufferSamples)
15 Вызывает G.Init(InSampleRate)
16 Вызывает G.SetValue(InG)
18 Вызывает checkf(NumDelaySamples >= 0, TEXT("Minimum delay must be atleast 1"))
20 Объявляет — int32 MaxBufferSamples = FMath::Min(NumDelaySamples, InMaxNumInternalBufferSamples);
21 Если (NumInternalBufferSamples > MaxBufferSamples)
23   Записывает в NumInternalBufferSamples значение MaxBufferSamples
25   Обновляет NumInternalBufferSamples операцией -= с (NumInternalBufferSamples % AUDIO_NUM_FLOATS_PER_VECTOR_REGISTER)
28 Вызывает checkf(NumInternalBufferSamples > 0, TEXT("Invalid internal buffer length"))
31 Вызывает checkf(MinDelay <= MaxDelay, TEXT("invalid delay range"))
35 Записывает в IntegerDelayLine значение MakeUnique<FAlignedBlockBuffer>((2 * MinDelay) + NumInternalBufferSamples, MinDelay + NumInternalBufferSamples)
36 Вызывает IntegerDelayLine->AddZeros(NumDelaySamples)
38 Записывает в FractionalDelayLine значение MakeUnique<FLinearInterpFractionalDelay>(MaxDelay - MinDelay + 1, NumInternalBufferSamples)
41 Вызывает FractionalDelays.Reset(NumInternalBufferSamples)
42 Вызывает FractionalDelays.AddUninitialized(NumInternalBufferSamples)
43 Вызывает WorkBufferA.Reset(NumInternalBufferSamples)
44 Вызывает WorkBufferA.AddUninitialized(NumInternalBufferSamples)
45 Вызывает WorkBufferB.Reset(NumInternalBufferSamples)
46 Вызывает WorkBufferB.AddUninitialized(NumInternalBufferSamples)
```

<a id="sym-1550803"></a>

## Audio::FDynamicDelayAPF::~FDynamicDelayAPF

Source/Runtime/SignalProcessing/Private/DynamicDelayAPF.cpp, строка 49 · function

```
Audio::FDynamicDelayAPF::~FDynamicDelayAPF()
```

AST · строки 49–50

```
50 Пустое тело функции.
```

<a id="sym-1550804"></a>

## Audio::FDynamicDelayAPF::ProcessAudio

Source/Runtime/SignalProcessing/Private/DynamicDelayAPF.cpp, строка 52 · function

```
void Audio::FDynamicDelayAPF::ProcessAudio(const FAlignedFloatBuffer & InSamples,const FAlignedFloatBuffer & InSampleDelays,FAlignedFloatBuffer & OutSamples)
```

AST · строки 52–92

```
54 Объявляет — const int32 InNum = InSamples.Num();
55 Вызывает checkf(InNum == InSampleDelays.Num(), TEXT("InSamples [%d], InSampleDelays [%d] length mismatch"), InNum, InSampleDelays.Num())
57 Вызывает OutSamples.Reset(InNum)
58 Вызывает OutSamples.AddUninitialized(InNum)
60 Если (InNum != InSampleDelays.Num())
63   Вызывает FMemory::Memset(OutSamples.GetData(), 0, sizeof(float) * InNum)
64   Завершает вызов без значения
67 Объявляет — const float* InSampleData = InSamples.GetData();
68 Объявляет — float* OutSampleData = OutSamples.GetData();
70 Объявляет — int32 LeftOver = InNum;
71 Объявляет — int32 BufferPos = 0;
72 Цикл с условием — while (LeftOver != 0)
74   Объявляет — const int32 NumToProcess = FMath::Min(LeftOver, NumInternalBufferSamples);
76   Вызывает FractionalDelays.Reset(NumToProcess)
77   Вызывает FractionalDelays.AddUninitialized(NumToProcess)
79   Объявляет — float* FractionalDelayData = FractionalDelays.GetData();
80   Вызывает FMemory::Memcpy(FractionalDelayData, &InSampleDelays.GetData()[BufferPos], NumToProcess * sizeof(float))
82   Цикл — for (int32 i = 0; i < NumToProcess; i++)
84     Обновляет FractionalDelayData[i] операцией -= с NumDelaySamples
87   Вызывает ProcessAudioBlock(&InSampleData[BufferPos], FractionalDelays, NumToProcess, &OutSampleData[BufferPos])
89   Обновляет LeftOver операцией -= с NumToProcess
90   Обновляет BufferPos операцией += с NumToProcess
```

<a id="sym-1550805"></a>

## Audio::FDynamicDelayAPF::ProcessAudioBlock

Source/Runtime/SignalProcessing/Private/DynamicDelayAPF.cpp, строка 94 · function

```
void Audio::FDynamicDelayAPF::ProcessAudioBlock(const float * InSamples,const FAlignedFloatBuffer & InFractionalDelays,const int32 InNum,float * OutSamples)
```

AST · строки 94–133

```
97 Вызывает WorkBufferA.Reset(InNum)
98 Вызывает WorkBufferA.AddUninitialized(InNum)
99 Вызывает FMemory::Memcpy(WorkBufferA.GetData(), IntegerDelayLine->InspectSamples(InNum), InNum * sizeof(float))
103 Вызывает FractionalDelayLine->ProcessAudio(WorkBufferA, InFractionalDelays, WorkBufferB)
105 Вызывает DelayLineInput.Reset(InNum)
106 Вызывает DelayLineInput.AddUninitialized(InNum)
108 Объявляет — TArrayView<float> WorkBufferAView(WorkBufferA.GetData(), InNum);
109 Объявляет — TArrayView<float> WorkBufferBView(WorkBufferB.GetData(), InNum);
110 Объявляет — TArrayView<float> DelayLineInputView(DelayLineInput.GetData(), InNum);
111 Объявляет — TArrayView<const float> InSamplesView(InSamples, InNum);
112 Объявляет — TArrayView<float> OutSamplesView(OutSamples, InNum);
115 Объявляет — const float LastG = G.GetNextValue();
116 Объявляет — const float CurrG = G.GetNextValue(InNum - 1);
119 Вызывает FMemory::Memcpy(WorkBufferA.GetData(), WorkBufferB.GetData(), InNum * sizeof(float))
120 Вызывает ArrayFade(WorkBufferAView, LastG, CurrG)
124 Вызывает ArraySum(InSamplesView, WorkBufferAView, DelayLineInputView)
127 Вызывает IntegerDelayLine->RemoveSamples(InNum)
128 Вызывает IntegerDelayLine->AddSamples(DelayLineInput.GetData(), InNum)
131 Вызывает ArrayFade(DelayLineInputView, -LastG, -CurrG)
132 Вызывает ArraySum(DelayLineInputView, WorkBufferBView, OutSamplesView)
```

<a id="sym-1550806"></a>

## Audio::FDynamicDelayAPF::Reset

Source/Runtime/SignalProcessing/Private/DynamicDelayAPF.cpp, строка 135 · function

```
void Audio::FDynamicDelayAPF::Reset()
```

AST · строки 135–140

```
137 Вызывает IntegerDelayLine->ClearSamples()
138 Вызывает IntegerDelayLine->AddZeros(MinDelay - 1)
139 Вызывает FractionalDelayLine->Reset()
```

<a id="sym-1550807"></a>

## Audio::FDynamicStateVariableFilter::Init

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 15 · function

```
void Audio::FDynamicStateVariableFilter::Init(const float InSampleRate,const int32 InNumChannels)
```

AST · строки 15–32

```
17 Записывает в SampleRate значение InSampleRate
18 Записывает в OneOverSampleRate значение 1.f / InSampleRate
19 Записывает в NumChannels значение InNumChannels
21 Вызывает FilterState.Reset()
22 Вызывает FilterState.AddDefaulted(InNumChannels)
24 Вызывает KneePoints.Init(FVector2D(), 2)
26 Вызывает Reset()
28 Объявляет — FInlineEnvelopeFollowerInitParams EnvelopeParams;
29 Записывает в EnvelopeParams.SampleRate значение InSampleRate
31 Вызывает Envelope.Init(EnvelopeParams)
```

<a id="sym-1550808"></a>

## Audio::FDynamicStateVariableFilter::Reset

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 34 · function

```
void Audio::FDynamicStateVariableFilter::Reset()
```

AST · строки 34–38

```
36 Вызывает FMemory::Memzero(FilterState.GetData(), sizeof(FSVFState) * NumChannels)
37 Записывает в KeyFilterState значение FSVFState()
```

<a id="sym-1550809"></a>

## Audio::FDynamicStateVariableFilter::UpdateSettings

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 40 · function

```
void Audio::FDynamicStateVariableFilter::UpdateSettings()
```

AST · строки 40–46

```
42 Вызывает UpdatePreFilterVariables()
43 Вызывает UpdatePostFilterVariables()
45 Записывает в bNeedsUpdate значение false
```

<a id="sym-1550810"></a>

## Audio::FDynamicStateVariableFilter::UpdatePreFilterVariables

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 48 · function

```
void Audio::FDynamicStateVariableFilter::UpdatePreFilterVariables()
```

AST · строки 48–55

```
50 Записывает в KeyVars.K значение OneOverQ
52 Записывает в KeyVars.A1 значение 1.f / (1.f + KeyVars.G * (KeyVars.G + KeyVars.K))
53 Записывает в KeyVars.A2 значение KeyVars.G * KeyVars.A1
54 Записывает в KeyVars.A3 значение KeyVars.G * KeyVars.A2
```

<a id="sym-1550811"></a>

## Audio::FDynamicStateVariableFilter::UpdatePostFilterVariables

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 57 · function

```
void Audio::FDynamicStateVariableFilter::UpdatePostFilterVariables()
```

AST · строки 57–98

```
59 Записывает в OutputVars.A0 значение FMath::Max(ScaledGainLinear, KINDA_SMALL_NUMBER)
61 Если (FilterType != EDynamicFilterType::Bell)
64   Записывает в OutputVars.G значение KeyVars.G / FMath::Sqrt(OutputVars.A0)
65   Записывает в OutputVars.K значение OneOverQ
67 Иначе
69   Записывает в OutputVars.G значение KeyVars.G
70   Записывает в OutputVars.K значение OneOverQ / (OutputVars.A0)
73 Записывает в OutputVars.A1 значение 1.f / (1 + OutputVars.G * (OutputVars.G + OutputVars.K))
74 Записывает в OutputVars.A2 значение OutputVars.G * OutputVars.A1
75 Записывает в OutputVars.A3 значение OutputVars.G * OutputVars.A2
77 Выбор ветви — switch (FilterType)
79   Ветка default
80   Ветка EDynamicFilterType::Bell
81     Записывает в OutputVars.M0 значение 1.f
82     Записывает в OutputVars.M1 значение OutputVars.K * (OutputVars.A0 * OutputVars.A0 - 1.f)
83     Записывает в OutputVars.M2 значение OutputVars.A0 * OutputVars.A0 - 1.f
84     Выходит из ближайшего цикла или switch — break;
86   Ветка EDynamicFilterType::LowShelf
87     Записывает в OutputVars.M0 значение 1.f
88     Записывает в OutputVars.M1 значение OutputVars.K * (OutputVars.A0 - 1.f)
89     Записывает в OutputVars.M2 значение OutputVars.A0 * OutputVars.A0 - 1.f
90     Выходит из ближайшего цикла или switch — break;
92   Ветка EDynamicFilterType::HighShelf
93     Записывает в OutputVars.M0 значение OutputVars.A0 * OutputVars.A0
94     Записывает в OutputVars.M1 значение OutputVars.K * (1.f - OutputVars.A0) * OutputVars.A0
95     Записывает в OutputVars.M2 значение 1.f - (OutputVars.A0 * OutputVars.A0)
96     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550812"></a>

## Audio::FDynamicStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 100 · function

```
void Audio::FDynamicStateVariableFilter::ProcessAudio(const float * InSamples,float * OutSamples,const int32 InNumSamples)
```

Передаёт управление ProcessAudio с аргументами InSamples, OutSamples, InSamples, InNumSamples. Сам вызов записан как отдельная инструкция.

AST · строки 100–103

```
102 Вызывает ProcessAudio(InSamples, OutSamples, InSamples, InNumSamples)
```

<a id="sym-1550813"></a>

## Audio::FDynamicStateVariableFilter::ProcessAudio

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 105 · function

```
void Audio::FDynamicStateVariableFilter::ProcessAudio(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

AST · строки 105–125

```
107 Если (bNeedsUpdate)
109   Вызывает UpdateSettings()
112 Выбор ветви — switch (FilterType)
114   Ветка default
115   Ветка Bell
116     Вызывает ProcessBell(InSamples, OutSamples, KeySamples, InNumSamples)
117     Выходит из ближайшего цикла или switch — break;
118   Ветка LowShelf
119     Вызывает ProcessLowShelf(InSamples, OutSamples, KeySamples, InNumSamples)
120     Выходит из ближайшего цикла или switch — break;
121   Ветка HighShelf
122     Вызывает ProcessHighShelf(InSamples, OutSamples, KeySamples, InNumSamples)
123     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550814"></a>

## Audio::FDynamicStateVariableFilter::ProcessBell

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 127 · function

```
void Audio::FDynamicStateVariableFilter::ProcessBell(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

AST · строки 127–167

```
129 Объявляет — const int32 NumFramesInBlock = 64;
130 Объявляет — const int32 NumSamplesInBlock = NumFramesInBlock * NumChannels;
132 Цикл — for (int32 StartSampleIndex = 0; StartSampleIndex < InNumSamples; StartSampleIndex += NumSamplesInBlock)
134   Объявляет — const int32 EndSampleIndex = FMath::Min(StartSampleIndex + NumSamplesInBlock, InNumSamples);
136   Объявляет — float EnvelopeVal = 0.f;
138   Цикл — for (int32 SampleIndex = StartSampleIndex; SampleIndex < EndSampleIndex; SampleIndex += NumChannels)
140     Объявляет — float MonoSum = 0.f;
142     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
144       Обновляет MonoSum операцией += с KeySamples[SampleIndex + Channel]
147     Вызывает KeyFilterState.ProcessSample(KeyVars, MonoSum)
148     Записывает в EnvelopeVal значение Envelope.ProcessSample(KeyFilterState.V1)
151   Записывает в ScaledGainLinear значение CalcGain(EnvelopeVal)
152   Вызывает UpdatePostFilterVariables()
154   Цикл — for (int32 SampleIndex = StartSampleIndex; SampleIndex < EndSampleIndex; SampleIndex += NumChannels)
156     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
158       Объявляет — const float InSample = InSamples[SampleIndex + Channel];
159       Объявляет — FSVFState& State = FilterState[Channel];
161       Вызывает State.ProcessSample(OutputVars, InSample)
163       Записывает в OutSamples[SampleIndex + Channel] значение InSample + (OutputVars.M1 * State.V1)
```

<a id="sym-1550815"></a>

## Audio::FDynamicStateVariableFilter::ProcessLowShelf

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 169 · function

```
void Audio::FDynamicStateVariableFilter::ProcessLowShelf(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

AST · строки 169–209

```
171 Объявляет — const int32 NumFramesInBlock = 64;
172 Объявляет — const int32 NumSamplesInBlock = NumFramesInBlock * NumChannels;
174 Цикл — for (int32 StartSampleIndex = 0; StartSampleIndex < InNumSamples; StartSampleIndex += NumSamplesInBlock)
176   Объявляет — const int32 EndSampleIndex = FMath::Min(StartSampleIndex + NumSamplesInBlock, InNumSamples);
178   Объявляет — float EnvelopeVal = 0.f;
180   Цикл — for (int32 SampleIndex = StartSampleIndex; SampleIndex < EndSampleIndex; SampleIndex += NumChannels)
182     Объявляет — float MonoSum = 0.f;
184     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
186       Обновляет MonoSum операцией += с KeySamples[SampleIndex + Channel]
189     Вызывает KeyFilterState.ProcessSample(KeyVars, MonoSum)
190     Записывает в EnvelopeVal значение Envelope.ProcessSample(KeyFilterState.V2)
193   Записывает в ScaledGainLinear значение CalcGain(EnvelopeVal)
194   Вызывает UpdatePostFilterVariables()
196   Цикл — for (int32 SampleIndex = StartSampleIndex; SampleIndex < EndSampleIndex; SampleIndex += NumChannels)
198     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
200       Объявляет — const float InSample = InSamples[SampleIndex + Channel];
201       Объявляет — FSVFState& State = FilterState[Channel];
203       Вызывает State.ProcessSample(OutputVars, InSample)
205       Записывает в OutSamples[SampleIndex + Channel] значение InSample + (OutputVars.M1 * State.V1) + (OutputVars.M2 * State.V2)
```

<a id="sym-1550816"></a>

## Audio::FDynamicStateVariableFilter::ProcessHighShelf

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 211 · function

```
void Audio::FDynamicStateVariableFilter::ProcessHighShelf(const float * InSamples,float * OutSamples,const float * KeySamples,const int32 InNumSamples)
```

AST · строки 211–251

```
213 Объявляет — const int32 NumFramesInBlock = 64;
214 Объявляет — const int32 NumSamplesInBlock = NumFramesInBlock * NumChannels;
216 Цикл — for (int32 StartSampleIndex = 0; StartSampleIndex < InNumSamples; StartSampleIndex += NumSamplesInBlock)
218   Объявляет — const int32 EndSampleIndex = FMath::Min(StartSampleIndex + NumSamplesInBlock, InNumSamples);
220   Объявляет — float EnvelopeVal = 0.f;
222   Цикл — for (int32 SampleIndex = StartSampleIndex; SampleIndex < EndSampleIndex; SampleIndex += NumChannels)
224     Объявляет — float MonoSum = 0.f;
226     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
228       Обновляет MonoSum операцией += с KeySamples[SampleIndex + Channel]
231     Вызывает KeyFilterState.ProcessSample(KeyVars, MonoSum)
232     Записывает в EnvelopeVal значение Envelope.ProcessSample((KeyVars.K * KeyFilterState.V1) - KeyFilterState.V2)
235   Записывает в ScaledGainLinear значение CalcGain(EnvelopeVal)
236   Вызывает UpdatePostFilterVariables()
238   Цикл — for (int32 SampleIndex = StartSampleIndex; SampleIndex < EndSampleIndex; SampleIndex += NumChannels)
240     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
242       Объявляет — const float InSample = InSamples[SampleIndex + Channel];
243       Объявляет — FSVFState& State = FilterState[Channel];
245       Вызывает State.ProcessSample(OutputVars, InSample)
247       Записывает в OutSamples[SampleIndex + Channel] значение (OutputVars.M0 * InSample) + (OutputVars.M1 * State.V1) + (OutputVars.M2 * State.V2)
```

<a id="sym-1550817"></a>

## Audio::FDynamicStateVariableFilter::CalcGain

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 253 · function

```
float Audio::FDynamicStateVariableFilter::CalcGain(const float KeyEnvelope)
```

AST · строки 253–283

```
255 Объявляет — const float EnvDb = ConvertToDecibels(KeyEnvelope);
257 Объявляет — float DynamicGain = 0.f;
259 Если (EnvDb > ThresholdDb - HalfKnee)
261   Объявляет — float LocalSlopeFactor = SlopeFactor;
263   Если (HalfKnee > 0.0f && EnvDb < ThresholdDb + HalfKnee)
266     Записывает в KneePoints[0].X значение ThresholdDb - HalfKnee
267     Записывает в KneePoints[1].X значение FMath::Min(ThresholdDb + HalfKnee, 0.0f)
269     Записывает в KneePoints[0].Y значение 0.0f
270     Записывает в KneePoints[1].Y значение LocalSlopeFactor
272     Записывает в LocalSlopeFactor значение LagrangianInterpolation(KneePoints, EnvDb)
275   Записывает в DynamicGain значение FMath::Min(LocalSlopeFactor * (ThresholdDb - EnvDb), 0.f)
278   Записывает в DynamicGain значение FMath::Max(DynamicGain, -FMath::Abs(DynamicRangeDb)) * FMath::Sign(-DynamicRangeDb)
282 Возвращает ConvertToLinear(0.5f * (GainDb + DynamicGain))
```

<a id="sym-1550818"></a>

## Audio::FDynamicStateVariableFilter::SetFrequency

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 285 · function

```
void Audio::FDynamicStateVariableFilter::SetFrequency(const float InFrequency)
```

AST · строки 285–295

```
287 Если (FMath::IsNearlyEqual(Frequency, InFrequency) == false)
289   Записывает в Frequency значение FMath::Clamp(InFrequency, MIN_FILTER_FREQUENCY, (SampleRate * 0.5f) - 1.0f)
291   Записывает в KeyVars.G значение FMath::Tan(PI * Frequency * OneOverSampleRate)
293   Записывает в bNeedsUpdate значение true
```

<a id="sym-1550819"></a>

## Audio::FDynamicStateVariableFilter::SetQ

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 297 · function

```
void Audio::FDynamicStateVariableFilter::SetQ(const float InQ)
```

AST · строки 297–306

```
299 Если (FMath::IsNearlyEqual(InQ, Q) == false)
301   Объявляет — constexpr float Max_Q = 50.f;
302   Записывает в Q значение FMath::Clamp(InQ, KINDA_SMALL_NUMBER, Max_Q)
303   Записывает в OneOverQ значение 1.f / Q
304   Записывает в bNeedsUpdate значение true
```

<a id="sym-1550820"></a>

## Audio::FDynamicStateVariableFilter::SetGain

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 308 · function

```
void Audio::FDynamicStateVariableFilter::SetGain(const float InGain)
```

AST · строки 308–315

```
310 Если (FMath::IsNearlyEqual(GainDb, InGain) == false)
312   Записывает в GainDb значение FMath::Clamp(InGain, MIN_VOLUME_DECIBELS, -(MIN_VOLUME_DECIBELS))
313   Записывает в bNeedsUpdate значение true
```

<a id="sym-1550821"></a>

## Audio::FDynamicStateVariableFilter::SetFilterType

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 317 · function

```
void Audio::FDynamicStateVariableFilter::SetFilterType(const EDynamicFilterType InFilterType)
```

AST · строки 317–324

```
319 Если (FilterType != InFilterType)
321   Записывает в bNeedsUpdate значение true
322   Записывает в FilterType значение InFilterType
```

<a id="sym-1550822"></a>

## Audio::FDynamicStateVariableFilter::SetAnalog

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 326 · function

```
void Audio::FDynamicStateVariableFilter::SetAnalog(const bool bInAnalog)
```

Передаёт управление Envelope.SetAnalog с аргументами bInAnalog. Сам вызов записан как отдельная инструкция.

AST · строки 326–329

```
328 Вызывает Envelope.SetAnalog(bInAnalog)
```

<a id="sym-1550823"></a>

## Audio::FDynamicStateVariableFilter::SetAttackTime

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 331 · function

```
void Audio::FDynamicStateVariableFilter::SetAttackTime(const float InAttackTime)
```

AST · строки 331–334

```
333 Вызывает Envelope.SetAttackTime(FMath::Clamp(InAttackTime, 0.f, UE_BIG_NUMBER))
```

<a id="sym-1550824"></a>

## Audio::FDynamicStateVariableFilter::SetReleaseTime

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 336 · function

```
void Audio::FDynamicStateVariableFilter::SetReleaseTime(const float InReleaseTime)
```

AST · строки 336–339

```
338 Вызывает Envelope.SetReleaseTime(FMath::Clamp(InReleaseTime, 0.f, UE_BIG_NUMBER))
```

<a id="sym-1550825"></a>

## Audio::FDynamicStateVariableFilter::SetThreshold

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 341 · function

```
void Audio::FDynamicStateVariableFilter::SetThreshold(const float InThresholdDb)
```

AST · строки 341–344

```
343 Записывает в ThresholdDb значение FMath::Clamp(InThresholdDb, MIN_VOLUME_DECIBELS, 0.f)
```

<a id="sym-1550826"></a>

## Audio::FDynamicStateVariableFilter::SetEnvMode

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 346 · function

```
void Audio::FDynamicStateVariableFilter::SetEnvMode(const EPeakMode::Type InMode)
```

Передаёт управление Envelope.SetMode с аргументами InMode. Сам вызов записан как отдельная инструкция.

AST · строки 346–349

```
348 Вызывает Envelope.SetMode(InMode)
```

<a id="sym-1550827"></a>

## Audio::FDynamicStateVariableFilter::SetDynamicRange

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 351 · function

```
void Audio::FDynamicStateVariableFilter::SetDynamicRange(const float InDynamicRange)
```

AST · строки 351–354

```
353 Записывает в DynamicRangeDb значение FMath::Clamp(InDynamicRange, MIN_VOLUME_DECIBELS, -(MIN_VOLUME_DECIBELS))
```

<a id="sym-1550828"></a>

## Audio::FDynamicStateVariableFilter::SetRatio

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 356 · function

```
void Audio::FDynamicStateVariableFilter::SetRatio(const float InRatio)
```

AST · строки 356–360

```
358 Записывает в Ratio значение FMath::Clamp(InRatio, 1.f + KINDA_SMALL_NUMBER, 100.f)
359 Записывает в SlopeFactor значение 1.0f - 1.0f / Ratio
```

<a id="sym-1550829"></a>

## Audio::FDynamicStateVariableFilter::SetKnee

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 362 · function

```
void Audio::FDynamicStateVariableFilter::SetKnee(const float InKnee)
```

AST · строки 362–366

```
364 Записывает в Knee значение FMath::Clamp(InKnee, 0.f, -(MIN_VOLUME_DECIBELS))
365 Записывает в HalfKnee значение Knee * 0.5f
```

<a id="sym-1550830"></a>

## Audio::FDynamicStateVariableFilter::GetGainReduction

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 368 · function

```
float Audio::FDynamicStateVariableFilter::GetGainReduction()
```

AST · строки 368–371

```
370 Возвращает ScaledGainLinear * 2.f
```

<a id="sym-1550831"></a>

## Audio::FDynamicStateVariableFilter::FSVFState::ProcessSample

Source/Runtime/SignalProcessing/Private/DynamicStateVariableFilter.cpp, строка 373 · function

```
void Audio::FDynamicStateVariableFilter::FSVFState::ProcessSample(const FSVFCoefficients & Coeffs,const float InSample)
```

Границы Ctags · строки 373–381

```
375 Записывает в V3 значение InSample - Z2
376 Записывает в V1 значение (Coeffs.A1 * Z1) + (Coeffs.A2 * V3)
377 Записывает в V2 значение Z2 + (Coeffs.A2 * Z1) + Coeffs.A3 * V3
379 Записывает в Z1 значение 2.f * V1 - Z1
380 Записывает в Z2 значение 2.f * V2 - Z2
```

<a id="sym-1550832"></a>

## Audio::FDynamicsProcessor::FDynamicsProcessor

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 10 · function

```
Audio::FDynamicsProcessor::FDynamicsProcessor()
```

AST · строки 10–33

```
11 Инициализирует — : ProcessingMode(EDynamicsProcessingMode::Compressor) , SlopeFactor(0.0f) , EnvelopeFollowerPeakMode(EPeakMode::Peak) , LookaheadDelayMsec(10.0f) , AttackTimeMsec(20.0f) , ReleaseTimeMsec(1000.0f) , ThresholdDb(-6.0f) , Ratio(1.0f) , HalfKneeBandwidthDb(5.0f) , InputGain(1.0f) , OutputGain(1.0f) , KeyGain(1.0f) , SampleRate(48000.f) , LinkMode(EDynamicsProcessorChannelLinkMode::Disabled) , bIsAnalogMode(true) , bKeyAuditionEnabled(false) , bKeyHighshelfEnabled(false) , bKeyLowshelfEnabled(false)
31 Вызывает KneePoints.Init(FKneePoint(), 2)
32 Вызывает CalculateSlope()
```

<a id="sym-1550833"></a>

## Audio::FDynamicsProcessor::~FDynamicsProcessor

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 35 · function

```
Audio::FDynamicsProcessor::~FDynamicsProcessor()
```

AST · строки 35–37

```
36 Пустое тело функции.
```

<a id="sym-1550834"></a>

## Audio::FDynamicsProcessor::Init

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 39 · function

```
void Audio::FDynamicsProcessor::Init(const float InSampleRate,const int32 InNumChannels)
```

AST · строки 39–61

```
41 Вызывает check(InSampleRate > 0.f)
42 Записывает в SampleRate значение InSampleRate
44 Вызывает SetNumChannels(InNumChannels)
45 Вызывает SetKeyNumChannels(InNumChannels)
47 Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
49   Вызывает EnvFollower[Channel].Init(FInlineEnvelopeFollowerInitParams{SampleRate, AttackTimeMsec, ReleaseTimeMsec, EnvelopeFollowerPeakMode, bIsAnalogMode})
53 Вызывает InputLowshelfFilter.Init(SampleRate, InNumChannels, EBiquadFilter::LowShelf)
54 Вызывает InputHighshelfFilter.Init(SampleRate, InNumChannels, EBiquadFilter::HighShelf)
56 Вызывает DetectorOuts.Reset()
57 Вызывает DetectorOuts.AddZeroed(InNumChannels)
59 Вызывает Gain.Reset()
60 Вызывает Gain.AddZeroed(InNumChannels)
```

<a id="sym-1550835"></a>

## Audio::FDynamicsProcessor::GetNumChannels

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 63 · function

```
int32 Audio::FDynamicsProcessor::GetNumChannels() const
```

Возвращает результат Gain.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 63–66

```
65 Возвращает Gain.Num()
```

<a id="sym-1550836"></a>

## Audio::FDynamicsProcessor::GetKeyNumChannels

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 68 · function

```
int32 Audio::FDynamicsProcessor::GetKeyNumChannels() const
```

Возвращает результат EnvFollower.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает EnvFollower.Num()
```

<a id="sym-1550837"></a>

## Audio::Audio::FDynamicsProcessor::GetMaxLookaheadMsec

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 73 · function

```
float Audio::Audio::FDynamicsProcessor::GetMaxLookaheadMsec() const
```

Границы Ctags · строки 73–76

```
75 Возвращает MaxLookaheadMsec
```

<a id="sym-1550838"></a>

## Audio::FDynamicsProcessor::SetLookaheadMsec

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 78 · function

```
void Audio::FDynamicsProcessor::SetLookaheadMsec(const float InLookAheadMsec)
```

AST · строки 78–86

```
80 Записывает в LookaheadDelayMsec значение FMath::Min(InLookAheadMsec, MaxLookaheadMsec)
81 Объявляет — const int32 NumDelayFrames = GetNumDelayFrames();
82 Цикл — for (int32 Channel = 0; Channel < LookaheadDelay.Num(); ++Channel)
84   Вызывает LookaheadDelay[Channel].SetDelayLengthSamples(NumDelayFrames)
```

<a id="sym-1550839"></a>

## Audio::FDynamicsProcessor::SetAttackTime

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 88 · function

```
void Audio::FDynamicsProcessor::SetAttackTime(const float InAttackTimeMsec)
```

AST · строки 88–95

```
90 Записывает в AttackTimeMsec значение InAttackTimeMsec
91 Цикл — for (int32 Channel = 0; Channel < EnvFollower.Num(); ++Channel)
93   Вызывает EnvFollower[Channel].SetAttackTime(InAttackTimeMsec)
```

<a id="sym-1550840"></a>

## Audio::FDynamicsProcessor::SetReleaseTime

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 97 · function

```
void Audio::FDynamicsProcessor::SetReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 97–104

```
99 Записывает в ReleaseTimeMsec значение InReleaseTimeMsec
100 Цикл — for (int32 Channel = 0; Channel < EnvFollower.Num(); ++Channel)
102   Вызывает EnvFollower[Channel].SetReleaseTime(InReleaseTimeMsec)
```

<a id="sym-1550841"></a>

## Audio::FDynamicsProcessor::SetThreshold

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 106 · function

```
void Audio::FDynamicsProcessor::SetThreshold(const float InThresholdDb)
```

AST · строки 106–110

```
108 Записывает в ThresholdDb значение InThresholdDb
109 Вызывает CalculateKnee()
```

<a id="sym-1550842"></a>

## Audio::FDynamicsProcessor::SetRatio

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 112 · function

```
void Audio::FDynamicsProcessor::SetRatio(const float InCompressionRatio)
```

AST · строки 112–117

```
115 Записывает в Ratio значение FMath::Max(InCompressionRatio, SMALL_NUMBER)
116 Вызывает CalculateSlope()
```

<a id="sym-1550843"></a>

## Audio::FDynamicsProcessor::SetKneeBandwidth

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 119 · function

```
void Audio::FDynamicsProcessor::SetKneeBandwidth(const float InKneeBandwidthDb)
```

AST · строки 119–123

```
121 Записывает в HalfKneeBandwidthDb значение 0.5f * InKneeBandwidthDb
122 Вызывает CalculateKnee()
```

<a id="sym-1550844"></a>

## Audio::FDynamicsProcessor::SetInputGain

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 125 · function

```
void Audio::FDynamicsProcessor::SetInputGain(const float InInputGainDb)
```

AST · строки 125–128

```
127 Записывает в InputGain значение ConvertToLinear(InInputGainDb)
```

<a id="sym-1550845"></a>

## Audio::FDynamicsProcessor::SetKeyAudition

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 130 · function

```
void Audio::FDynamicsProcessor::SetKeyAudition(const bool InAuditionEnabled)
```

Выполняет присваивание bKeyAuditionEnabled из InAuditionEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 130–133

```
132 Записывает в bKeyAuditionEnabled значение InAuditionEnabled
```

<a id="sym-1550846"></a>

## Audio::FDynamicsProcessor::SetKeyGain

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 135 · function

```
void Audio::FDynamicsProcessor::SetKeyGain(const float InKeyGain)
```

AST · строки 135–138

```
137 Записывает в KeyGain значение ConvertToLinear(InKeyGain)
```

<a id="sym-1550847"></a>

## Audio::FDynamicsProcessor::SetKeyHighshelfCutoffFrequency

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 140 · function

```
void Audio::FDynamicsProcessor::SetKeyHighshelfCutoffFrequency(const float InCutoffFreq)
```

Передаёт управление InputHighshelfFilter.SetFrequency с аргументами InCutoffFreq. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает InputHighshelfFilter.SetFrequency(InCutoffFreq)
```

<a id="sym-1550848"></a>

## Audio::FDynamicsProcessor::SetKeyHighshelfEnabled

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 145 · function

```
void Audio::FDynamicsProcessor::SetKeyHighshelfEnabled(const bool bInEnabled)
```

Выполняет присваивание bKeyHighshelfEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 145–148

```
147 Записывает в bKeyHighshelfEnabled значение bInEnabled
```

<a id="sym-1550849"></a>

## Audio::FDynamicsProcessor::SetKeyHighshelfGain

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 150 · function

```
void Audio::FDynamicsProcessor::SetKeyHighshelfGain(const float InGainDb)
```

Передаёт управление InputHighshelfFilter.SetGainDB с аргументами InGainDb. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает InputHighshelfFilter.SetGainDB(InGainDb)
```

<a id="sym-1550850"></a>

## Audio::FDynamicsProcessor::SetKeyLowshelfCutoffFrequency

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 155 · function

```
void Audio::FDynamicsProcessor::SetKeyLowshelfCutoffFrequency(const float InCutoffFreq)
```

Передаёт управление InputLowshelfFilter.SetFrequency с аргументами InCutoffFreq. Сам вызов записан как отдельная инструкция.

AST · строки 155–158

```
157 Вызывает InputLowshelfFilter.SetFrequency(InCutoffFreq)
```

<a id="sym-1550851"></a>

## Audio::FDynamicsProcessor::SetKeyLowshelfEnabled

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 160 · function

```
void Audio::FDynamicsProcessor::SetKeyLowshelfEnabled(const bool bInEnabled)
```

Выполняет присваивание bKeyLowshelfEnabled из bInEnabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–163

```
162 Записывает в bKeyLowshelfEnabled значение bInEnabled
```

<a id="sym-1550852"></a>

## Audio::FDynamicsProcessor::SetKeyLowshelfGain

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 165 · function

```
void Audio::FDynamicsProcessor::SetKeyLowshelfGain(const float InGainDb)
```

Передаёт управление InputLowshelfFilter.SetGainDB с аргументами InGainDb. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает InputLowshelfFilter.SetGainDB(InGainDb)
```

<a id="sym-1550853"></a>

## Audio::FDynamicsProcessor::SetKeyNumChannels

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 170 · function

```
void Audio::FDynamicsProcessor::SetKeyNumChannels(const int32 InNumChannels)
```

AST · строки 170–197

```
172 Если (InNumChannels != EnvFollower.Num())
174   Вызывает EnvFollower.Reset()
176   Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
178     Вызывает EnvFollower.Emplace(FInlineEnvelopeFollowerInitParams{SampleRate, AttackTimeMsec, ReleaseTimeMsec, EnvelopeFollowerPeakMode, bIsAnalogMode})
182 Если (InNumChannels != InputLowshelfFilter.GetNumChannels())
184   Вызывает InputLowshelfFilter.Init(SampleRate, InNumChannels, EBiquadFilter::LowShelf)
187 Если (InNumChannels != InputHighshelfFilter.GetNumChannels())
189   Вызывает InputHighshelfFilter.Init(SampleRate, InNumChannels, EBiquadFilter::HighShelf)
192 Если (InNumChannels != DetectorOuts.Num())
194   Вызывает DetectorOuts.Reset()
195   Вызывает DetectorOuts.AddZeroed(InNumChannels)
```

<a id="sym-1550854"></a>

## Audio::FDynamicsProcessor::SetOutputGain

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 199 · function

```
void Audio::FDynamicsProcessor::SetOutputGain(const float InOutputGainDb)
```

AST · строки 199–202

```
201 Записывает в OutputGain значение ConvertToLinear(InOutputGainDb)
```

<a id="sym-1550855"></a>

## Audio::FDynamicsProcessor::SetChannelLinkMode

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 204 · function

```
void Audio::FDynamicsProcessor::SetChannelLinkMode(const EDynamicsProcessorChannelLinkMode InLinkMode)
```

Выполняет присваивание LinkMode из InLinkMode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 204–207

```
206 Записывает в LinkMode значение InLinkMode
```

<a id="sym-1550856"></a>

## Audio::FDynamicsProcessor::SetAnalogMode

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 209 · function

```
void Audio::FDynamicsProcessor::SetAnalogMode(const bool bInIsAnalogMode)
```

AST · строки 209–216

```
211 Записывает в bIsAnalogMode значение bInIsAnalogMode
212 Цикл — for (int32 Channel = 0; Channel < EnvFollower.Num(); ++Channel)
214   Вызывает EnvFollower[Channel].SetAnalog(bInIsAnalogMode)
```

<a id="sym-1550857"></a>

## Audio::FDynamicsProcessor::SetNumChannels

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 218 · function

```
void Audio::FDynamicsProcessor::SetNumChannels(const int32 InNumChannels)
```

AST · строки 218–240

```
220 Если (InNumChannels != Gain.Num())
222   Вызывает Gain.Reset()
223   Вызывает Gain.AddZeroed(InNumChannels)
226 Если (InNumChannels != LookaheadDelay.Num())
229   Объявляет — constexpr int32 DelayInternalBufferSize = 32;
230   Объявляет — const int32 MaxNumDelayFrames = FMath::Max(1, FMath::CeilToInt(MaxLookaheadMsec * SampleRate / 1000.0f));
231   Объявляет — const int32 NumDelayFrames = GetNumDelayFrames();
233   Вызывает LookaheadDelay.Reset(InNumChannels)
235   Цикл — for (int32 Channel = 0; Channel < InNumChannels; ++Channel)
237     Вызывает LookaheadDelay.Emplace(MaxNumDelayFrames, NumDelayFrames, DelayInternalBufferSize)
```

<a id="sym-1550858"></a>

## Audio::FDynamicsProcessor::SetPeakMode

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 242 · function

```
void Audio::FDynamicsProcessor::SetPeakMode(const EPeakMode::Type InEnvelopeFollowerModeType)
```

AST · строки 242–249

```
244 Записывает в EnvelopeFollowerPeakMode значение InEnvelopeFollowerModeType
245 Цикл — for (int32 Channel = 0; Channel < EnvFollower.Num(); ++Channel)
247   Вызывает EnvFollower[Channel].SetMode(EnvelopeFollowerPeakMode)
```

<a id="sym-1550859"></a>

## Audio::FDynamicsProcessor::SetProcessingMode

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 251 · function

```
void Audio::FDynamicsProcessor::SetProcessingMode(const EDynamicsProcessingMode::Type InProcessingMode)
```

AST · строки 251–255

```
253 Записывает в ProcessingMode значение InProcessingMode
254 Вызывает CalculateSlope()
```

<a id="sym-1550860"></a>

## Audio::FDynamicsProcessor::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 257 · function

```
void Audio::FDynamicsProcessor::ProcessAudioFrame(const float * InFrame,float * OutFrame,const float * InKeyFrame)
```

AST · строки 257–274

```
259 Объявляет — const bool bKeyIsInput = InFrame == InKeyFrame;
260 Если (ProcessKeyFrame(InKeyFrame, OutFrame, bKeyIsInput))
262   Объявляет — const int32 NumChannels = GetNumChannels();
263   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
268     Объявляет — float LookaheadOutput = LookaheadDelay[Channel].ProcessAudioSample(InFrame[Channel]);
271     Записывает в OutFrame[Channel] значение Gain[Channel] * LookaheadOutput * OutputGain * InputGain
```

<a id="sym-1550861"></a>

## Audio::FDynamicsProcessor::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 276 · function

```
void Audio::FDynamicsProcessor::ProcessAudioFrame(const float * InFrame,float * OutFrame,const float * InKeyFrame,float * OutGain)
```

AST · строки 276–297

```
278 Вызывает check(OutGain != nullptr)
280 Объявляет — const bool bKeyIsInput = InFrame == InKeyFrame;
281 Если (ProcessKeyFrame(InKeyFrame, OutFrame, bKeyIsInput))
283   Объявляет — const int32 NumChannels = GetNumChannels();
284   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
289     Объявляет — float LookaheadOutput = LookaheadDelay[Channel].ProcessAudioSample(InFrame[Channel]);
292     Записывает в OutFrame[Channel] значение Gain[Channel] * LookaheadOutput * OutputGain * InputGain
294     Записывает в OutGain[Channel] значение Gain[Channel]
```

<a id="sym-1550862"></a>

## Audio::FDynamicsProcessor::ProcessAudio

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 300 · function

```
void Audio::FDynamicsProcessor::ProcessAudio(const float * InBuffer,const int32 InNumSamples,float * OutBuffer,const float * InKeyBuffer,float * OutEnvelope)
```

AST · строки 300–374

```
302 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudio_Interleaved)
304 Объявляет — constexpr int32 MaxNumChannels = 8;
305 Объявляет — constexpr int32 MinNumSubbufferFrames = 32;
306 Объявляет — constexpr int32 NumSubbufferSamples = MaxNumChannels * MinNumSubbufferFrames;
307 Операция — static_assert((NumSubbufferSamples * sizeof(float) * 4) <= 4096, "Statically allocated deinterleave buffers are clamped to be 4096 to protect against running out of stack memory.");
310 Объявляет — float* DeinterleaveInput[MaxNumChannels];
311 Объявляет — float InputWorkBuffer[NumSubbufferSamples];
313 Объявляет — float* DeinterleaveOutput[MaxNumChannels];
314 Объявляет — float OutputWorkBuffer[NumSubbufferSamples];
316 Объявляет — float* DeinterleaveKey[MaxNumChannels];
317 Объявляет — float KeyWorkBuffer[NumSubbufferSamples];
319 Объявляет — float* DeinterleaveEnvelope[MaxNumChannels];
320 Объявляет — float EnvelopeWorkBuffer[NumSubbufferSamples];
323 Объявляет — const int32 NumChannels = GetNumChannels();
324 Объявляет — const int32 KeyNumChannels = GetKeyNumChannels();
325 Объявляет — const int32 NumInputFrames = InNumSamples / NumChannels;
326 Объявляет — const int32 NumSubbufferFrames = (NumSubbufferSamples / FMath::Max(1, FMath::Max(NumChannels, KeyNumChannels)));
328 Вызывает check(nullptr != InBuffer)
329 Вызывает check(nullptr != OutBuffer)
330 Вызывает check(KeyNumChannels <= MaxNumChannels)
331 Вызывает check(NumChannels <= MaxNumChannels)
332 Вызывает check(NumSubbufferFrames >= MinNumSubbufferFrames)
335 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
337   Записывает в DeinterleaveInput[ChannelIndex] значение &InputWorkBuffer[ChannelIndex * NumSubbufferFrames]
338   Записывает в DeinterleaveOutput[ChannelIndex] значение &OutputWorkBuffer[ChannelIndex * NumSubbufferFrames]
339   Записывает в DeinterleaveEnvelope[ChannelIndex] значение &EnvelopeWorkBuffer[ChannelIndex * NumSubbufferFrames]
340 Операция — ;
341 Цикл — for (int32 KeyChannelIndex = 0; KeyChannelIndex < KeyNumChannels; KeyChannelIndex++)
343   Записывает в DeinterleaveKey[KeyChannelIndex] значение &KeyWorkBuffer[KeyChannelIndex * NumSubbufferFrames]
347 Цикл — for (int32 FrameIndex = 0; FrameIndex < NumInputFrames; FrameIndex += NumSubbufferFrames)
349   Объявляет — const int32 NumFramesThisIteration = FMath::Min(NumSubbufferFrames, NumInputFrames - FrameIndex);
350   Объявляет — const int32 InterleavedSampleIndex = FrameIndex * NumChannels;
352   Вызывает ArrayDeinterleave(&InBuffer[InterleavedSampleIndex], DeinterleaveInput, NumFramesThisIteration, NumChannels)
354   Если (InKeyBuffer)
356     Объявляет — const int32 KeyInterleavedSampleIndex = FrameIndex * KeyNumChannels;
357     Вызывает ArrayDeinterleave(&InKeyBuffer[KeyInterleavedSampleIndex], DeinterleaveKey, NumFramesThisIteration, KeyNumChannels)
359     Вызывает ProcessAudio(DeinterleaveInput, NumFramesThisIteration, DeinterleaveOutput, DeinterleaveKey, DeinterleaveEnvelope)
361   Иначе
363     Вызывает ProcessAudio(DeinterleaveInput, NumFramesThisIteration, DeinterleaveOutput, nullptr /* InKeyBuffers */, DeinterleaveEnvelope)
367   Если (OutEnvelope)
369     Вызывает ArrayInterleave(DeinterleaveEnvelope, &OutEnvelope[InterleavedSampleIndex], NumFramesThisIteration, NumChannels)
372   Вызывает ArrayInterleave(DeinterleaveOutput, &OutBuffer[InterleavedSampleIndex], NumFramesThisIteration, NumChannels)
```

<a id="sym-1550863"></a>

## Audio::FDynamicsProcessor::ProcessAudio

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 376 · function

```
void Audio::FDynamicsProcessor::ProcessAudio(const float * const * const InBuffers,const int32 InNumFrames,float * const * OutBuffers,const float * const * const InKeyBuffers,float * const * OutEnvelopes)
```

AST · строки 376–388

```
381 Объявляет — const int32 NumChannels = GetNumChannels();
382 Если (GetKeyNumChannels() > NumChannels)
384   Вызывает SetKeyNumChannels(NumChannels)
387 Вызывает ProcessAudioDeinterleaveInternal(InBuffers, InNumFrames, OutBuffers, InKeyBuffers, OutEnvelopes)
```

<a id="sym-1550864"></a>

## Audio::FDynamicsProcessor::ProcessAudioDeinterleaveInternal

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 390 · function

```
void Audio::FDynamicsProcessor::ProcessAudioDeinterleaveInternal(const float * const * const InBuffers,const int32 InNumFrames,float * const * OutBuffers,const float * const * const InKeyBuffers,float * const * OutEnvelopes)
```

AST · строки 390–534

```
392 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudioDeinterleaveInternal)
396 Вызывает check(nullptr != InBuffers && nullptr != InBuffers[0])
397 Вызывает check(nullptr != OutBuffers && nullptr != OutBuffers[0])
398 Вызывает check(nullptr != OutEnvelopes && nullptr != OutEnvelopes[0])
402 Объявляет — const int32 KeyNumChannels = GetKeyNumChannels();
403 Объявляет — const int32 NumChannels = GetNumChannels();
405 Объявляет — const float* const* KeySources = InKeyBuffers ? InKeyBuffers : InBuffers;
406 Объявляет — float* const* KeyWorkBuffers = OutBuffers;
409 Если (bKeyLowshelfEnabled)
411   Вызывает InputLowshelfFilter.ProcessAudio(KeySources, InNumFrames, KeyWorkBuffers)
412   Записывает в KeySources значение KeyWorkBuffers
415 Если (bKeyHighshelfEnabled)
417   Вызывает InputHighshelfFilter.ProcessAudio(KeySources, InNumFrames, KeyWorkBuffers)
418   Записывает в KeySources значение KeyWorkBuffers
421 Объявляет — const bool bKeyIsInput = !InKeyBuffers || InKeyBuffers == InBuffers;
422 Объявляет — float DetectorGain = InputGain;
425 Если (!bKeyIsInput)
427   Обновляет DetectorGain операцией *= с KeyGain
430 Если (bKeyAuditionEnabled)
432   Если (KeySources != KeyWorkBuffers)
436     Цикл — for (int32 Channel = 0; Channel < KeyNumChannels; ++Channel)
438       Вызывает FMemory::Memcpy(OutBuffers[Channel], KeySources[Channel], sizeof(float) * InNumFrames)
442   Цикл — for (int32 Channel = KeyNumChannels; Channel < NumChannels; ++Channel)
444     Вызывает FMemory::Memset(OutBuffers[Channel], 0, sizeof(float) * InNumFrames)
448   Завершает вызов без значения
451 Цикл — for (int32 Channel = 0; Channel < KeyNumChannels; ++Channel)
454   Вызывает Audio::ArrayMultiplyByConstant(TArrayView<const float>(KeySources[Channel], InNumFrames), DetectorGain, TArrayView<float>(KeyWorkBuffers[Channel], InNumFrames))
456   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudioDeinterleaveInternal_EnvFollower)
457   Вызывает EnvFollower[Channel].ProcessBuffer(KeyWorkBuffers[Channel], InNumFrames, OutEnvelopes[Channel])
460 Объявляет — int32 NumGainChannels = 1;
461 Выбор ветви — switch (LinkMode)
463   Ветка EDynamicsProcessorChannelLinkMode::Average
465     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudioDeinterleaveInternal_LinkModeAverage)
467     Объявляет — TArrayView<float> Out = TArrayView<float>(OutEnvelopes[0], InNumFrames);
468     Цикл — for (int32 KeyChannel = 1; KeyChannel < KeyNumChannels; ++KeyChannel)
470       Вызывает ArraySum(TArrayView<const float>(OutEnvelopes[KeyChannel], InNumFrames), Out, Out)
472     Вызывает ArrayMultiplyByConstant(Out, 1.0f / (float)KeyNumChannels, Out)
474     Вызывает ArrayMagnitudeToDecibelInPlace(Out, -96.0f)
476     Вызывает ComputeGains(OutEnvelopes[0], InNumFrames)
477     Записывает в NumGainChannels значение 1
479     Выходит из ближайшего цикла или switch — break;
481   Ветка EDynamicsProcessorChannelLinkMode::Peak
483     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudioDeinterleaveInternal_LinkModePeak)
485     Объявляет — TArrayView<float> Out = TArrayView<float>(OutEnvelopes[0], InNumFrames);
486     Цикл — for (int32 KeyChannel = 1; KeyChannel < KeyNumChannels; ++KeyChannel)
488       Вызывает ArrayMax(TArrayView<const float>(OutEnvelopes[KeyChannel], InNumFrames), Out, Out)
491     Вызывает ArrayMagnitudeToDecibelInPlace(Out, -96.0f)
493     Вызывает ComputeGains(OutEnvelopes[0], InNumFrames)
494     Записывает в NumGainChannels значение 1
496     Выходит из ближайшего цикла или switch — break;
498   Ветка EDynamicsProcessorChannelLinkMode::Disabled
499   Ветка default
501     Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudioDeinterleaveInternal_LinkModeDisabled)
502     Цикл — for (int32 Channel = 0; Channel < KeyNumChannels; ++Channel)
505       Вызывает ArrayMagnitudeToDecibelInPlace(TArrayView<float>(OutEnvelopes[Channel],InNumFrames), -96.0f)
507       Вызывает ComputeGains(OutEnvelopes[Channel], InNumFrames)
509     Записывает в NumGainChannels значение KeyNumChannels
511     Выходит из ближайшего цикла или switch — break;
515 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(FDynamicsProcessor::ProcessAudioDeinterleaveInternal_ApplyGain)
517 Объявляет — const float OutAndInGain = OutputGain * InputGain;
518 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
520   Объявляет — int32 GainChannel = Channel % NumGainChannels;
522   Объявляет — TArrayView<const float> InBufferView = MakeArrayView<const float>(InBuffers[Channel], InNumFrames);
523   Объявляет — TArrayView<float> OutBufferView = MakeArrayView<float>(OutBuffers[Channel], InNumFrames);
524   Объявляет — TArrayView<const float> EnvelopeBufferView = MakeArrayView<const float>(OutEnvelopes[GainChannel], InNumFrames);
527   Вызывает LookaheadDelay[Channel].ProcessAudio(InBufferView, OutBufferView)
530   Вызывает ArrayMultiplyInPlace(EnvelopeBufferView, OutBufferView)
531   Вызывает ArrayMultiplyByConstantInPlace(OutBufferView, OutAndInGain)
```

<a id="sym-1550865"></a>

## Audio::FDynamicsProcessor::ProcessKeyFrame

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 536 · function

```
bool Audio::FDynamicsProcessor::ProcessKeyFrame(const float * InKeyFrame,float * OutFrame,bool bKeyIsInput)
```

AST · строки 536–632

```
539 Объявляет — const float* KeyIn = InKeyFrame;
541 Объявляет — const int32 KeyNumChannels = GetKeyNumChannels();
542 Объявляет — const int32 NumChannels = GetNumChannels();
543 Если (KeyNumChannels > 0)
545   Если (bKeyLowshelfEnabled)
547     Вызывает InputLowshelfFilter.ProcessAudioFrame(KeyIn, DetectorOuts.GetData())
548     Записывает в KeyIn значение DetectorOuts.GetData()
551   Если (bKeyHighshelfEnabled)
553     Вызывает InputHighshelfFilter.ProcessAudioFrame(KeyIn, DetectorOuts.GetData())
554     Записывает в KeyIn значение DetectorOuts.GetData()
558 Объявляет — float DetectorGain = InputGain;
561 Если (!bKeyIsInput)
563   Обновляет DetectorGain операцией *= с KeyGain
566 Если (bKeyAuditionEnabled)
568   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
570     Объявляет — const int32 KeyIndex = Channel % KeyNumChannels;
571     Записывает в OutFrame[Channel] значение DetectorGain * KeyIn[KeyIndex]
574   Возвращает false
577 Цикл — for (int32 Channel = 0; Channel < KeyNumChannels; ++Channel)
579   Записывает в DetectorOuts[Channel] значение EnvFollower[Channel].ProcessSample(DetectorGain * KeyIn[Channel])
582 Выбор ветви — switch (LinkMode)
584   Ветка EDynamicsProcessorChannelLinkMode::Average
586     Объявляет — float KeyOutLinked = 0.0f;
587     Цикл — for (int32 Channel = 0; Channel < KeyNumChannels; ++Channel)
589       Обновляет KeyOutLinked операцией += с DetectorOuts[Channel]
591     Обновляет KeyOutLinked операцией /= с static_cast<float>(KeyNumChannels)
592     Объявляет — const float DetectorOutLinkedDb = ConvertToDecibels(KeyOutLinked);
593     Объявляет — const float ComputedGain = ComputeGain(DetectorOutLinkedDb);
594     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
596       Записывает в Gain[Channel] значение ComputedGain
599     Выходит из ближайшего цикла или switch — break;
601   Ветка EDynamicsProcessorChannelLinkMode::Peak
603     Объявляет — float KeyOutLinked = FMath::Max<float>(DetectorOuts);
604     Объявляет — const float KeyOutLinkedDb = ConvertToDecibels(KeyOutLinked);
605     Объявляет — const float ComputedGain = ComputeGain(KeyOutLinkedDb);
606     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
608       Записывает в Gain[Channel] значение ComputedGain
611     Выходит из ближайшего цикла или switch — break;
613   Ветка EDynamicsProcessorChannelLinkMode::Disabled
614   Ветка default
618     Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
620       Объявляет — const int32 KeyIndex = Channel % KeyNumChannels;
621       Объявляет — float ChannelGain = DetectorOuts[KeyIndex];
623       Объявляет — const float KeyOutDb = ConvertToDecibels(ChannelGain);
624       Объявляет — const float ComputedGain = ComputeGain(KeyOutDb);
625       Записывает в Gain[KeyIndex] значение ComputedGain
628     Выходит из ближайшего цикла или switch — break;
631 Возвращает true
```

<a id="sym-1550866"></a>

## Audio::FDynamicsProcessor::IsInProcessingThreshold

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 634 · function

```
bool Audio::FDynamicsProcessor::IsInProcessingThreshold(const float InEnvFollowerDb) const
```

AST · строки 634–646

```
636 Если (ProcessingMode == EDynamicsProcessingMode::UpwardsCompressor)
638   Возвращает HalfKneeBandwidthDb >= 0.0f && InEnvFollowerDb < (ThresholdDb - HalfKneeBandwidthDb) && InEnvFollowerDb > (ThresholdDb + HalfKneeBandwidthDb)
643 Возвращает HalfKneeBandwidthDb >= 0.0f && InEnvFollowerDb > (ThresholdDb - HalfKneeBandwidthDb) && InEnvFollowerDb < (ThresholdDb + HalfKneeBandwidthDb)
```

<a id="sym-1550867"></a>

## Audio::FDynamicsProcessor::ComputeGain

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 648 · function

```
float Audio::FDynamicsProcessor::ComputeGain(const float InEnvFollowerDb)
```

AST · строки 648–675

```
651 Объявляет — float SlopeThisSample = SlopeFactor;
652 Если (IsInProcessingThreshold(InEnvFollowerDb))
655   Объявляет — float Lagrangian = (InEnvFollowerDb - KneePoints[1].X) / Denominator0Minus1;
656   Записывает в SlopeThisSample значение Lagrangian * KneePoints[0].Y
657   Записывает в Lagrangian значение (InEnvFollowerDb - KneePoints[0].X) / Denominator1Minus0
658   Обновляет SlopeThisSample операцией += с Lagrangian * KneePoints[1].Y
662 Объявляет — float OutputGainDb = SlopeThisSample * (ThresholdDb - InEnvFollowerDb);
664 Если (ProcessingMode == EDynamicsProcessingMode::UpwardsCompressor)
667   Записывает в OutputGainDb значение FMath::Clamp(OutputGainDb, 0.f, UpwardsCompressionMaxGain)
669 Иначе
671   Записывает в OutputGainDb значение FMath::Min(0.f, OutputGainDb)
674 Возвращает ConvertToLinear(OutputGainDb)
```

<a id="sym-1550868"></a>

## Audio::FDynamicsProcessor::ComputeGains

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 678 · function

```
void Audio::FDynamicsProcessor::ComputeGains(float * InEnvFollowerDbOutGain,const int32 InNumSamples)
```

AST · строки 678–706

```
680 Цикл — for (int32 SampleIndex = 0; SampleIndex < InNumSamples; ++SampleIndex)
682   Объявляет — float InEnvFollowerDb = InEnvFollowerDbOutGain[SampleIndex];
684   Объявляет — float SlopeThisSample = SlopeFactor;
685   Если (IsInProcessingThreshold(InEnvFollowerDb))
687     Объявляет — float Lagrangian = (InEnvFollowerDb - KneePoints[1].X) / Denominator0Minus1;
688     Записывает в SlopeThisSample значение Lagrangian * KneePoints[0].Y
689     Записывает в Lagrangian значение (InEnvFollowerDb - KneePoints[0].X) / Denominator1Minus0
690     Обновляет SlopeThisSample операцией += с Lagrangian * KneePoints[1].Y
691   Операция — ;
693   Объявляет — float OutputGainDb = SlopeThisSample * (ThresholdDb - InEnvFollowerDb);
695   Если (ProcessingMode == EDynamicsProcessingMode::UpwardsCompressor)
698     Записывает в OutputGainDb значение FMath::Clamp(OutputGainDb, 0.f, UpwardsCompressionMaxGain)
699     Записывает в InEnvFollowerDbOutGain[SampleIndex] значение ConvertToLinear(OutputGainDb)
701   Иначе
703     Записывает в InEnvFollowerDbOutGain[SampleIndex] значение OutputGainDb > -UE_SMALL_NUMBER ? 1.0f : ConvertToLinear(OutputGainDb)
```

<a id="sym-1550869"></a>

## Audio::FDynamicsProcessor::GetNumDelayFrames

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 708 · function

```
int32 Audio::FDynamicsProcessor::GetNumDelayFrames() const
```

AST с фрагментами · строки 708–712

```
710 Вызывает checkf(LookaheadDelayMsec <= MaxLookaheadMsec, TEXT("An lookahead delay of %fms exceeds maximum lookahead delay of %fms"), LookaheadDelayMsec, MaxLookaheadMsec)
711 Возвращает FMath::Max(0, FMath::CeilToInt(LookaheadDelayMsec * SampleRate / 1000.0f))
```

<a id="sym-1550870"></a>

## Audio::FDynamicsProcessor::CalculateSlope

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 714 · function

```
void Audio::FDynamicsProcessor::CalculateSlope()
```

AST · строки 714–747

```
716 Записывает в SlopeFactor значение 0.0f
718 Выбор ветви — switch (ProcessingMode)
720   Ветка default
725   Ветка EDynamicsProcessingMode::UpwardsCompressor
726   Ветка EDynamicsProcessingMode::Compressor
727     Записывает в SlopeFactor значение 1.0f - 1.0f / Ratio
728     Выходит из ближайшего цикла или switch — break;
731   Ветка EDynamicsProcessingMode::Limiter
732     Записывает в SlopeFactor значение 1.0f
733     Выходит из ближайшего цикла или switch — break;
737   Ветка EDynamicsProcessingMode::Expander
738     Записывает в SlopeFactor значение 1.0f / Ratio - 1.0f
739     Выходит из ближайшего цикла или switch — break;
742   Ветка EDynamicsProcessingMode::Gate
743     Записывает в SlopeFactor значение -1.0f
744     Выходит из ближайшего цикла или switch — break;
746 Вызывает CalculateKnee()
```

<a id="sym-1550871"></a>

## Audio::FDynamicsProcessor::CalculateKnee

Source/Runtime/SignalProcessing/Private/DynamicsProcessor.cpp, строка 749 · function

```
void Audio::FDynamicsProcessor::CalculateKnee()
```

AST · строки 749–771

```
752 Записывает в KneePoints[0].X значение ThresholdDb - HalfKneeBandwidthDb
753 Записывает в KneePoints[1].X значение FMath::Min(ThresholdDb + HalfKneeBandwidthDb, 0.0f)
755 Записывает в KneePoints[0].Y значение 0.0f
756 Записывает в KneePoints[1].Y значение SlopeFactor
761 Записывает в Denominator0Minus1 значение KneePoints[0].X - KneePoints[1].X
762 Если (FMath::Abs(Denominator0Minus1) < UE_SMALL_NUMBER)
764   Записывает в Denominator0Minus1 значение UE_SMALL_NUMBER
766 Записывает в Denominator1Minus0 значение KneePoints[1].X - KneePoints[0].X
767 Если (FMath::Abs(Denominator1Minus0) < UE_SMALL_NUMBER)
769   Записывает в Denominator1Minus0 значение UE_SMALL_NUMBER
```

<a id="sym-1550872"></a>

## Audio::FEqualizer::FEqualizer

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 8 · function

```
Audio::FEqualizer::FEqualizer()
```

AST · строки 8–11

```
9 Инициализирует — : NumChannels(0)
10 Пустое тело функции.
```

<a id="sym-1550873"></a>

## Audio::FEqualizer::~FEqualizer

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 13 · function

```
Audio::FEqualizer::~FEqualizer()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1550874"></a>

## Audio::FEqualizer::Init

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 17 · function

```
void Audio::FEqualizer::Init(const float InSampleRate,const int32 InNumBands,const int32 InNumChannels)
```

AST · строки 17–30

```
19 Записывает в NumChannels значение InNumChannels
21 Вызывает WorkBuffer.SetNum(InNumChannels)
23 Вызывает FilterBands.SetNum(InNumBands)
25 Перебор — for (FBiquadFilter& Filter : FilterBands)
27   Вызывает Filter.Init(InSampleRate, InNumChannels, EBiquadFilter::ParametricEQ, 500.0f, 1.0f, 0.0f)
```

<a id="sym-1550875"></a>

## Audio::FEqualizer::SetBandEnabled

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 32 · function

```
void Audio::FEqualizer::SetBandEnabled(const int32 InBand,const bool bInEnabled)
```

AST · строки 32–35

```
34 Вызывает FilterBands[InBand].SetEnabled(bInEnabled)
```

<a id="sym-1550876"></a>

## Audio::FEqualizer::SetBandParams

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 37 · function

```
void Audio::FEqualizer::SetBandParams(const int32 InBand,const float InFrequency,const float InBandwidth,const float InGainDB)
```

AST · строки 37–40

```
39 Вызывает FilterBands[InBand].SetParams(EBiquadFilter::ParametricEQ, InFrequency, InBandwidth, InGainDB)
```

<a id="sym-1550877"></a>

## Audio::FEqualizer::SetBandFrequency

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 42 · function

```
void Audio::FEqualizer::SetBandFrequency(const int32 InBand,const float InFrequency)
```

AST · строки 42–45

```
44 Вызывает FilterBands[InBand].SetFrequency(InFrequency)
```

<a id="sym-1550878"></a>

## Audio::FEqualizer::SetBandBandwidth

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 47 · function

```
void Audio::FEqualizer::SetBandBandwidth(const int32 InBand,const float InBandwidth)
```

AST · строки 47–50

```
49 Вызывает FilterBands[InBand].SetBandwidth(InBandwidth)
```

<a id="sym-1550879"></a>

## Audio::FEqualizer::SetBandGainDB

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 52 · function

```
void Audio::FEqualizer::SetBandGainDB(const int32 InBand,const float InGainDB)
```

AST · строки 52–55

```
54 Вызывает FilterBands[InBand].SetGainDB(InGainDB)
```

<a id="sym-1550880"></a>

## Audio::FEqualizer::ProcessAudioFrame

Source/Runtime/SignalProcessing/Private/EQ.cpp, строка 57 · function

```
void Audio::FEqualizer::ProcessAudioFrame(const float * InAudio,float * OutAudio)
```

AST · строки 57–86

```
59 Если (NumChannels < 1)
61   Завершает вызов без значения
65 Вызывает FMemory::Memcpy(OutAudio, InAudio, sizeof(float) * NumChannels)
68 Объявляет — float* WorkInput = OutAudio;
69 Объявляет — float* WorkOutput = WorkBuffer.GetData();
71 Перебор — for (FBiquadFilter& Filter : FilterBands)
73   Вызывает Filter.ProcessAudioFrame(WorkInput, WorkOutput)
76   Вызывает Swap<float*>(WorkInput, WorkOutput)
79 Если (WorkInput != OutAudio)
84   Вызывает FMemory::Memcpy(OutAudio, WorkInput, sizeof(float) * NumChannels)
```

<a id="sym-1550881"></a>

## Audio::EarlyReflectionsPrivate::NormalizedLinearToLog

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 10 · function

```
float Audio::EarlyReflectionsPrivate::NormalizedLinearToLog(float InLinear)
```

AST · строки 10–17

```
12 Вызывает check(InLinear >= 0.f)
13 Вызывает check(InLinear <= 1.f)
15 Объявляет — static const float InvLn2 = 1.f / FMath::Loge(2.f);
16 Возвращает FMath::Loge(1.f + InLinear) * InvLn2
```

<a id="sym-1550882"></a>

## Audio::FEarlyReflectionsFastSettings::FEarlyReflectionsFastSettings

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 20 · function

```
Audio::FEarlyReflectionsFastSettings::FEarlyReflectionsFastSettings()
```

AST · строки 20–26

```
21 Инициализирует — : Gain(1.0f) , PreDelayMsec(0.0f) , Bandwidth(0.8f) , Decay(0.5f) , Absorption(0.7f)
26 Пустое тело функции.
```

<a id="sym-1550883"></a>

## Audio::FEarlyReflectionsFastSettings::operator ==

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 28 · function

```
bool Audio::FEarlyReflectionsFastSettings::operator ==(const FEarlyReflectionsFastSettings & Other) const
```

AST · строки 28–37

```
30 Объявляет — bool bIsEqual = ( (Other.Gain == Gain) && (Other.PreDelayMsec == PreDelayMsec) && (Other.Bandwidth == Bandwidth) && (Other.Decay == Decay) && (Other.Absorption == Absorption));
36 Возвращает bIsEqual
```

<a id="sym-1550884"></a>

## Audio::FEarlyReflectionsFastSettings::operator !=

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 39 · function

```
bool Audio::FEarlyReflectionsFastSettings::operator !=(const FEarlyReflectionsFastSettings & Other) const
```

AST · строки 39–42

```
41 Возвращает !(*this == Other)
```

<a id="sym-1550885"></a>

## Audio::FEarlyReflectionsFast::FEarlyReflectionsFast

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 57 · function

```
Audio::FEarlyReflectionsFast::FEarlyReflectionsFast(float InSampleRate,int32 InMaxNumInternalBufferSamples,const FEarlyReflectionsFastSettings & InSettings)
```

AST · строки 57–71

```
58 Инициализирует — : Settings(InSettings), SampleRate(InSampleRate), LeftFDN(InMaxNumInternalBufferSamples, FFDNDelaySettings::DefaultLeftDelays(InSampleRate)), RightFDN(InMaxNumInternalBufferSamples, FFDNDelaySettings::DefaultRightDelays(InSampleRate)), LeftPreDelay((int32)InSampleRate * 2.0f, 0, InMaxNumInternalBufferSamples), RightPreDelay((int32)InSampleRate * 2.0f, 0, InMaxNumInternalBufferSamples)
66 Записывает в LeftCoefficients.InputScale значение 0.25f
67 Записывает в RightCoefficients.InputScale значение 0.25f
69 Вызывает ClampSettings(Settings)
70 Вызывает ApplySettings()
```

<a id="sym-1550886"></a>

## Audio::FEarlyReflectionsFast::~FEarlyReflectionsFast

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 73 · function

```
Audio::FEarlyReflectionsFast::~FEarlyReflectionsFast()
```

AST · строки 73–75

```
74 Пустое тело функции.
```

<a id="sym-1550887"></a>

## Audio::FEarlyReflectionsFast::ClampSettings

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 77 · function

```
void Audio::FEarlyReflectionsFast::ClampSettings(FEarlyReflectionsFastSettings & InOutSettings)
```

AST · строки 77–99

```
79 Записывает в InOutSettings.Gain значение FMath::Clamp( InOutSettings.Gain, FEarlyReflectionsFast::MinGain, FEarlyReflectionsFast::MaxGain)
83 Записывает в InOutSettings.PreDelayMsec значение FMath::Clamp( InOutSettings.PreDelayMsec, FEarlyReflectionsFast::MinPreDelay, FEarlyReflectionsFast::MaxPreDelay)
87 Записывает в InOutSettings.Bandwidth значение FMath::Clamp( InOutSettings.Bandwidth, FEarlyReflectionsFast::MinBandwidth, FEarlyReflectionsFast::MaxBandwidth)
91 Записывает в InOutSettings.Decay значение FMath::Clamp( InOutSettings.Decay, FEarlyReflectionsFast::MinDecay, FEarlyReflectionsFast::MaxDecay)
95 Записывает в InOutSettings.Absorption значение FMath::Clamp( InOutSettings.Absorption, FEarlyReflectionsFast::MinAbsorption, FEarlyReflectionsFast::MaxAbsorption)
```

<a id="sym-1550888"></a>

## Audio::FEarlyReflectionsFast::SetSettings

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 101 · function

```
void Audio::FEarlyReflectionsFast::SetSettings(const FEarlyReflectionsFastSettings & InSettings)
```

AST · строки 101–106

```
103 Записывает в Settings значение InSettings
104 Вызывает ClampSettings(Settings)
105 Вызывает ApplySettings()
```

<a id="sym-1550889"></a>

## Audio::FEarlyReflectionsFast::ApplySettings

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 108 · function

```
void Audio::FEarlyReflectionsFast::ApplySettings()
```

AST · строки 108–156

```
110 Объявляет — using namespace EarlyReflectionsPrivate;
112 Объявляет — int32 DelaySamples = (int32)SampleRate * Settings.PreDelayMsec / 1000.0f;
113 Вызывает LeftPreDelay.SetDelayLengthSamples(DelaySamples)
114 Вызывает RightPreDelay.SetDelayLengthSamples(DelaySamples)
117 Объявляет — const float LPFG = NormalizedLinearToLog(Settings.Bandwidth);
119 Вызывает LeftInputLPF.SetG(LPFG)
120 Вызывает RightInputLPF.SetG(LPFG)
122 Записывает в LeftCoefficients.LPFB[0] значение FMath::Min(Settings.Absorption + 0.1f, 0.9999f)
123 Записывает в LeftCoefficients.LPFB[1] значение FMath::Min(Settings.Absorption - 0.12f, 0.9999f)
124 Записывает в LeftCoefficients.LPFB[2] значение FMath::Min(Settings.Absorption + 0.08f, 0.9999f)
125 Записывает в LeftCoefficients.LPFB[3] значение FMath::Min(Settings.Absorption - 0.07f, 0.9999f)
126 Записывает в LeftCoefficients.LPFA[0] значение 1.0f - LeftCoefficients.LPFB[0]
127 Записывает в LeftCoefficients.LPFA[1] значение 1.0f - LeftCoefficients.LPFB[1]
128 Записывает в LeftCoefficients.LPFA[2] значение 1.0f - LeftCoefficients.LPFB[2]
129 Записывает в LeftCoefficients.LPFA[3] значение 1.0f - LeftCoefficients.LPFB[3]
130 Записывает в LeftCoefficients.APFG[0] значение 0.1f
131 Записывает в LeftCoefficients.APFG[1] значение 0.2f
132 Записывает в LeftCoefficients.APFG[2] значение 0.3f
133 Записывает в LeftCoefficients.APFG[3] значение 0.4f
135 Записывает в RightCoefficients.LPFB[0] значение FMath::Min(Settings.Absorption + 0.17f, 0.999f)
136 Записывает в RightCoefficients.LPFB[1] значение FMath::Min(Settings.Absorption - 0.07f, 0.999f)
137 Записывает в RightCoefficients.LPFB[2] значение FMath::Min(Settings.Absorption + 0.05f, 0.999f)
138 Записывает в RightCoefficients.LPFB[3] значение FMath::Min(Settings.Absorption - 0.11f, 0.999f)
139 Записывает в RightCoefficients.LPFA[0] значение 1.0f - RightCoefficients.LPFB[0]
140 Записывает в RightCoefficients.LPFA[1] значение 1.0f - RightCoefficients.LPFB[1]
141 Записывает в RightCoefficients.LPFA[2] значение 1.0f - RightCoefficients.LPFB[2]
142 Записывает в RightCoefficients.LPFA[3] значение 1.0f - RightCoefficients.LPFB[3]
143 Записывает в RightCoefficients.APFG[0] значение 0.1f
144 Записывает в RightCoefficients.APFG[1] значение 0.2f
145 Записывает в RightCoefficients.APFG[2] значение 0.3f
146 Записывает в RightCoefficients.APFG[3] значение 0.4f
150 Объявляет — float Feedback = (1.0f - Settings.Decay) * 0.5f;
151 Записывает в LeftCoefficients.Feedback значение Feedback
152 Записывает в RightCoefficients.Feedback значение Feedback
154 Вызывает LeftFDN.SetCoefficients(LeftCoefficients)
155 Вызывает RightFDN.SetCoefficients(RightCoefficients)
```

<a id="sym-1550890"></a>

## Audio::FEarlyReflectionsFast::ProcessAudio

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 158 · function

```
void Audio::FEarlyReflectionsFast::ProcessAudio(const FAlignedFloatBuffer & InSamples,const int32 InNumChannels,FAlignedFloatBuffer & OutLeftSamples,FAlignedFloatBuffer & OutRightSamples)
```

AST · строки 158–222

```
160 Вызывает checkf((InNumChannels == 1) || (InNumChannels == 2), TEXT("EarlyReflections only supports one or two channel input samples."))
162 Объявляет — const int32 InNum = InSamples.Num();
163 Объявляет — const int32 InNumFrames = InNum / InNumChannels;
166 Вызывает LeftInputBuffer.Reset(InNumFrames)
167 Вызывает LeftWorkBufferA.Reset(InNumFrames)
168 Вызывает LeftWorkBufferB.Reset(InNumFrames)
169 Вызывает RightInputBuffer.Reset(InNumFrames)
170 Вызывает RightWorkBufferA.Reset(InNumFrames)
171 Вызывает RightWorkBufferB.Reset(InNumFrames)
173 Вызывает LeftInputBuffer.AddUninitialized(InNumFrames)
174 Вызывает LeftWorkBufferA.AddUninitialized(InNumFrames)
175 Вызывает LeftWorkBufferB.AddUninitialized(InNumFrames)
176 Вызывает RightInputBuffer.AddUninitialized(InNumFrames)
177 Вызывает RightWorkBufferA.AddUninitialized(InNumFrames)
178 Вызывает RightWorkBufferB.AddUninitialized(InNumFrames)
181 Вызывает OutLeftSamples.Reset(InNumFrames)
182 Вызывает OutRightSamples.Reset(InNumFrames)
184 Вызывает OutLeftSamples.AddUninitialized(InNumFrames)
185 Вызывает OutRightSamples.AddUninitialized(InNumFrames)
187 Если (1 == InNumChannels)
190   Вызывает FMemory::Memcpy(LeftInputBuffer.GetData(), InSamples.GetData(), sizeof(float) * InNumFrames)
191   Вызывает FMemory::Memcpy(RightInputBuffer.GetData(), InSamples.GetData(), sizeof(float) * InNumFrames)
193 Иначе
193   Если (2 == InNumChannels)
195     Вызывает BufferDeinterleave2ChannelFast(InSamples, LeftInputBuffer, RightInputBuffer)
197   Иначе
200     Вызывает FMemory::Memset(OutLeftSamples.GetData(), 0, sizeof(float) * InNumFrames)
201     Вызывает FMemory::Memset(OutRightSamples.GetData(), 0, sizeof(float) * InNumFrames)
202     Завершает вызов без значения
206 Вызывает LeftPreDelay.ProcessAudio(LeftInputBuffer, LeftWorkBufferB)
207 Вызывает RightPreDelay.ProcessAudio(RightInputBuffer, RightWorkBufferB)
210 Вызывает LeftInputLPF.ProcessAudio(LeftWorkBufferB, LeftWorkBufferA)
211 Вызывает RightInputLPF.ProcessAudio(RightWorkBufferB, RightWorkBufferA)
214 Вызывает LeftFDN.ProcessAudio(LeftWorkBufferA, OutLeftSamples)
215 Вызывает RightFDN.ProcessAudio(RightWorkBufferA, OutRightSamples)
217 Объявляет — const float OneMinusGain = 1.0 - Settings.Gain;
220 Вызывает ArrayMultiplyByConstantInPlace(OutLeftSamples, Settings.Gain)
221 Вызывает ArrayMultiplyByConstantInPlace(OutRightSamples, Settings.Gain)
```

<a id="sym-1550891"></a>

## Audio::FEarlyReflectionsFast::FlushAudio

Source/Runtime/SignalProcessing/Private/EarlyReflectionsFast.cpp, строка 224 · function

```
void Audio::FEarlyReflectionsFast::FlushAudio()
```

AST · строки 224–237

```
227 Вызывает LeftPreDelay.Reset()
228 Вызывает RightPreDelay.Reset()
231 Вызывает LeftInputLPF.FlushAudio()
232 Вызывает RightInputLPF.FlushAudio()
235 Вызывает LeftFDN.FlushAudio()
236 Вызывает RightFDN.FlushAudio()
```

<a id="sym-1550892"></a>

## Audio::FEnvelope::FEnvelope

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 8 · function

```
Audio::FEnvelope::FEnvelope()
```

AST · строки 8–30

```
9 Инициализирует — : VoiceId(0) , CurrentEnvelopeValue(0.0f) , CurrentEnvelopeBiasValue(0.0f) , SampleRate(44100.0f) , AttackTimeMSec(100.0f) , DecayTimeMsec(100.0f) , SustainGain(0.7f) , ReleaseTimeMsec(2000.0f) , ShutdownTimeMsec(10.0f) , ShutdownDelta(0.0f) , Depth(1.0f) , BiasDepth(1.0f) , CurrentState(EEnvelopeState::Off) , ModMatrix(nullptr) , bIsSimulatingAnalog(true) , bIsLegatoMode(false) , bIsRetriggerMode(false) , bChanged(true) , bInvert(false) , bBiasInvert(false)
29 Пустое тело функции.
```

<a id="sym-1550893"></a>

## Audio::FEnvelope::~FEnvelope

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 32 · function

```
Audio::FEnvelope::~FEnvelope()
```

AST · строки 32–34

```
33 Пустое тело функции.
```

<a id="sym-1550894"></a>

## Audio::FEnvelope::Init

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 36 · function

```
void Audio::FEnvelope::Init(const float InSampleRate,const int32 InVoiceId,FModulationMatrix * InModMatrix,const bool bInSimulateAnalog)
```

AST · строки 36–54

```
38 Записывает в VoiceId значение InVoiceId
39 Записывает в SampleRate значение InSampleRate
40 Вызывает SetSimulateAnalog(bInSimulateAnalog)
41 Записывает в bChanged значение true
43 Записывает в ModMatrix значение InModMatrix
44 Если (ModMatrix)
46   Записывает в EnvSource значение ModMatrix->CreatePatchSource(VoiceId)
47   Записывает в BiasedEnvSource значение ModMatrix->CreatePatchSource(VoiceId)
49   Ветка препроцессора — #if MOD_MATRIX_DEBUG_NAMES
50     Записывает в EnvSource.Name значение TEXT("EnvSource")
51     Записывает в BiasedEnvSource.Name значение TEXT("BiasedEnvSource")
```

<a id="sym-1550895"></a>

## Audio::FEnvelope::GetState

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 56 · function

```
FEnvelope::EEnvelopeState Audio::FEnvelope::GetState() const
```

AST · строки 56–59

```
58 Возвращает CurrentState
```

<a id="sym-1550896"></a>

## Audio::FEnvelope::SetSimulateAnalog

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 61 · function

```
void Audio::FEnvelope::SetSimulateAnalog(const bool bInSimulatingAnalog)
```

AST · строки 61–65

```
63 Записывает в bIsSimulatingAnalog значение bInSimulatingAnalog
64 Записывает в bChanged значение true
```

<a id="sym-1550897"></a>

## Audio::FEnvelope::Start

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 67 · function

```
void Audio::FEnvelope::Start()
```

AST · строки 67–82

```
69 Записывает в bCurrentCycleIsADOnly значение SustainGain <= SMALL_NUMBER
72 Если (bIsLegatoMode && CurrentState != EEnvelopeState::Off && CurrentState != EEnvelopeState::Release)
74   Завершает вызов без значения
78 Вызывает Reset()
81 Записывает в CurrentState значение FEnvelope::EEnvelopeState::Attack
```

<a id="sym-1550898"></a>

## Audio::FEnvelope::StartLegato

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 85 · function

```
void Audio::FEnvelope::StartLegato(const float InNewDepth)
```

AST · строки 85–161

```
88 Если (Depth <= SMALL_NUMBER && InNewDepth <= SMALL_NUMBER)
90   Завершает вызов без значения
93 Записывает в bCurrentCycleIsADOnly значение SustainGain <= SMALL_NUMBER
95 Выбор ветви — switch (CurrentState)
97   Ветка EEnvelopeState::Attack
99     Если (InNewDepth > Depth)
101       Обновляет CurrentEnvelopeValue операцией *= с Depth / InNewDepth
102       Записывает в Depth значение InNewDepth
104       Записывает в bChanged значение true
107     Выходит из ближайшего цикла или switch — break;
109   Ветка EEnvelopeState::Decay
111     Если (InNewDepth > Depth * CurrentEnvelopeValue)
113       Записывает в CurrentState значение EEnvelopeState::Attack
116     Обновляет CurrentEnvelopeValue операцией *= с Depth / InNewDepth
117     Записывает в Depth значение InNewDepth
119     Записывает в bChanged значение true
121     Выходит из ближайшего цикла или switch — break;
123   Ветка EEnvelopeState::Sustain
126     Если (InNewDepth > Depth * SustainGain)
128       Обновляет CurrentEnvelopeValue операцией *= с Depth / InNewDepth
129       Записывает в Depth значение InNewDepth
130       Записывает в CurrentState значение EEnvelopeState::Attack
133     Записывает в bChanged значение true
135     Выходит из ближайшего цикла или switch — break;
137   Ветка EEnvelopeState::Release
140     Записывает в CurrentState значение EEnvelopeState::Attack
142     Если (InNewDepth < Depth * CurrentEnvelopeValue)
144       Записывает в CurrentState значение EEnvelopeState::Decay
147     Обновляет CurrentEnvelopeValue операцией *= с Depth / InNewDepth
148     Записывает в Depth значение InNewDepth
150     Записывает в bChanged значение true
152     Выходит из ближайшего цикла или switch — break;
154   Ветка default
157     Записывает в Depth значение InNewDepth
158     Вызывает Start()
```

<a id="sym-1550899"></a>

## Audio::FEnvelope::Stop

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 163 · function

```
void Audio::FEnvelope::Stop()
```

AST · строки 163–180

```
165 Если (CurrentEnvelopeValue == 0.0f)
168   Записывает в CurrentState значение EEnvelopeState::Off
170 Иначе
170   Если (!bCurrentCycleIsADOnly)
173     Записывает в CurrentState значение EEnvelopeState::Release
175   Иначе
175     Если (CurrentState == EEnvelopeState::Attack)
178       Записывает в CurrentState значение EEnvelopeState::Decay
```

<a id="sym-1550900"></a>

## Audio::FEnvelope::Shutdown

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 182 · function

```
void Audio::FEnvelope::Shutdown()
```

AST · строки 182–201

```
184 Если (bIsLegatoMode)
186   Завершает вызов без значения
190 Если (CurrentEnvelopeValue == 0.0f)
192   Записывает в CurrentState значение EEnvelopeState::Off
194 Иначе
197   Записывает в CurrentState значение EEnvelopeState::Shutdown
199   Записывает в ShutdownDelta значение -(1000.0f * CurrentEnvelopeValue) / ShutdownTimeMsec / SampleRate
```

<a id="sym-1550901"></a>

## Audio::FEnvelope::Kill

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 203 · function

```
void Audio::FEnvelope::Kill()
```

Выполняет присваивание CurrentState из EEnvelopeState::Off. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 203–206

```
205 Записывает в CurrentState значение EEnvelopeState::Off
```

<a id="sym-1550902"></a>

## Audio::FEnvelope::IsDone

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 208 · function

```
bool Audio::FEnvelope::IsDone() const
```

Результат определяет оператор == для левого операнда CurrentState и правого операнда EEnvelopeState::Off.

AST · строки 208–211

```
210 Возвращает CurrentState == EEnvelopeState::Off
```

<a id="sym-1550903"></a>

## Audio::FEnvelope::Reset

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 213 · function

```
void Audio::FEnvelope::Reset()
```

AST · строки 213–229

```
216 Записывает в CurrentState значение EEnvelopeState::Off
219 Вызывает SetSimulateAnalog(bIsSimulatingAnalog)
221 Записывает в bChanged значение true
225 Если (bIsRetriggerMode)
227   Записывает в CurrentEnvelopeValue значение 0.0f
```

<a id="sym-1550904"></a>

## Audio::FEnvelope::Update

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 231 · function

```
void Audio::FEnvelope::Update()
```

AST · строки 231–266

```
233 Если (bChanged)
235   Записывает в bChanged значение false
237   Если (bIsSimulatingAnalog)
242     Записывает в AttackData.TCO значение FMath::Exp(-1.5f)
243     Записывает в DecayData.TCO значение FMath::Exp(-4.95f)
245   Иначе
247     Записывает в AttackData.TCO значение 0.99999f
248     Записывает в DecayData.TCO значение FMath::Exp(-11.05f)
251   Записывает в ReleaseData.TCO значение DecayData.TCO
253   Записывает в AttackData.TimeSamples значение 0.001f * SampleRate * AttackTimeMSec
253   Операция — ;
254   Записывает в DecayData.TimeSamples значение 0.001f * SampleRate * DecayTimeMsec
255   Записывает в ReleaseData.TimeSamples значение 0.001f * SampleRate * ReleaseTimeMsec
257   Записывает в AttackData.Coefficient значение FMath::Exp(-FMath::Loge((1.0f + AttackData.TCO) / AttackData.TCO) / AttackData.TimeSamples)
258   Записывает в AttackData.Offset значение (1.0f + AttackData.TCO) * (1.0f - AttackData.Coefficient)
260   Записывает в DecayData.Coefficient значение FMath::Exp(-FMath::Loge((1.0f + DecayData.TCO) / DecayData.TCO) / DecayData.TimeSamples)
261   Записывает в DecayData.Offset значение (bCurrentCycleIsADOnly? 0.0f : SustainGain - DecayData.TCO)*(1.0f - DecayData.Coefficient)
263   Записывает в ReleaseData.Coefficient значение FMath::Exp(-FMath::Loge((1.0f + ReleaseData.TCO) / ReleaseData.TCO) / ReleaseData.TimeSamples)
264   Записывает в ReleaseData.Offset значение -ReleaseData.TCO*(1.0f - ReleaseData.Coefficient)
```

<a id="sym-1550905"></a>

## Audio::FEnvelope::Generate

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 268 · function

```
float Audio::FEnvelope::Generate(float * BiasedOutput)
```

AST · строки 268–383

```
271 Вызывает Update()
274 Выбор ветви — switch (CurrentState)
276   Ветка EEnvelopeState::Off
278     Если (bIsRetriggerMode)
280       Записывает в CurrentEnvelopeValue значение 0.0f
283     Выходит из ближайшего цикла или switch — break;
285   Ветка EEnvelopeState::Attack
287     Записывает в CurrentEnvelopeValue значение AttackData.Offset + CurrentEnvelopeValue * AttackData.Coefficient
288     Если (CurrentEnvelopeValue >= 1.0f || AttackTimeMSec <= 0.0f)
290       Записывает в CurrentEnvelopeValue значение 1.0f
291       Записывает в CurrentState значение EEnvelopeState::Decay
292       Выходит из ближайшего цикла или switch — break;
295     Выходит из ближайшего цикла или switch — break;
297   Ветка EEnvelopeState::Decay
300     Записывает в CurrentEnvelopeValue значение DecayData.Offset + CurrentEnvelopeValue * DecayData.Coefficient
301     Если ((CurrentEnvelopeValue <= SustainGain) || DecayTimeMsec <= 0.0f)
304       Если (!bCurrentCycleIsADOnly)
306         Записывает в CurrentEnvelopeValue значение SustainGain
307         Записывает в CurrentState значение EEnvelopeState::Sustain
308         Выходит из ближайшего цикла или switch — break;
310       Иначе
310         Если (CurrentEnvelopeValue <= SMALL_NUMBER)
312           Записывает в CurrentState значение EEnvelopeState::Off
316     Выходит из ближайшего цикла или switch — break;
318   Ветка EEnvelopeState::Sustain
321     Записывает в CurrentEnvelopeValue значение SustainGain
323     Если (bCurrentCycleIsADOnly && SustainGain <= SMALL_NUMBER)
326       Записывает в CurrentState значение EEnvelopeState::Off
329     Выходит из ближайшего цикла или switch — break;
331   Ветка EEnvelopeState::Release
333     Записывает в CurrentEnvelopeValue значение ReleaseData.Offset + CurrentEnvelopeValue * ReleaseData.Coefficient
334     Если (CurrentEnvelopeValue <= 0.0f || ReleaseTimeMsec <= 0.0f || SustainGain <= SMALL_NUMBER)
336       Записывает в CurrentEnvelopeValue значение 0.0f
337       Записывает в CurrentState значение EEnvelopeState::Off
338       Выходит из ближайшего цикла или switch — break;
341     Выходит из ближайшего цикла или switch — break;
343   Ветка EEnvelopeState::Shutdown
345     Если (bIsRetriggerMode)
347       Обновляет CurrentEnvelopeValue операцией += с ShutdownDelta
348       Если (CurrentEnvelopeValue <= 0)
350         Записывает в CurrentState значение EEnvelopeState::Off
351         Записывает в CurrentEnvelopeValue значение 0.0f
352         Выходит из ближайшего цикла или switch — break;
355     Иначе
357       Записывает в CurrentState значение EEnvelopeState::Off
360     Выходит из ближайшего цикла или switch — break;
364 Объявляет — float CurrentBiasedOutput = bBiasInvert ? 1.0f - CurrentEnvelopeValue : CurrentEnvelopeValue;
365 Обновляет CurrentBiasedOutput операцией -= с SustainGain
366 Обновляет CurrentBiasedOutput операцией *= с BiasDepth
368 Объявляет — float OutputEnvValue = bInvert ? 1.0f - CurrentEnvelopeValue : CurrentEnvelopeValue;
369 Обновляет OutputEnvValue операцией *= с Depth
371 Если (BiasedOutput)
373   Записывает в *BiasedOutput значение CurrentBiasedOutput
376 Если (ModMatrix)
378   Вызывает ModMatrix->SetSourceValue(VoiceId, EnvSource, OutputEnvValue)
379   Вызывает ModMatrix->SetSourceValue(VoiceId, BiasedEnvSource, CurrentBiasedOutput)
382 Возвращает OutputEnvValue
```

<a id="sym-1550906"></a>

## Audio::FEnvelope::SetAttackTime

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 385 · function

```
void Audio::FEnvelope::SetAttackTime(const float InAttackTimeMsec)
```

AST · строки 385–389

```
387 Обновляет bChanged операцией |= с !FMath::IsNearlyEqual(AttackTimeMSec, InAttackTimeMsec)
388 Записывает в AttackTimeMSec значение InAttackTimeMsec
```

<a id="sym-1550907"></a>

## Audio::FEnvelope::SetDecayTime

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 391 · function

```
void Audio::FEnvelope::SetDecayTime(const float InDecayTimeMsec)
```

AST · строки 391–395

```
393 Обновляет bChanged операцией |= с !FMath::IsNearlyEqual(DecayTimeMsec, InDecayTimeMsec)
394 Записывает в DecayTimeMsec значение InDecayTimeMsec
```

<a id="sym-1550908"></a>

## Audio::FEnvelope::SetSustainGain

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 397 · function

```
void Audio::FEnvelope::SetSustainGain(const float InSustainGain)
```

AST · строки 397–401

```
399 Обновляет bChanged операцией |= с !FMath::IsNearlyEqual(SustainGain, InSustainGain)
400 Записывает в SustainGain значение InSustainGain
```

<a id="sym-1550909"></a>

## Audio::FEnvelope::SetReleaseTime

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 403 · function

```
void Audio::FEnvelope::SetReleaseTime(const float InReleaseTimeMsec)
```

AST · строки 403–407

```
405 Обновляет bChanged операцией |= с !FMath::IsNearlyEqual(ReleaseTimeMsec, InReleaseTimeMsec)
406 Записывает в ReleaseTimeMsec значение InReleaseTimeMsec
```

<a id="sym-1550910"></a>

## Audio::FEnvelope::SetInvert

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 409 · function

```
void Audio::FEnvelope::SetInvert(const bool bInInvert)
```

Выполняет присваивание bInvert из bInInvert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 409–412

```
411 Записывает в bInvert значение bInInvert
```

<a id="sym-1550911"></a>

## Audio::FEnvelope::SetBiasInvert

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 414 · function

```
void Audio::FEnvelope::SetBiasInvert(const bool bInBiasInvert)
```

Выполняет присваивание bBiasInvert из bInBiasInvert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 414–417

```
416 Записывает в bBiasInvert значение bInBiasInvert
```

<a id="sym-1550912"></a>

## Audio::FEnvelope::SetDepth

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 419 · function

```
void Audio::FEnvelope::SetDepth(const float InDepth)
```

Выполняет присваивание Depth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 419–422

```
421 Записывает в Depth значение InDepth
```

<a id="sym-1550913"></a>

## Audio::FEnvelope::SetBiasDepth

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 424 · function

```
void Audio::FEnvelope::SetBiasDepth(const float InDepth)
```

Выполняет присваивание BiasDepth из InDepth. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 424–427

```
426 Записывает в BiasDepth значение InDepth
```

<a id="sym-1550914"></a>

## Audio::FADEnvelope::Init

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 429 · function

```
void Audio::FADEnvelope::Init(int32 InSampleRate)
```

AST · строки 429–434

```
431 Записывает в SampleRate значение (float)InSampleRate
432 Вызывает SetAttackTimeSeconds(AttackTimeSeconds)
433 Вызывает SetDecayTimeSeconds(DecayTimeSeconds)
```

<a id="sym-1550915"></a>

## Audio::FADEnvelope::SetAttackTimeSeconds

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 437 · function

```
void Audio::FADEnvelope::SetAttackTimeSeconds(float InAttackTimeSeconds)
```

AST · строки 437–441

```
439 Записывает в AttackTimeSeconds значение FMath::Max(0.0f, InAttackTimeSeconds)
440 Записывает в AttackSampleCount значение SampleRate * AttackTimeSeconds
```

<a id="sym-1550916"></a>

## Audio::FADEnvelope::SetDecayTimeSeconds

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 443 · function

```
void Audio::FADEnvelope::SetDecayTimeSeconds(float InDecayTimeSeconds)
```

AST · строки 443–447

```
445 Записывает в DecayTimeSeconds значение FMath::Max(0.0f, InDecayTimeSeconds)
446 Записывает в DecaySampleCount значение SampleRate * DecayTimeSeconds
```

<a id="sym-1550917"></a>

## Audio::FADEnvelope::SetAttackCurveFactor

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 449 · function

```
void Audio::FADEnvelope::SetAttackCurveFactor(float InAttackCurveFactor)
```

AST · строки 449–452

```
451 Записывает в AttackCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, AttackCurveFactor)
```

<a id="sym-1550918"></a>

## Audio::FADEnvelope::SetDecayCurveFactor

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 454 · function

```
void Audio::FADEnvelope::SetDecayCurveFactor(float InDecayCurveFactor)
```

AST · строки 454–457

```
456 Записывает в DecayCurveFactor значение FMath::Max(KINDA_SMALL_NUMBER, InDecayCurveFactor)
```

<a id="sym-1550919"></a>

## Audio::FADEnvelope::Attack

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 459 · function

```
void Audio::FADEnvelope::Attack()
```

AST · строки 459–464

```
462 Записывает в CurrentSampleIndex значение 0
463 Записывает в StartingEnvelopeValue значение CurrentEnvelopeValue
```

<a id="sym-1550920"></a>

## Audio::FADEnvelope::GetNextEnvelopeOut

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 466 · function

```
void Audio::FADEnvelope::GetNextEnvelopeOut(int32 StartFrame,int32 EndFrame,TArray<int32> & OutFinishedFrames,Audio::AlignedFloatBuffer & OutEnvelope)
```

AST · строки 466–524

```
468 Если (CurrentSampleIndex == INDEX_NONE)
470   Завершает вызов без значения
473 Объявляет — float* OutEnvPtr = OutEnvelope.GetData();
474 Объявляет — int32 FrameIndex = StartFrame;
476 Цикл — for (int32 i = StartFrame; i < EndFrame; ++i)
479   Если (CurrentSampleIndex <= AttackSampleCount)
481     Объявляет — float EnvelopeLeft = 1.0f - StartingEnvelopeValue;
482     Объявляет — float AttackFraction = (float)CurrentSampleIndex++ / AttackSampleCount;
483     Записывает в CurrentEnvelopeValue значение StartingEnvelopeValue + EnvelopeLeft * FMath::Pow(AttackFraction, AttackCurveFactor)
484     Записывает в OutEnvPtr[i] значение CurrentEnvelopeValue
486   Иначе
488     Объявляет — int32 TotalSampleCount = AttackSampleCount + DecaySampleCount;
491     Если (CurrentSampleIndex < TotalSampleCount)
493       Объявляет — int32 SampleCountInDecayState = CurrentSampleIndex++ - AttackSampleCount;
494       Объявляет — float DecayFraction = (float)SampleCountInDecayState / DecaySampleCount;
495       Записывает в CurrentEnvelopeValue значение FMath::Pow(DecayFraction, DecayCurveFactor)
496       Записывает в OutEnvPtr[i] значение CurrentEnvelopeValue
499     Иначе
499       Если (bIsLooping)
501         Вызывает Attack()
503         Записывает в OutEnvPtr[i] значение 0.0f
505         Операция — CurrentSampleIndex++
507         Вызывает OutFinishedFrames.Add(i)
510       Иначе
512         Объявляет — int32 NumSamplesLeft = EndFrame - i;
513         Если (NumSamplesLeft > 0)
515           Вызывает FMemory::Memzero(&OutEnvPtr[i], sizeof(float)*NumSamplesLeft)
517         Записывает в CurrentSampleIndex значение INDEX_NONE
518         Вызывает OutFinishedFrames.Add(i)
519         Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1550921"></a>

## Audio::FADEnvelope::GetNextEnvelopeOut

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 526 · function

```
bool Audio::FADEnvelope::GetNextEnvelopeOut(float & OutEnvelope)
```

AST · строки 526–531

```
528 Объявляет — TArray<int32> OutFinishedFrames;
529 Вызывает GetNextEnvelopeOut(0, 1, OutFinishedFrames, OutEnvelope)
530 Возвращает OutFinishedFrames.Num() > 0
```

<a id="sym-1550922"></a>

## Audio::FADEnvelope::GetNextEnvelopeOut

Source/Runtime/SignalProcessing/Private/Envelope.cpp, строка 533 · function

```
void Audio::FADEnvelope::GetNextEnvelopeOut(int32 StartFrame,int32 EndFrame,TArray<int32> & OutFinishedFrames,float & OutEnvelope)
```

AST · строки 533–577

```
536 Если (StartFrame > 0 || CurrentSampleIndex == INDEX_NONE)
538   Записывает в OutEnvelope значение 0.0f
539   Завершает вызов без значения
543 Если (CurrentSampleIndex < AttackSampleCount)
545   Объявляет — float EnvelopeLeft = 1.0f - StartingEnvelopeValue;
546   Объявляет — float AttackFraction = (float)CurrentSampleIndex++ / AttackSampleCount;
548   Записывает в CurrentEnvelopeValue значение StartingEnvelopeValue + EnvelopeLeft * FMath::Pow(AttackFraction, AttackCurveFactor)
549   Записывает в OutEnvelope значение CurrentEnvelopeValue
551 Иначе
553   Объявляет — int32 TotalEnvSampleCount = (AttackSampleCount + DecaySampleCount);
556   Если (CurrentSampleIndex < TotalEnvSampleCount)
558     Объявляет — int32 SampleCountInDecayState = CurrentSampleIndex++ - AttackSampleCount;
559     Объявляет — float DecayFraction = (float)SampleCountInDecayState / DecaySampleCount;
560     Записывает в CurrentEnvelopeValue значение 1.0f - FMath::Pow(DecayFraction, DecayCurveFactor)
561     Записывает в OutEnvelope значение CurrentEnvelopeValue
564   Иначе
564     Если (bIsLooping)
566       Записывает в CurrentSampleIndex значение 0
567       Вызывает OutFinishedFrames.Add(0)
569     Иначе
572       Записывает в CurrentSampleIndex значение INDEX_NONE
573       Записывает в OutEnvelope значение 0.0f
574       Вызывает OutFinishedFrames.Add(0)
```

<a id="sym-1550923"></a>

## Audio::EnvelopeFollowerPrivate::SmoothSample

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 10 · function

```
float Audio::EnvelopeFollowerPrivate::SmoothSample(float InSample,float InPriorSmoothedSample,float InAttackSamples,float InReleaseSamples)
```

AST · строки 10–25

```
12 Объявляет — float Value = InPriorSmoothedSample;
13 Объявляет — float Diff = Value - InSample;
15 Если (Value <= InSample)
17   Записывает в Value значение (InAttackSamples * Diff) + InSample
19 Иначе
21   Записывает в Value значение (InReleaseSamples * Diff) + InSample
24 Возвращает Value
```

<a id="sym-1550924"></a>

## Audio::EnvelopeFollowerPrivate::ProcessSmoothingFixedChannels

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 28 · function

```
void Audio::EnvelopeFollowerPrivate::ProcessSmoothingFixedChannels(const float * InBuffer,const int32 InNumFrames,const float AttackSamples,const float ReleaseSamples,float * PriorEnvelopeValues)
```

AST · строки 28–51

```
30 Вызывает check(InNumFrames > 0)
31 Объявляет — float EnvelopeValues[NumChannels];
32 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
34   Записывает в EnvelopeValues[Channel] значение PriorEnvelopeValues[Channel]
37 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
39 Цикл — for (int32 Pos = 0; Pos < NumSamples; Pos += NumChannels)
41   Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
43     Записывает в EnvelopeValues[Channel] значение EnvelopeFollowerPrivate::SmoothSample(InBuffer[Pos + Channel], EnvelopeValues[Channel], AttackSamples, ReleaseSamples)
47 Цикл — for (int32 Channel = 0; Channel < NumChannels; ++Channel)
49   Записывает в PriorEnvelopeValues[Channel] значение EnvelopeValues[Channel]
```

<a id="sym-1550925"></a>

## Audio::EnvelopeFollowerPrivate::VectorReduceMax

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 56 · function

```
float Audio::EnvelopeFollowerPrivate::VectorReduceMax(const VectorRegister4Float & ABCD)
```

AST · строки 56–63

```
58 Объявляет — const VectorRegister4Float BADC = VectorSwizzle(ABCD, 1, 0, 3, 2);
59 Объявляет — const VectorRegister4Float MaxAB_MaxCD = VectorMax(ABCD, BADC);
60 Объявляет — const VectorRegister4Float MaxCD_MaxAB = VectorSwizzle(MaxAB_MaxCD, 2, 3, 0, 1);
61 Объявляет — const VectorRegister4Float MaxABCD = VectorMax(MaxAB_MaxCD, MaxCD_MaxAB);
62 Возвращает VectorGetComponent(MaxABCD, 0)
```

<a id="sym-1550926"></a>

## Audio::FAttackRelease::FAttackRelease

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 86 · function

```
Audio::FAttackRelease::FAttackRelease(float InSampleRate,float InAttackTimeMsec,float InReleaseTimeMsec,bool bInIsAnalog)
```

AST · строки 86–99

```
87 Инициализирует — : SampleRate(InSampleRate) , AttackTimeSamples(1.f) , ReleaseTimeSamples(1.f) , bIsAnalog(bInIsAnalog)
92 Если (!ensure(SampleRate > 0.f))
94   Записывает в SampleRate значение 48000.f
97 Вызывает SetAttackTime(InAttackTimeMsec)
98 Вызывает SetReleaseTime(InReleaseTimeMsec)
```

<a id="sym-1550927"></a>

## Audio::FAttackRelease::SetSampleRate

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 101 · function

```
void Audio::FAttackRelease::SetSampleRate(float InSampleRate)
```

AST · строки 101–109

```
103 Если (ensure(InSampleRate > 0.f))
105   Записывает в SampleRate значение InSampleRate
106   Вызывает SetAttackTime(AttackTimeMsec)
107   Вызывает SetReleaseTime(ReleaseTimeMsec)
```

<a id="sym-1550928"></a>

## Audio::FAttackRelease::SetAnalog

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 111 · function

```
void Audio::FAttackRelease::SetAnalog(bool bInIsAnalog)
```

AST · строки 111–116

```
113 Записывает в bIsAnalog значение bInIsAnalog
114 Вызывает SetAttackTime(AttackTimeMsec)
115 Вызывает SetReleaseTime(ReleaseTimeMsec)
```

<a id="sym-1550929"></a>

## Audio::FAttackRelease::SetAttackTime

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 118 · function

```
void Audio::FAttackRelease::SetAttackTime(float InAttackTimeMsec)
```

AST · строки 118–130

```
120 Записывает в AttackTimeMsec значение InAttackTimeMsec
121 Если (AttackTimeMsec > 0.f)
123   Объявляет — float TimeConstant = bIsAnalog ? AnalogTimeConstant : DigitalTimeConstant;
124   Записывает в AttackTimeSamples значение FMath::Exp(-1000.0f * TimeConstant / (AttackTimeMsec * SampleRate))
126 Иначе
128   Записывает в AttackTimeSamples значение 0.f
```

<a id="sym-1550930"></a>

## Audio::FAttackRelease::SetReleaseTime

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 132 · function

```
void Audio::FAttackRelease::SetReleaseTime(float InReleaseTimeMsec)
```

AST · строки 132–144

```
134 Записывает в ReleaseTimeMsec значение InReleaseTimeMsec
135 Если (ReleaseTimeMsec > 0.f)
137   Объявляет — float TimeConstant = bIsAnalog ? AnalogTimeConstant : DigitalTimeConstant;
138   Записывает в ReleaseTimeSamples значение FMath::Exp(-1000.0f * TimeConstant / (ReleaseTimeMsec * SampleRate))
140 Иначе
142   Записывает в ReleaseTimeSamples значение 0.f
```

<a id="sym-1550931"></a>

## Audio::FAttackReleaseSmoother::FAttackReleaseSmoother

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 146 · function

```
Audio::FAttackReleaseSmoother::FAttackReleaseSmoother(float InSampleRate,int32 InNumChannels,float InAttackTimeMsec,float InReleaseTimeMsec,bool bInIsAnalog)
```

AST · строки 146–151

```
147 Инициализирует — : FAttackRelease(InSampleRate, InAttackTimeMsec, InReleaseTimeMsec, bInIsAnalog) , NumChannels(0)
150 Вызывает SetNumChannels(InNumChannels)
```

<a id="sym-1550932"></a>

## Audio::FAttackReleaseSmoother::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 153 · function

```
void Audio::FAttackReleaseSmoother::ProcessAudio(const float * InBuffer,int32 InNumFrames)
```

AST · строки 153–194

```
155 Если (InNumFrames > 0)
157   Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
158   Объявляет — const float AttackSamples = GetAttackTimeSamples();
159   Объявляет — const float ReleaseSamples = GetReleaseTimeSamples();
161   Операция — #define SMOOTHER_SWITCH_CASE(NumChannels) \ case NumChannels: \ EnvelopeFollowerPrivate::ProcessSmoothingFixedChannels<NumChannels>(InBuffer, InNumFrames, AttackSamples, ReleaseSamples, PriorEnvelopeValues.GetData()); \ break
167   Выбор ветви — switch (NumChannels)
169     Вызывает SMOOTHER_SWITCH_CASE(1)
170     Вызывает SMOOTHER_SWITCH_CASE(2)
171     Вызывает SMOOTHER_SWITCH_CASE(3)
172     Вызывает SMOOTHER_SWITCH_CASE(4)
173     Вызывает SMOOTHER_SWITCH_CASE(5)
174     Вызывает SMOOTHER_SWITCH_CASE(6)
175     Вызывает SMOOTHER_SWITCH_CASE(7)
176     Вызывает SMOOTHER_SWITCH_CASE(8)
177     Ветка default
178       Цикл — for (int32 Channel = 0; Channel < NumChannels; Channel++)
180         Объявляет — float EnvelopeValue = PriorEnvelopeValues[Channel];
182         Цикл — for (int32 Pos = Channel; Pos < NumSamples; Pos += NumChannels)
184           Записывает в EnvelopeValue значение EnvelopeFollowerPrivate::SmoothSample(InBuffer[Pos], EnvelopeValue, AttackSamples, ReleaseSamples)
187         Записывает в PriorEnvelopeValues[Channel] значение EnvelopeValue
189       Выходит из ближайшего цикла или switch — break;
193 Операция — #undef SMOOTHER_SWITCH_CASE
```

<a id="sym-1550933"></a>

## Audio::FAttackReleaseSmoother::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 196 · function

```
void Audio::FAttackReleaseSmoother::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

AST · строки 196–217

```
198 Если (InNumFrames > 0)
200   Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
201   Объявляет — const float AttackSamples = GetAttackTimeSamples();
202   Объявляет — const float ReleaseSamples = GetReleaseTimeSamples();
204   Цикл — for (int32 Channel = 0; Channel < NumChannels; Channel++)
206     Объявляет — float EnvelopeValue = PriorEnvelopeValues[Channel];
208     Цикл — for (int32 Pos = Channel; Pos < NumSamples; Pos += NumChannels)
210       Записывает в EnvelopeValue значение EnvelopeFollowerPrivate::SmoothSample(InBuffer[Pos], EnvelopeValue, AttackSamples, ReleaseSamples)
211       Записывает в OutBuffer[Pos] значение EnvelopeValue
214     Записывает в PriorEnvelopeValues[Channel] значение EnvelopeValue
```

<a id="sym-1550934"></a>

## Audio::FAttackReleaseSmoother::GetEnvelopeValues

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 219 · function

```
const TArray<float> & Audio::FAttackReleaseSmoother::GetEnvelopeValues() const
```

Границы Ctags · строки 219–222

```
221 Возвращает PriorEnvelopeValues
```

<a id="sym-1550935"></a>

## Audio::FAttackReleaseSmoother::SetNumChannels

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 224 · function

```
void Audio::FAttackReleaseSmoother::SetNumChannels(int32 InNumChannels)
```

AST · строки 224–235

```
226 Если (InNumChannels != NumChannels)
228   Вызывает PriorEnvelopeValues.Reset(InNumChannels)
229   Если (ensure(InNumChannels > 0))
231     Вызывает PriorEnvelopeValues.AddZeroed(InNumChannels)
233   Записывает в NumChannels значение InNumChannels
```

<a id="sym-1550936"></a>

## Audio::FAttackReleaseSmoother::Reset

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 237 · function

```
void Audio::FAttackReleaseSmoother::Reset()
```

AST · строки 237–243

```
239 Если (NumChannels > 0)
241   Вызывает FMemory::Memset(PriorEnvelopeValues.GetData(), 0, sizeof(float) * NumChannels)
```

<a id="sym-1550937"></a>

## Audio::FMeanSquaredFIR::FMeanSquaredFIR

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 246 · function

```
Audio::FMeanSquaredFIR::FMeanSquaredFIR(float InSampleRate,int32 InNumChannels,float InWindowTimeMsec)
```

AST · строки 246–263

```
247 Инициализирует — : SampleRate(InSampleRate) , NumChannels(InNumChannels) , WindowTimeSamples(256) , NormFactor(1.f)
252 Если (!ensure(SampleRate > 0.f))
254   Записывает в SampleRate значение 48000.f
257 Если (ensure(NumChannels > 0))
259   Вызывает ChannelValues.AddZeroed(NumChannels)
262 Вызывает SetWindowSize(InWindowTimeMsec)
```

<a id="sym-1550938"></a>

## Audio::FMeanSquaredFIR::SetWindowSize

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 265 · function

```
void Audio::FMeanSquaredFIR::SetWindowSize(float InWindowTimeMsec)
```

AST · строки 265–275

```
267 Если (ensure(InWindowTimeMsec > 0.f))
269   Записывает в WindowTimeFrames значение FMath::Max(1, FMath::RoundToInt(InWindowTimeMsec * 1000.f / SampleRate))
270   Записывает в NormFactor значение 1.f / static_cast<float>(WindowTimeFrames)
271   Записывает в WindowTimeSamples значение WindowTimeFrames * NumChannels
274 Вызывает Reset()
```

<a id="sym-1550939"></a>

## Audio::FMeanSquaredFIR::Reset

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 277 · function

```
void Audio::FMeanSquaredFIR::Reset()
```

AST · строки 277–291

```
279 Если (NumChannels > 0)
281   Вызывает ChannelValues.Reset()
282   Вызывает ChannelValues.AddZeroed(NumChannels)
284   Записывает в WindowTimeSamples значение WindowTimeFrames * NumChannels
285   Вызывает HistorySquared.Reset(FMath::Max(2 * WindowTimeSamples, DefaultHistoryCapacity))
286   Если (WindowTimeSamples > 0)
288     Вызывает HistorySquared.PushZeros(WindowTimeSamples)
```

<a id="sym-1550940"></a>

## Audio::FMeanSquaredFIR::SetNumChannels

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 293 · function

```
void Audio::FMeanSquaredFIR::SetNumChannels(int32 InNumChannels)
```

AST · строки 293–300

```
295 Если (NumChannels != InNumChannels)
297   Записывает в NumChannels значение InNumChannels
298   Вызывает Reset()
```

<a id="sym-1550941"></a>

## Audio::FMeanSquaredFIR::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 302 · function

```
void Audio::FMeanSquaredFIR::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

AST · строки 302–341

```
304 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
305 Вызывает SquaredHistoryBuffer.Reset(NumSamples)
306 Вызывает SquaredInputBuffer.Reset(NumSamples)
308 Если (NumSamples > 0)
311   Вызывает SquaredInputBuffer.AddUninitialized(NumSamples)
312   Вызывает ArraySquare(MakeArrayView(InBuffer, NumSamples), SquaredInputBuffer)
315   Вызывает HistorySquared.Push(SquaredInputBuffer)
319   Вызывает SquaredHistoryBuffer.AddUninitialized(NumSamples)
320   Вызывает HistorySquared.Pop(SquaredHistoryBuffer.GetData(), NumSamples)
323 Объявляет — const float* HistorySquaredData = SquaredHistoryBuffer.GetData();
324 Объявляет — const float* InputSquaredData = SquaredInputBuffer.GetData();
325 Объявляет — float* ValueData = ChannelValues.GetData();
328 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
330   Объявляет — float Value = ValueData[ChannelIndex];
332   Цикл — for (int32 SampleIndex = ChannelIndex; SampleIndex < NumSamples; SampleIndex += NumChannels)
334     Обновляет Value операцией -= с HistorySquaredData[SampleIndex]
335     Обновляет Value операцией += с InputSquaredData[SampleIndex]
336     Записывает в OutBuffer[SampleIndex] значение Value * NormFactor
339   Записывает в ValueData[ChannelIndex] значение Value
```

<a id="sym-1550942"></a>

## Audio::FMeanSquaredIIR::FMeanSquaredIIR

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 344 · function

```
Audio::FMeanSquaredIIR::FMeanSquaredIIR(float InSampleRate,int32 InNumChannels,float InWindowTimeMsec)
```

AST · строки 344–357

```
345 Инициализирует — : SampleRate(InSampleRate) , NumChannels(0) , Alpha(0.f) , Beta(1.f)
350 Если (!ensure(SampleRate > 0.f))
352   Записывает в SampleRate значение 48000.f
355 Вызывает SetNumChannels(InNumChannels)
356 Вызывает SetWindowSize(InWindowTimeMsec)
```

<a id="sym-1550943"></a>

## Audio::FMeanSquaredIIR::SetWindowSize

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 359 · function

```
void Audio::FMeanSquaredIIR::SetWindowSize(float InWindowTimeMsec)
```

AST · строки 359–369

```
361 Если (ensure(InWindowTimeMsec > 0.f))
364   Записывает в Alpha значение FMath::Exp(-1000.f / (SampleRate * InWindowTimeMsec))
365   Записывает в Beta значение 1.f - Alpha
368 Вызывает Reset()
```

<a id="sym-1550944"></a>

## Audio::FMeanSquaredIIR::SetNumChannels

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 371 · function

```
void Audio::FMeanSquaredIIR::SetNumChannels(int32 InNumChannels)
```

AST · строки 371–382

```
373 Если (NumChannels != InNumChannels)
375   Вызывает ChannelValues.Reset()
376   Если (ensure(InNumChannels > 0))
378     Вызывает ChannelValues.AddZeroed(InNumChannels)
380   Записывает в NumChannels значение InNumChannels
```

<a id="sym-1550945"></a>

## Audio::FMeanSquaredIIR::Reset

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 384 · function

```
void Audio::FMeanSquaredIIR::Reset()
```

AST · строки 384–391

```
386 Если (NumChannels > 0)
388   Вызывает ChannelValues.Reset()
389   Вызывает ChannelValues.AddZeroed(NumChannels)
```

<a id="sym-1550946"></a>

## Audio::FMeanSquaredIIR::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 394 · function

```
void Audio::FMeanSquaredIIR::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

AST · строки 394–416

```
396 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
399 Вызывает ArraySquare(MakeArrayView(InBuffer, NumSamples), MakeArrayView(OutBuffer, NumSamples))
402 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
405   Объявляет — float Value = ChannelValues[ChannelIndex];
407   Цикл — for (int32 SampleIndex = ChannelIndex; SampleIndex < NumSamples; SampleIndex += NumChannels)
409     Записывает в Value значение Beta * OutBuffer[SampleIndex] + Alpha * Value
410     Записывает в OutBuffer[SampleIndex] значение Value
414   Записывает в ChannelValues[ChannelIndex] значение Value
```

<a id="sym-1550947"></a>

## Audio::FTruePeak::Reset

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 418 · function

```
void Audio::FTruePeak::Reset()
```

AST · строки 418–423

```
420 Вызывает AllChannelSignalHistories.Reset()
421 Вызывает AllChannelSignalHistories.SetNumZeroed(NumChannels * EnvelopeFollowerPrivate::TruePeakFilterHistorySize)
422 Записывает в HistoryPosition значение 0
```

<a id="sym-1550948"></a>

## Audio::FTruePeak::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 425 · function

```
void Audio::FTruePeak::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

AST · строки 425–470

```
427 Объявляет — using namespace EnvelopeFollowerPrivate;
429 Объявляет — constexpr uint32 HistoryIndexMask = TruePeakFilterHistorySize - 1;
431 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
433 Объявляет — uint32 PrevHistoryWriteIndex = HistoryPosition;
435 Цикл — for (int32 ChannelIndex = 0; ChannelIndex < NumChannels; ChannelIndex++)
437   Объявляет — const TArrayView ChannelSignalHistory = MakeArrayView(AllChannelSignalHistories).Slice(ChannelIndex * TruePeakFilterHistorySize, TruePeakFilterHistorySize);
440   Записывает в PrevHistoryWriteIndex значение HistoryPosition
442   Цикл — for (int32 SampleIndex = ChannelIndex; SampleIndex < NumSamples; SampleIndex += NumChannels)
444     Объявляет — const float InputSample = InBuffer[SampleIndex];
446     Операция — static_assert(TruePeakPhaseCount == sizeof(VectorRegister4Float) / sizeof(float));
447     Объявляет — const VectorRegister4Float PolyphaseCoefficients0 = VectorLoad(&TruePeakPolyphaseCoefficients[0]);
449     Объявляет — VectorRegister4Float Accumulators = VectorMultiply(VectorSetFloat1(InputSample), PolyphaseCoefficients0);
451     Объявляет — uint32 HistoryReadIndex = PrevHistoryWriteIndex;
452     Цикл — for (uint32 CoefficientReadIndex = TruePeakPhaseCount; CoefficientReadIndex < UE_ARRAY_COUNT(TruePeakPolyphaseCoefficients); CoefficientReadIndex += TruePeakPhaseCount)
454       Объявляет — const VectorRegister4Float PolyphaseCoefficients = VectorLoad(&TruePeakPolyphaseCoefficients[CoefficientReadIndex]);
455       Объявляет — const VectorRegister4Float HistorySample = VectorLoadFloat1(&ChannelSignalHistory[HistoryReadIndex]);
456       Записывает в Accumulators значение VectorMultiplyAdd(HistorySample, PolyphaseCoefficients, Accumulators)
457       Записывает в HistoryReadIndex значение (HistoryReadIndex - 1) & HistoryIndexMask
460     Объявляет — const float MaxAbsValue = VectorReduceMax(VectorAbs(Accumulators));
461     Записывает в OutBuffer[SampleIndex] значение FMath::Max(FMath::Abs(InputSample), MaxAbsValue)
463     Объявляет — const uint32 HistoryWriteIndex = (PrevHistoryWriteIndex + 1) & HistoryIndexMask;
464     Записывает в ChannelSignalHistory[HistoryWriteIndex] значение InputSample
465     Записывает в PrevHistoryWriteIndex значение HistoryWriteIndex
469 Записывает в HistoryPosition значение PrevHistoryWriteIndex
```

<a id="sym-1550949"></a>

## Audio::FEnvelopeFollower::FEnvelopeFollower

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 475 · function

```
Audio::FEnvelopeFollower::FEnvelopeFollower()
```

AST · строки 475–478

```
476 Инициализирует — : FEnvelopeFollower(FEnvelopeFollowerInitParams{})
477 Пустое тело функции.
```

<a id="sym-1550950"></a>

## Audio::FEnvelopeFollower::FEnvelopeFollower

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 480 · function

```
Audio::FEnvelopeFollower::FEnvelopeFollower(const FEnvelopeFollowerInitParams & InParams)
```

AST · строки 480–487

```
481 Инициализирует — : MeanSquaredProcessor(InParams.SampleRate, InParams.NumChannels, InParams.AnalysisWindowMsec) , TruePeakProcessor((InParams.Mode == EPeakMode::TruePeak) ? InParams.NumChannels : 0) , Smoother(InParams.SampleRate, InParams.NumChannels, InParams.AttackTimeMsec, InParams.ReleaseTimeMsec, InParams.bIsAnalog) , NumChannels(InParams.NumChannels) , EnvMode(InParams.Mode)
486 Пустое тело функции.
```

<a id="sym-1550951"></a>

## Audio::FEnvelopeFollower::Init

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 490 · function

```
void Audio::FEnvelopeFollower::Init(const FEnvelopeFollowerInitParams & InParams)
```

AST · строки 490–497

```
492 Записывает в Smoother значение FAttackReleaseSmoother(InParams.SampleRate, InParams.NumChannels, InParams.AttackTimeMsec, InParams.ReleaseTimeMsec, InParams.bIsAnalog)
493 Записывает в MeanSquaredProcessor значение FMeanSquaredIIR(InParams.SampleRate, InParams.NumChannels, InParams.AnalysisWindowMsec)
494 Записывает в TruePeakProcessor значение FTruePeak((InParams.Mode == EPeakMode::TruePeak) ? InParams.NumChannels : 0)
495 Записывает в NumChannels значение InParams.NumChannels
496 Записывает в EnvMode значение InParams.Mode
```

<a id="sym-1550952"></a>

## Audio::FEnvelopeFollower::GetNumChannels

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 499 · function

```
int32 Audio::FEnvelopeFollower::GetNumChannels() const
```

AST · строки 499–502

```
501 Возвращает NumChannels
```

<a id="sym-1550953"></a>

## Audio::FEnvelopeFollower::GetSampleRate

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 504 · function

```
float Audio::FEnvelopeFollower::GetSampleRate() const
```

Возвращает результат Smoother.GetSampleRate без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 504–507

```
506 Возвращает Smoother.GetSampleRate()
```

<a id="sym-1550954"></a>

## Audio::FEnvelopeFollower::GetAttackTimeMsec

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 509 · function

```
float Audio::FEnvelopeFollower::GetAttackTimeMsec() const
```

Возвращает результат Smoother.GetAttackTimeMsec без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 509–512

```
511 Возвращает Smoother.GetAttackTimeMsec()
```

<a id="sym-1550955"></a>

## Audio::FEnvelopeFollower::GetReleaseTimeMsec

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 514 · function

```
float Audio::FEnvelopeFollower::GetReleaseTimeMsec() const
```

Возвращает результат Smoother.GetReleaseTimeMsec без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 514–517

```
516 Возвращает Smoother.GetReleaseTimeMsec()
```

<a id="sym-1550956"></a>

## Audio::FEnvelopeFollower::GetAnalog

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 519 · function

```
bool Audio::FEnvelopeFollower::GetAnalog() const
```

Возвращает результат Smoother.GetAnalog без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 519–522

```
521 Возвращает Smoother.GetAnalog()
```

<a id="sym-1550957"></a>

## Audio::FEnvelopeFollower::GetMode

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 524 · function

```
EPeakMode::Type Audio::FEnvelopeFollower::GetMode() const
```

AST · строки 524–527

```
526 Возвращает EnvMode
```

<a id="sym-1550958"></a>

## Audio::FEnvelopeFollower::SetNumChannels

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 529 · function

```
void Audio::FEnvelopeFollower::SetNumChannels(int32 InNumChannels)
```

AST · строки 529–538

```
531 Если (InNumChannels != NumChannels)
533   Вызывает Smoother.SetNumChannels(InNumChannels)
534   Вызывает MeanSquaredProcessor.SetNumChannels(InNumChannels)
535   Вызывает TruePeakProcessor.SetNumChannels((EnvMode == EPeakMode::TruePeak) ? InNumChannels : 0)
536   Записывает в NumChannels значение InNumChannels
```

<a id="sym-1550959"></a>

## Audio::FEnvelopeFollower::Reset

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 541 · function

```
void Audio::FEnvelopeFollower::Reset()
```

AST · строки 541–546

```
543 Вызывает MeanSquaredProcessor.Reset()
544 Вызывает TruePeakProcessor.Reset()
545 Вызывает Smoother.Reset()
```

<a id="sym-1550960"></a>

## Audio::FEnvelopeFollower::SetAnalog

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 549 · function

```
void Audio::FEnvelopeFollower::SetAnalog(bool bInIsAnalog)
```

Передаёт управление Smoother.SetAnalog с аргументами bInIsAnalog. Сам вызов записан как отдельная инструкция.

AST · строки 549–552

```
551 Вызывает Smoother.SetAnalog(bInIsAnalog)
```

<a id="sym-1550961"></a>

## Audio::FEnvelopeFollower::SetAttackTime

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 555 · function

```
void Audio::FEnvelopeFollower::SetAttackTime(float InAttackTimeMsec)
```

Передаёт управление Smoother.SetAttackTime с аргументами InAttackTimeMsec. Сам вызов записан как отдельная инструкция.

AST · строки 555–558

```
557 Вызывает Smoother.SetAttackTime(InAttackTimeMsec)
```

<a id="sym-1550962"></a>

## Audio::FEnvelopeFollower::SetReleaseTime

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 561 · function

```
void Audio::FEnvelopeFollower::SetReleaseTime(float InReleaseTimeMsec)
```

Передаёт управление Smoother.SetReleaseTime с аргументами InReleaseTimeMsec. Сам вызов записан как отдельная инструкция.

AST · строки 561–564

```
563 Вызывает Smoother.SetReleaseTime(InReleaseTimeMsec)
```

<a id="sym-1550963"></a>

## Audio::FEnvelopeFollower::SetMode

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 567 · function

```
void Audio::FEnvelopeFollower::SetMode(EPeakMode::Type InMode)
```

AST · строки 567–572

```
569 Записывает в EnvMode значение InMode
571 Вызывает TruePeakProcessor.SetNumChannels((InMode == EPeakMode::TruePeak) ? NumChannels : 0)
```

<a id="sym-1550964"></a>

## Audio::FEnvelopeFollower::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 575 · function

```
void Audio::FEnvelopeFollower::ProcessAudio(const float * InBuffer,int32 InNumFrames,float * OutBuffer)
```

AST · строки 575–583

```
577 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
578 Если (NumSamples > 0)
580   Вызывает ProcessWorkBuffer(InBuffer, InNumFrames)
581   Вызывает Smoother.ProcessAudio(WorkBuffer.GetData(), InNumFrames, OutBuffer)
```

<a id="sym-1550965"></a>

## Audio::FEnvelopeFollower::ProcessAudio

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 585 · function

```
void Audio::FEnvelopeFollower::ProcessAudio(const float * InBuffer,int32 InNumFrames)
```

AST · строки 585–594

```
587 Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(EnvelopeFollower::ProcessAudio)
588 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
589 Если (NumSamples > 0)
591   Вызывает ProcessWorkBuffer(InBuffer, InNumFrames)
592   Вызывает Smoother.ProcessAudio(WorkBuffer.GetData(), InNumFrames)
```

<a id="sym-1550966"></a>

## Audio::FEnvelopeFollower::ProcessWorkBuffer

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 596 · function

```
void Audio::FEnvelopeFollower::ProcessWorkBuffer(const float * InBuffer,int32 InNumFrames)
```

AST · строки 596–626

```
598 Объявляет — const int32 NumSamples = InNumFrames * NumChannels;
599 Если (NumSamples > 0)
601   Вызывает WorkBuffer.Reset()
602   Вызывает WorkBuffer.AddUninitialized(NumSamples)
604   Если (EPeakMode::RootMeanSquared == EnvMode)
606     Вызывает MeanSquaredProcessor.ProcessAudio(InBuffer, InNumFrames, WorkBuffer.GetData())
607     Вызывает ArraySqrtInPlace(WorkBuffer)
609   Иначе
609     Если (EPeakMode::MeanSquared == EnvMode)
611       Вызывает MeanSquaredProcessor.ProcessAudio(InBuffer, InNumFrames, WorkBuffer.GetData())
613     Иначе
613       Если (EPeakMode::Peak == EnvMode)
615         Вызывает Audio::ArrayAbs(MakeArrayView(InBuffer, NumSamples), WorkBuffer)
617       Иначе
617         Если (EPeakMode::TruePeak == EnvMode)
619           Вызывает TruePeakProcessor.ProcessAudio(InBuffer, InNumFrames, WorkBuffer.GetData())
621         Иначе
623           Вызывает check(false)
```

<a id="sym-1550967"></a>

## Audio::FEnvelopeFollower::GetEnvelopeValues

Source/Runtime/SignalProcessing/Private/EnvelopeFollower.cpp, строка 628 · function

```
const TArray<float> & Audio::FEnvelopeFollower::GetEnvelopeValues() const
```

Возвращает результат Smoother.GetEnvelopeValues без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 628–631

```
630 Возвращает Smoother.GetEnvelopeValues()
```

<a id="sym-1550968"></a>

## Audio::FEventQuantizer::FEventQuantizer

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 7 · function

```
Audio::FEventQuantizer::FEventQuantizer()
```

AST · строки 7–15

```
8 Инициализирует — : FrameCount(0) , NumFramesPerBar(0) , NumFramesPerBeat(0) , EventQuantizationForSettingsChange(EEventQuantization::Bar) , bQuantizationSettingsSet(false) , bResetEventState(false)
14 Пустое тело функции.
```

<a id="sym-1550969"></a>

## Audio::FEventQuantizer::~FEventQuantizer

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 17 · function

```
Audio::FEventQuantizer::~FEventQuantizer()
```

AST · строки 17–19

```
18 Пустое тело функции.
```

<a id="sym-1550970"></a>

## Audio::FEventQuantizer::SetQuantizationSettings

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 21 · function

```
void Audio::FEventQuantizer::SetQuantizationSettings(const FEventQuantizationSettings & InQuantizationSettings)
```

AST · строки 21–41

```
23 Если (!FMemory::Memcmp(&InQuantizationSettings, &QuantizationSettings, sizeof(FEventQuantizationSettings)))
25   Завершает вызов без значения
28 Если (!bQuantizationSettingsSet)
30   Вызывает SetQuantizationSettingsInternal(InQuantizationSettings)
32 Иначе
34   Объявляет — TFunction<void(uint32 NumFramesOffset)> Lambda = [this, InQuantizationSettings](uint32 NumFramesOffset) { SetQuantizationSettingsInternal(InQuantizationSettings); };
39   Вызывает BPMQuantizationState.QueuedEvents.Add(MoveTemp(Lambda))
```

<a id="sym-1550971"></a>

## Audio::FEventQuantizer::SetQuantizationSettings::__anone13ce5620102

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 35 · function

```
Audio::FEventQuantizer::SetQuantizationSettings::__anone13ce5620102(uint32 NumFramesOffset)
```

Лямбда AST · строки 35–37

```
34 Захват лямбды — [this, InQuantizationSettings]
36 Вызывает SetQuantizationSettingsInternal(InQuantizationSettings)
```

<a id="sym-1550972"></a>

## Audio::FEventQuantizer::SetQuantizationSettingsInternal

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 43 · function

```
void Audio::FEventQuantizer::SetQuantizationSettingsInternal(const FEventQuantizationSettings & InQuantizationSettings)
```

AST · строки 43–67

```
45 Записывает в QuantizationSettings значение InQuantizationSettings
48 Записывает в QuantizationSettings.BeatsPerBar значение FMath::Max<uint32>(QuantizationSettings.BeatsPerBar, 1)
49 Записывает в QuantizationSettings.BeatsPerMinute значение FMath::Max<uint32>(QuantizationSettings.BeatsPerMinute, 1)
50 Записывает в QuantizationSettings.NumChannels значение FMath::Max<uint32>(QuantizationSettings.NumChannels, 1)
51 Записывает в QuantizationSettings.SampleRate значение InQuantizationSettings.SampleRate
52 Записывает в QuantizationSettings.BeatDivision значение FMath::RoundUpToPowerOfTwo(InQuantizationSettings.BeatDivision)
54 Вызывает SetBPMInternal(QuantizationSettings.BeatsPerMinute)
57 Если (!bQuantizationSettingsSet && (InQuantizationSettings.SampleRate > 0))
59   Записывает в bQuantizationSettingsSet значение true
60   Вызывает ResetEventState()
62 Иначе
64   Записывает в bResetEventState значение true
```

<a id="sym-1550973"></a>

## Audio::FEventQuantizer::ResetEventState

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 69 · function

```
void Audio::FEventQuantizer::ResetEventState()
```

AST · строки 69–157

```
71 Объявляет — const float QuarterNoteTime = 60.0f / FMath::Max(1.0f, QuantizationSettings.BeatsPerMinute);
72 Объявляет — const float BeatDivision = (float)QuantizationSettings.BeatDivision;
73 Объявляет — const float BeatTimeSeconds = 4.0f * QuarterNoteTime / FMath::Max(1.0f, BeatDivision);
76 Записывает в NumFramesPerBeat значение (uint32)(BeatTimeSeconds * QuantizationSettings.SampleRate)
77 Записывает в NumFramesPerBar значение FMath::Max(QuantizationSettings.BeatsPerBar * NumFramesPerBeat, 32u)
79 Цикл — for (int32 Index = 0; Index < (int32)EEventQuantization::Count; ++Index)
81   Объявляет — FEventQuantizationState& EventState = EventQuantizationStates[Index];
82   Записывает в EventState.EventFrameDuration значение NumFramesPerBar
84   Выбор ветви — switch ((EEventQuantization)Index)
87     Ветка EEventQuantization::None
88       Записывает в EventState.EventFrameDuration значение 1
89       Выходит из ближайшего цикла или switch — break;
91     Ветка EEventQuantization::Bars8
92       Обновляет EventState.EventFrameDuration операцией *= с 8
93       Выходит из ближайшего цикла или switch — break;
95     Ветка EEventQuantization::Bars4
96       Обновляет EventState.EventFrameDuration операцией *= с 4
97       Выходит из ближайшего цикла или switch — break;
99     Ветка EEventQuantization::Bars2
100       Обновляет EventState.EventFrameDuration операцией *= с 2
101       Выходит из ближайшего цикла или switch — break;
103     Ветка EEventQuantization::Bar
105       Выходит из ближайшего цикла или switch — break;
107     Ветка EEventQuantization::HalfNote
108       Обновляет EventState.EventFrameDuration операцией /= с 2
109       Выходит из ближайшего цикла или switch — break;
111     Ветка EEventQuantization::HalfNoteTriplet
112       Обновляет EventState.EventFrameDuration операцией /= с 3
113       Выходит из ближайшего цикла или switch — break;
115     Ветка EEventQuantization::QuarterNote
116       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat
117       Выходит из ближайшего цикла или switch — break;
119     Ветка EEventQuantization::QuarterNoteTriplet
120       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat * 2.0f / 3.0f
121       Выходит из ближайшего цикла или switch — break;
123     Ветка EEventQuantization::EighthNote
124       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat / 2.0f
125       Выходит из ближайшего цикла или switch — break;
127     Ветка EEventQuantization::EighthNoteTriplet
128       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat / 3.0f
129       Выходит из ближайшего цикла или switch — break;
131     Ветка EEventQuantization::SixteenthNote
132       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat / 4.0f
133       Выходит из ближайшего цикла или switch — break;
135     Ветка EEventQuantization::SixteenthNoteTriplet
136       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat / 6.0f
137       Выходит из ближайшего цикла или switch — break;
139     Ветка EEventQuantization::ThirtySecondNote
140       Записывает в EventState.EventFrameDuration значение NumFramesPerBeat / 8.0f
141       Выходит из ближайшего цикла или switch — break;
143     Ветка default
144       Вызывает checkf(false, TEXT("Need to update this loop for new quantization enumeration"))
145       Выходит из ближайшего цикла или switch — break;
149   Записывает в EventState.FrameCount значение EventState.EventFrameDuration - 1
152 Записывает в BPMQuantizationState.FrameCount значение 0
153 Записывает в BPMQuantizationState.EventFrameDuration значение EventQuantizationStates[(int32)EventQuantizationForSettingsChange].EventFrameDuration
156 Записывает в FrameCount значение 0
```

<a id="sym-1550974"></a>

## Audio::FEventQuantizer::SetBPMInternal

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 160 · function

```
void Audio::FEventQuantizer::SetBPMInternal(const float InBPM)
```

Выполняет присваивание QuantizationSettings.BeatsPerMinute из InBPM. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 160–164

```
163 Записывает в QuantizationSettings.BeatsPerMinute значение InBPM
```

<a id="sym-1550975"></a>

## Audio::FEventQuantizer::SetBPM

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 166 · function

```
void Audio::FEventQuantizer::SetBPM(const float InBPM)
```

AST · строки 166–180

```
168 Если (!bQuantizationSettingsSet || FMath::IsNearlyEqual(QuantizationSettings.BeatsPerMinute, InBPM))
170   Завершает вызов без значения
173 Объявляет — TFunction<void(uint32 NumFramesOffset)> Lambda = [this, InBPM](uint32 NumFramesOffset) { SetBPMInternal(InBPM); bResetEventState = true; };
179 Вызывает BPMQuantizationState.QueuedEvents.Add(MoveTemp(Lambda))
```

<a id="sym-1550976"></a>

## Audio::FEventQuantizer::SetBPM::__anone13ce5620202

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 174 · function

```
Audio::FEventQuantizer::SetBPM::__anone13ce5620202(uint32 NumFramesOffset)
```

Лямбда AST · строки 174–177

```
173 Захват лямбды — [this, InBPM]
175 Вызывает SetBPMInternal(InBPM)
176 Записывает в bResetEventState значение true
```

<a id="sym-1550977"></a>

## Audio::FEventQuantizer::SetBeatDivision

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 182 · function

```
void Audio::FEventQuantizer::SetBeatDivision(const uint16 InBeatDivision)
```

AST · строки 182–198

```
184 Если (QuantizationSettings.BeatDivision == InBeatDivision)
186   Завершает вызов без значения
189 Объявляет — TFunction<void(uint32 NumFramesOffset)> Lambda = [this, InBeatDivision](uint32 NumFramesOffset) { QuantizationSettings.BeatDivision = (uint16)FMath::RoundUpToPowerOfTwo(InBeatDivision); SetBPMInternal(QuantizationSettings.BeatsPerMinute); bResetEventState = true; };
197 Вызывает BPMQuantizationState.QueuedEvents.Add(MoveTemp(Lambda))
```

<a id="sym-1550978"></a>

## Audio::FEventQuantizer::SetBeatDivision::__anone13ce5620302

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 190 · function

```
Audio::FEventQuantizer::SetBeatDivision::__anone13ce5620302(uint32 NumFramesOffset)
```

Лямбда AST · строки 190–195

```
189 Захват лямбды — [this, InBeatDivision]
191 Записывает в QuantizationSettings.BeatDivision значение (uint16)FMath::RoundUpToPowerOfTwo(InBeatDivision)
193 Вызывает SetBPMInternal(QuantizationSettings.BeatsPerMinute)
194 Записывает в bResetEventState значение true
```

<a id="sym-1550979"></a>

## Audio::FEventQuantizer::NotifyEventForState

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 200 · function

```
void Audio::FEventQuantizer::NotifyEventForState(FEventQuantizationState & State,EEventQuantization Type,bool bIsQuantizationEvent,int32 NumFramesInCallback)
```

AST · строки 200–282

```
202 Вызывает check(State.FrameCount != INDEX_NONE)
203 Вызывает check(State.EventFrameDuration != INDEX_NONE)
205 Объявляет — uint32 NextFrameCount = State.FrameCount + NumFramesInCallback;
207 Объявляет — bool bResetFrameCount = false;
208 Объявляет — int32 NumEventsFired = 0;
211 Если (NextFrameCount >= State.EventFrameDuration)
214   Объявляет — int32 NextEventFrameStart = (int32)(State.EventFrameDuration - State.FrameCount - 1);
215   Объявляет — int32 PostEventFramesRemaining = NumFramesInCallback - NextEventFrameStart;
216   Вызывает check(PostEventFramesRemaining >= 0)
221   Тело цикла — do
223     Если (State.QueuedEvents.Num() > 0)
226       Вызывает CopiedEvents.Reset()
227       Вызывает CopiedEvents.Append(MoveTemp(State.QueuedEvents))
229       Вызывает State.QueuedEvents.Reset()
232       Перебор — for (TFunction<void(uint32 NumFramesOffset)>& Event : CopiedEvents)
234         Вызывает Event(NextEventFrameStart)
239     Если (Type == EEventQuantization::None || bIsQuantizationEvent)
241       Записывает в bResetFrameCount значение true
242       Выходит из ближайшего цикла или switch — break;
247     Объявляет — uint32 FrameCountWithOffset = FrameCount + NextEventFrameStart;
248     Объявляет — int32 NumBars = FrameCountWithOffset / NumFramesPerBar;
249     Объявляет — int32 NumBeatsFromStart = FrameCountWithOffset / (NumFramesPerBeat - 1);
250     Объявляет — int32 NumBeatsInBar = NumBeatsFromStart % QuantizationSettings.BeatsPerBar;
252     Перебор — for (IQuantizedEventListener* EventListener : State.EventListeners)
254       Если (EventListener)
256         Вызывает EventListener->OnEvent(Type, NumBars, NumBeatsInBar)
260     Обновляет NextEventFrameStart операцией += с State.EventFrameDuration
261     Обновляет PostEventFramesRemaining операцией -= с State.EventFrameDuration
262     Операция — ++NumEventsFired
221   Условие продолжения — (PostEventFramesRemaining >= 0)
267   Объявляет — int32 Temp = static_cast<int32>(NextFrameCount) - (NumEventsFired * static_cast<int32>(State.EventFrameDuration));
268   Записывает в State.FrameCount значение FMath::Max(0, Temp)
270 Иначе
273   Записывает в State.FrameCount значение NextFrameCount
276 Если (bResetFrameCount)
278   Записывает в State.FrameCount значение 0
281 Вызывает check(State.FrameCount >= 0 && State.FrameCount < State.EventFrameDuration)
```

<a id="sym-1550980"></a>

## Audio::FEventQuantizer::NotifyEvents

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 284 · function

```
void Audio::FEventQuantizer::NotifyEvents(int32 NumFrames)
```

AST · строки 284–312

```
287 Если (!bQuantizationSettingsSet)
289   Завершает вызов без значения
292 Вызывает NotifyEventForState(BPMQuantizationState, EEventQuantization::Count, true, NumFrames)
294 Цикл — for (int32 StateIndex = 0; StateIndex < (int32)EEventQuantization::Count; ++StateIndex)
296   Объявляет — FEventQuantizationState& State = EventQuantizationStates[StateIndex];
297   Вызывает NotifyEventForState(State, (EEventQuantization)StateIndex, false, NumFrames)
304 Если (bResetEventState)
306   Записывает в bResetEventState значение false
307   Вызывает ResetEventState()
311 Обновляет FrameCount операцией += с NumFrames
```

<a id="sym-1550981"></a>

## Audio::FEventQuantizer::GetPlaybacktimeSeconds

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 314 · function

```
float Audio::FEventQuantizer::GetPlaybacktimeSeconds() const
```

AST · строки 314–317

```
316 Возвращает (float) FrameCount / QuantizationSettings.SampleRate
```

<a id="sym-1550982"></a>

## Audio::FEventQuantizer::GetDurationInFrames

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 319 · function

```
uint32 Audio::FEventQuantizer::GetDurationInFrames(int32 NumBars,float NumBeats) const
```

AST · строки 319–322

```
321 Возвращает QuantizationSettings.BeatsPerBar * NumBars * NumFramesPerBeat + NumBeats * NumFramesPerBeat
```

<a id="sym-1550983"></a>

## Audio::FEventQuantizer::EnqueueEvent

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 324 · function

```
void Audio::FEventQuantizer::EnqueueEvent(EEventQuantization InQuantization,TFunction<void (uint32 NumFramesOffset)> Lambda)
```

AST · строки 324–327

```
326 Вызывает EventQuantizationStates[(int32)InQuantization].QueuedEvents.Add(MoveTemp(Lambda))
```

<a id="sym-1550984"></a>

## Audio::FEventQuantizer::RegisterListenerForEvent

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 329 · function

```
void Audio::FEventQuantizer::RegisterListenerForEvent(IQuantizedEventListener * InListener,EEventQuantization InQuantization)
```

AST · строки 329–337

```
331 Если (InQuantization == EEventQuantization::None)
333   Завершает вызов без значения
336 Вызывает EventQuantizationStates[(int32)InQuantization].EventListeners.AddUnique(InListener)
```

<a id="sym-1550985"></a>

## Audio::FEventQuantizer::UnregisterListenerForEvent

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 339 · function

```
void Audio::FEventQuantizer::UnregisterListenerForEvent(IQuantizedEventListener * InListener)
```

AST · строки 339–345

```
341 Цикл — for (int32 Index = 0; Index < (int32)EEventQuantization::Count; ++Index)
343   Вызывает EventQuantizationStates[Index].EventListeners.Remove(InListener)
```

<a id="sym-1550986"></a>

## Audio::FEventQuantizer::UnregisterListenerForEvent

Source/Runtime/SignalProcessing/Private/EventQuantizer.cpp, строка 347 · function

```
void Audio::FEventQuantizer::UnregisterListenerForEvent(IQuantizedEventListener * InListener,EEventQuantization InQuantization)
```

AST · строки 347–350

```
349 Вызывает EventQuantizationStates[(int32)InQuantization].EventListeners.Remove(InListener)
```

<a id="sym-1550987"></a>

## Audio::GetPrioritizedSupportingFactories

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 12 · function

```
const TArray<IFFTAlgorithmFactory * > Audio::GetPrioritizedSupportingFactories(const FFFTSettings & InSettings,const FName & InAlgorithmFactoryName)
```

AST · строки 12–108

```
16 Вызывает IModularFeatures::Get().LockModularFeatureList()
17 Объявляет — TArray<IFFTAlgorithmFactory*> Factories = IModularFeatures::Get().GetModularFeatureImplementations<IFFTAlgorithmFactory>(IFFTAlgorithmFactory::GetModularFeatureName());
18 Вызывает IModularFeatures::Get().UnlockModularFeatureList()
21 Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IFFTAlgorithmFactory* Factory) { return (nullptr != Factory); })
26 Если (0 == Factories.Num())
28   Вызывает UE_LOGF(LogSignalProcessing, Warning, "No registered IFFTAlgorithmFactories exist.")
29   Возвращает Factories
32 Если (FFFTFactory::AnyAlgorithmFactory != InAlgorithmFactoryName)
35   Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IFFTAlgorithmFactory* Factory) { return (InAlgorithmFactoryName == Factory->GetFactoryName()); })
40   Если (0 == Factories.Num())
42     Вызывает UE_LOGF(LogSignalProcessing, Warning, "No IFFTAlgorithmFactories named \"%ls\" found.", *InAlgorithmFactoryName.ToString())
43     Возвращает Factories
47 Если (!InSettings.bEnableHardwareAcceleration)
50   Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IFFTAlgorithmFactory* Factory) { return !Factory->IsHardwareAccelerated(); })
56 Если (!InSettings.bArrays128BitAligned)
59   Записывает в Factories значение Factories.FilterByPredicate([InAlgorithmFactoryName](const IFFTAlgorithmFactory* Factory) { return !Factory->Expects128BitAlignedArrays(); })
66 Записывает в Factories значение Factories.FilterByPredicate([InSettings](const IFFTAlgorithmFactory* Factory) { return Factory->AreFFTSettingsSupported(InSettings); })
73 Объявляет — static const TArray<FName> InternalFFTFActoryPriority = { FName("FVectorFFTFactory"), FName("OriginalFFT_Deprecated") };
79 Вызывает Factories.Sort([](const IFFTAlgorithmFactory& InFactoryA, const IFFTAlgorithmFactory& InFactoryB) { // If InFactoryA has hardware acceleration and InFactoryB does not, then InFactoryA goes earlier. if (InFactoryA.IsHardwareAccelerated() && !InFactoryB.IsHardwareAccelerated()) { return true; } // If InFactoryA uses aligned arrays and InFactoryB does not, then InFactoryA goes earlier. if (InFactoryA.Expects128BitAlignedArrays() && !InFactoryB.Expects128BitAlignedArrays()) { return true; } // Check internal priority of software implementations. int32 PriorityIndexA = InternalFFTFActoryPriority.Find(InFactoryA.GetFactoryName()); int32 PriorityIndexB = InternalFFTFActoryPriority.Find(InFactoryB.GetFactoryName()); if ((PriorityIndexA != INDEX_NONE) && (PriorityIndexB != INDEX_NONE)) { return PriorityIndexA < PriorityIndexB; } // InFactoryA does not need to be placed before InFactoryB return false; })
107 Возвращает Factories
```

<a id="sym-1550988"></a>

## Audio::GetPrioritizedSupportingFactories::__anonad4233840102

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 22 · function

```
Audio::GetPrioritizedSupportingFactories::__anonad4233840102(const IFFTAlgorithmFactory* Factory)
```

Лямбда AST · строки 22–24

```
21 Захват лямбды — [InAlgorithmFactoryName]
23 Возвращает (nullptr != Factory)
```

<a id="sym-1550989"></a>

## Audio::GetPrioritizedSupportingFactories::__anonad4233840202

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 36 · function

```
Audio::GetPrioritizedSupportingFactories::__anonad4233840202(const IFFTAlgorithmFactory* Factory)
```

Лямбда AST · строки 36–38

```
35 Захват лямбды — [InAlgorithmFactoryName]
37 Возвращает (InAlgorithmFactoryName == Factory->GetFactoryName())
```

<a id="sym-1550990"></a>

## Audio::GetPrioritizedSupportingFactories::__anonad4233840302

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 51 · function

```
Audio::GetPrioritizedSupportingFactories::__anonad4233840302(const IFFTAlgorithmFactory* Factory)
```

Лямбда AST · строки 51–53

```
50 Захват лямбды — [InAlgorithmFactoryName]
52 Возвращает !Factory->IsHardwareAccelerated()
```

<a id="sym-1550991"></a>

## Audio::GetPrioritizedSupportingFactories::__anonad4233840402

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 60 · function

```
Audio::GetPrioritizedSupportingFactories::__anonad4233840402(const IFFTAlgorithmFactory* Factory)
```

Лямбда AST · строки 60–62

```
59 Захват лямбды — [InAlgorithmFactoryName]
61 Возвращает !Factory->Expects128BitAlignedArrays()
```

<a id="sym-1550992"></a>

## Audio::GetPrioritizedSupportingFactories::__anonad4233840502

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 67 · function

```
Audio::GetPrioritizedSupportingFactories::__anonad4233840502(const IFFTAlgorithmFactory* Factory)
```

Лямбда AST · строки 67–69

```
66 Захват лямбды — [InSettings]
68 Возвращает Factory->AreFFTSettingsSupported(InSettings)
```

<a id="sym-1550993"></a>

## Audio::GetPrioritizedSupportingFactories::__anonad4233840602

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 80 · function

```
Audio::GetPrioritizedSupportingFactories::__anonad4233840602(const IFFTAlgorithmFactory& InFactoryA, const IFFTAlgorithmFactory& InFactoryB)
```

Лямбда AST · строки 80–105

```
79 Захват лямбды — []
82 Если (InFactoryA.IsHardwareAccelerated() && !InFactoryB.IsHardwareAccelerated())
84   Возвращает true
88 Если (InFactoryA.Expects128BitAlignedArrays() && !InFactoryB.Expects128BitAlignedArrays())
90   Возвращает true
94 Объявляет — int32 PriorityIndexA = InternalFFTFActoryPriority.Find(InFactoryA.GetFactoryName());
95 Объявляет — int32 PriorityIndexB = InternalFFTFActoryPriority.Find(InFactoryB.GetFactoryName());
97 Если ((PriorityIndexA != INDEX_NONE) && (PriorityIndexB != INDEX_NONE))
99   Возвращает PriorityIndexA < PriorityIndexB
104 Возвращает false
```

<a id="sym-1550994"></a>

## Audio::IFFTAlgorithm::~IFFTAlgorithm

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 111 · function

```
Audio::IFFTAlgorithm::~IFFTAlgorithm()
```

AST · строки 111–113

```
112 Пустое тело функции.
```

<a id="sym-1550995"></a>

## Audio::IFFTAlgorithmFactory::GetModularFeatureName

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 116 · function

```
const FName Audio::IFFTAlgorithmFactory::GetModularFeatureName()
```

AST · строки 116–120

```
118 Объявляет — static const FName ModularFeatureName = FName("AudioFFTAlgorithmFactory");
119 Возвращает ModularFeatureName
```

<a id="sym-1550996"></a>

## Audio::FFFTFactory::NewFFTAlgorithm

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 133 · function

```
TUniquePtr<IFFTAlgorithm> Audio::FFFTFactory::NewFFTAlgorithm(const FFFTSettings & InSettings,const FName & InAlgorithmFactoryName)
```

AST · строки 133–155

```
135 Объявляет — TArray<IFFTAlgorithmFactory*> Factories = GetPrioritizedSupportingFactories(InSettings, InAlgorithmFactoryName);
138 Перебор — for (IFFTAlgorithmFactory* Factory : Factories)
140   Объявляет — TUniquePtr<IFFTAlgorithm> FFTAlgorithm = Factory->NewFFTAlgorithm(InSettings);
142   Если (!FFTAlgorithm.IsValid())
144     Вызывает UE_LOGF(LogSignalProcessing, Warning, "IFFTAlgorithmFactory failed to create IFFTAlgorithm despite supporting FFT Settings.")
146   Иначе
148     Возвращает FFTAlgorithm
153 Вызывает UE_LOGF(LogSignalProcessing, Warning, "No IFFTAlgorithmFactories can create IFFTAlgorithm for given settings.")
154 Возвращает TUniquePtr<IFFTAlgorithm>()
```

<a id="sym-1550997"></a>

## Audio::FFFTFactory::AreFFTSettingsSupported

Source/Runtime/SignalProcessing/Private/FFTAlgorithm.cpp, строка 157 · function

```
bool Audio::FFFTFactory::AreFFTSettingsSupported(const FFFTSettings & InSettings,const FName & InAlgorithmFactoryName)
```

AST · строки 157–161

```
159 Объявляет — TArray<IFFTAlgorithmFactory*> Factories = GetPrioritizedSupportingFactories(InSettings, InAlgorithmFactoryName);
160 Возвращает Factories.Num() > 0
```

<a id="sym-1550998"></a>

## Audio::FeedbackDelayNetworkGetDelaySamples

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 10 · function

```
int32 Audio::FeedbackDelayNetworkGetDelaySamples(float InSampleRate,float InPresetValue)
```

AST · строки 10–13

```
12 Возвращает (int32)((float)InSampleRate / 29761.f * InPresetValue)
```

<a id="sym-1550999"></a>

## Audio::FFDNDelaySettings::DefaultLeftDelays

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 15 · function

```
FFDNDelaySettings Audio::FFDNDelaySettings::DefaultLeftDelays(float InSampleRate)
```

AST · строки 15–23

```
17 Объявляет — FFDNDelaySettings Settings;
18 Записывает в Settings.APF0DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 142)
19 Записывает в Settings.APF1DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 107)
20 Записывает в Settings.APF2DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 379)
21 Записывает в Settings.APF3DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 277)
22 Возвращает Settings
```

<a id="sym-1551000"></a>

## Audio::FFDNDelaySettings::DefaultRightDelays

Source/Runtime/SignalProcessing/Private/FeedbackDelayNetwork.cpp, строка 25 · function

```
FFDNDelaySettings Audio::FFDNDelaySettings::DefaultRightDelays(float InSampleRate)
```

AST · строки 25–33

```
27 Объявляет — FFDNDelaySettings Settings;
28 Записывает в Settings.APF0DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 279)
29 Записывает в Settings.APF1DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 137)
30 Записывает в Settings.APF2DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 213)
31 Записывает в Settings.APF3DelayNumSamples значение FeedbackDelayNetworkGetDelaySamples(InSampleRate, 5 * 327)
32 Возвращает Settings
```

