# Записи 857001–858000

[По модулям](README.md) · [Предыдущий том](symbols-0857.md) · [Следующий том](symbols-0859.md)

<a id="sym-857001"></a>

## UE::CaptureManager::FControlMessenger::OnAsyncRequestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/ControlMessenger.cpp, строка 293 · function

```
void UE::CaptureManager::FControlMessenger::OnAsyncRequestProcess(FAsyncRequestDelegate InAsyncDelegate)
```

Передаёт управление InAsyncDelegate.ExecuteIfBound без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 293–296

```
295 Вызывает InAsyncDelegate.ExecuteIfBound()
```

<a id="sym-857002"></a>

## UE::CaptureManager::FArrayDataWriter::FArrayDataWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 12 · function

```
UE::CaptureManager::FArrayDataWriter::FArrayDataWriter(TArray<uint8> & InWriterArray)
```

AST · строки 12–15

```
13 Инициализирует — : WriterArray(InWriterArray)
14 Пустое тело функции.
```

<a id="sym-857003"></a>

## UE::CaptureManager::FArrayDataWriter::~FArrayDataWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 17 · prototype

```
UE::CaptureManager::FArrayDataWriter::~FArrayDataWriter()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857004"></a>

## UE::CaptureManager::FArrayDataWriter::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 19 · function

```
void UE::CaptureManager::FArrayDataWriter::Serialize(void * Data,int64 Num)
```

AST · строки 19–22

```
21 Вызывает WriterArray.Append(static_cast<uint8*>(Data), Num)
```

<a id="sym-857005"></a>

## UE::CaptureManager::FArrayDataWriter::GetArchiveName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 24 · function

```
FString UE::CaptureManager::FArrayDataWriter::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArrayDataWriter". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает TEXT("FArrayDataWriter")
```

<a id="sym-857006"></a>

## UE::CaptureManager::FArrayDataReader::FArrayDataReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 38 · function

```
UE::CaptureManager::FArrayDataReader::FArrayDataReader(const TArray<uint8> & InReaderArray)
```

AST · строки 38–42

```
39 Инициализирует — : ReaderArray(InReaderArray) , ReaderPos(0)
41 Пустое тело функции.
```

<a id="sym-857007"></a>

## UE::CaptureManager::FArrayDataReader::~FArrayDataReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 44 · prototype

```
UE::CaptureManager::FArrayDataReader::~FArrayDataReader()
```

Явное объявление · строки 44–44

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857008"></a>

## UE::CaptureManager::FArrayDataReader::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 46 · function

```
void UE::CaptureManager::FArrayDataReader::Serialize(void * Data,int64 Num)
```

AST · строки 46–50

```
48 Вызывает FMemory::Memcpy(Data, ReaderArray.GetData() + ReaderPos, Num)
49 Обновляет ReaderPos операцией += с Num
```

<a id="sym-857009"></a>

## UE::CaptureManager::FArrayDataReader::Tell

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 52 · function

```
int64 UE::CaptureManager::FArrayDataReader::Tell()
```

AST · строки 52–55

```
54 Возвращает ReaderPos
```

<a id="sym-857010"></a>

## UE::CaptureManager::FArrayDataReader::TotalSize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 57 · function

```
int64 UE::CaptureManager::FArrayDataReader::TotalSize()
```

Возвращает результат ReaderArray.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает ReaderArray.Num()
```

<a id="sym-857011"></a>

## UE::CaptureManager::FArrayDataReader::Seek

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 62 · function

```
void UE::CaptureManager::FArrayDataReader::Seek(int64 InPos)
```

Выполняет присваивание ReaderPos из InPos. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 62–65

```
64 Записывает в ReaderPos значение InPos
```

<a id="sym-857012"></a>

## UE::CaptureManager::FArrayDataReader::AtEnd

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 67 · function

```
bool UE::CaptureManager::FArrayDataReader::AtEnd()
```

AST · строки 67–70

```
69 Возвращает ReaderPos >= TotalSize()
```

<a id="sym-857013"></a>

## UE::CaptureManager::FArrayDataReader::GetArchiveName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 72 · function

```
FString UE::CaptureManager::FArrayDataReader::GetArchiveName() const
```

Возвращает результат TEXT с аргументами "FArrayDataReader". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–75

```
74 Возвращает TEXT("FArrayDataReader")
```

<a id="sym-857014"></a>

## UE::CaptureManager::FJsonUtility::CreateJsonFromUTF8Data

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 83 · function

```
bool UE::CaptureManager::FJsonUtility::CreateJsonFromUTF8Data(const TArray<uint8> & InData,TSharedPtr<FJsonObject> & OutObject)
```

AST · строки 83–89

```
85 Объявляет — FArrayDataReader Reader(InData);
87 Объявляет — TSharedRef<TJsonReader<UTF8CHAR>> JsonReader = TJsonReaderFactory<UTF8CHAR>::Create(&Reader);
88 Возвращает FJsonSerializer::Deserialize(JsonReader, OutObject)
```

<a id="sym-857015"></a>

## UE::CaptureManager::FJsonUtility::CreateUTF8DataFromJson

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 91 · function

```
bool UE::CaptureManager::FJsonUtility::CreateUTF8DataFromJson(TSharedPtr<FJsonObject> InObject,TArray<uint8> & OutData)
```

AST · строки 91–100

```
93 Объявляет — FArrayDataWriter Writer(OutData);
95 Операция — using FJsonWriterCondensedFactory = TJsonWriterFactory<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>;
96 Операция — using FJsonWriterCondensed = TJsonWriter<UTF8CHAR, TCondensedJsonPrintPolicy<UTF8CHAR>>;
98 Объявляет — TSharedRef<FJsonWriterCondensed> JsonWriter = FJsonWriterCondensedFactory::Create(&Writer);
99 Возвращает FJsonSerializer::Serialize(InObject.ToSharedRef(), JsonWriter)
```

<a id="sym-857016"></a>

## UE::CaptureManager::FJsonUtility::ParseString

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 102 · function

```
TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseString(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,FString & OutFieldValue)
```

AST · строки 102–110

```
104 Если (!InBody->TryGetStringField(InFieldName, OutFieldValue))
106   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
109 Возвращает ResultOk
```

<a id="sym-857017"></a>

## UE::CaptureManager::FJsonUtility::ParseBool

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 112 · function

```
TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseBool(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,bool & OutFieldValue)
```

AST · строки 112–120

```
114 Если (!InBody->TryGetBoolField(InFieldName, OutFieldValue))
116   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
119 Возвращает ResultOk
```

<a id="sym-857018"></a>

## UE::CaptureManager::FJsonUtility::ParseObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 122 · function

```
TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseObject(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TSharedPtr<FJsonObject> * & OutFieldValue)
```

AST · строки 122–130

```
124 Если (!InBody->TryGetObjectField(InFieldName, OutFieldValue))
126   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
129 Возвращает ResultOk
```

<a id="sym-857019"></a>

## UE::CaptureManager::FJsonUtility::ParseArray

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlJsonUtilities.cpp, строка 132 · function

```
TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseArray(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TArray<TSharedPtr<FJsonValue>> * & OutFieldValue)
```

AST · строки 132–140

```
134 Если (!InBody->TryGetArrayField(InFieldName, OutFieldValue))
136   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
139 Возвращает ResultOk
```

<a id="sym-857020"></a>

## UE::CaptureManager::FControlMessage::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 13 · function

```
TProtocolResult<FControlMessage> UE::CaptureManager::FControlMessage::Deserialize(const FControlPacket & InPacket)
```

AST · строки 13–71

```
15 Если (InPacket.GetVersion() != CPS_VERSION)
17   Возвращает FCaptureProtocolError(TEXT("Version not supported"))
20 Объявляет — const TArray<uint8>& PayloadData = InPacket.GetPayload();
22 Объявляет — TSharedPtr<FJsonObject> Payload;
23 Если (!FJsonUtility::CreateJsonFromUTF8Data(PayloadData, Payload))
25   Возвращает FCaptureProtocolError(TEXT("Failed to parse the data"))
28 Объявляет — FString SessionId;
29 Вызывает CHECK_PARSE(FJsonUtility::ParseString(Payload, CPS::Properties::GSessionId, SessionId))
31 Объявляет — FString AddressPath;
32 Вызывает CHECK_PARSE(FJsonUtility::ParseString(Payload, CPS::Properties::GAddressPath, AddressPath))
34 Объявляет — uint32 TransactionId;
35 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(Payload, CPS::Properties::GTransactionId, TransactionId))
37 Объявляет — uint64 Timestamp;
38 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(Payload, CPS::Properties::GTimestamp, Timestamp))
40 Объявляет — FString MessageTypeStr;
41 Вызывает CHECK_PARSE(FJsonUtility::ParseString(Payload, CPS::Properties::GType, MessageTypeStr))
43 Объявляет — FControlMessage::EType MessageType = FControlMessage::DeserializeType(MoveTemp(MessageTypeStr));
45 Если (MessageType == EType::Invalid)
47   Возвращает FCaptureProtocolError(TEXT("Invalid message type"))
51 Объявляет — const TSharedPtr<FJsonObject>* Body;
52 Объявляет — TProtocolResult<void> ParseBodyResult = FJsonUtility::ParseObject(Payload, CPS::Properties::GBody, Body);
54 Объявляет — const TSharedPtr<FJsonObject>* Error;
55 Объявляет — TProtocolResult<void> ParseErrorResult = FJsonUtility::ParseObject(Payload, CPS::Properties::GError, Error);
57 Объявляет — FErrorResponse ErrorStruct;
58 Если (ParseErrorResult.HasValue())
60   Вызывает CHECK_PARSE(FJsonUtility::ParseString(*Error, CPS::Properties::GName, ErrorStruct.Name))
61   Вызывает CHECK_PARSE(FJsonUtility::ParseString(*Error, CPS::Properties::GDescription, ErrorStruct.Description))
64 Возвращает FControlMessage(MoveTemp(SessionId), MoveTemp(AddressPath), TransactionId, Timestamp, MessageType, ParseBodyResult.HasValue() ? *Body : nullptr, MoveTemp(ErrorStruct))
```

<a id="sym-857021"></a>

## UE::CaptureManager::FControlMessage::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 73 · function

```
TProtocolResult<FControlPacket> UE::CaptureManager::FControlMessage::Serialize(const FControlMessage & InMessage)
```

AST · строки 73–106

```
75 Объявляет — TSharedPtr<FJsonObject> Payload = MakeShared<FJsonObject>();
77 Вызывает Payload->SetStringField(CPS::Properties::GSessionId, InMessage.SessionId)
78 Вызывает Payload->SetStringField(CPS::Properties::GAddressPath, InMessage.AddressPath)
79 Вызывает Payload->SetNumberField(CPS::Properties::GTransactionId, InMessage.TransactionId)
80 Вызывает Payload->SetNumberField(CPS::Properties::GTimestamp, InMessage.Timestamp)
82 Объявляет — FString MessageTypeStr = SerializeType(InMessage.MessageType);
83 Вызывает Payload->SetStringField(CPS::Properties::GType, MessageTypeStr)
85 Если (InMessage.Body)
87   Вызывает Payload->SetObjectField(CPS::Properties::GBody, InMessage.Body)
90 Если (!InMessage.Error.Name.IsEmpty())
92   Объявляет — TSharedPtr<FJsonObject> Error = MakeShared<FJsonObject>();
93   Вызывает Error->SetStringField(CPS::Properties::GName, InMessage.Error.Name)
94   Вызывает Error->SetStringField(CPS::Properties::GDescription, InMessage.Error.Description)
96   Вызывает Payload->SetObjectField(CPS::Properties::GError, Error)
99 Объявляет — TArray<uint8> Data;
100 Если (!FJsonUtility::CreateUTF8DataFromJson(Payload, Data))
102   Возвращает FCaptureProtocolError(TEXT("Failed to serialize the payload"))
105 Возвращает FControlPacket(CPS_VERSION, MoveTemp(Data))
```

<a id="sym-857022"></a>

## UE::CaptureManager::FControlMessage::FControlMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 108 · function

```
UE::CaptureManager::FControlMessage::FControlMessage(FString InSessionId,FString InAddressPath,uint32 InTransactionId,uint64 InTimestamp,EType InMessageType,TSharedPtr<FJsonObject> InBody,FErrorResponse InError)
```

AST · строки 108–123

```
115 Инициализирует — : SessionId(MoveTemp(InSessionId)) , AddressPath(MoveTemp(InAddressPath)) , TransactionId(InTransactionId) , Timestamp(InTimestamp) , MessageType(InMessageType) , Body(MoveTemp(InBody)) , Error(MoveTemp(InError))
122 Пустое тело функции.
```

<a id="sym-857023"></a>

## UE::CaptureManager::FControlMessage::FControlMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 125 · function

```
UE::CaptureManager::FControlMessage::FControlMessage(FString InAddressPath,EType InType,TSharedPtr<FJsonObject> InBody)
```

AST · строки 125–132

```
128 Инициализирует — : AddressPath(MoveTemp(InAddressPath)) , MessageType(InType) , Body(MoveTemp(InBody))
131 Пустое тело функции.
```

<a id="sym-857024"></a>

## UE::CaptureManager::FControlMessage::SetSessionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 134 · function

```
void UE::CaptureManager::FControlMessage::SetSessionId(FString InSessionId)
```

AST · строки 134–137

```
136 Записывает в SessionId значение MoveTemp(InSessionId)
```

<a id="sym-857025"></a>

## UE::CaptureManager::FControlMessage::SetTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 139 · function

```
void UE::CaptureManager::FControlMessage::SetTransactionId(uint32 InTransactionId)
```

Выполняет присваивание TransactionId из InTransactionId. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 139–142

```
141 Записывает в TransactionId значение InTransactionId
```

<a id="sym-857026"></a>

## UE::CaptureManager::FControlMessage::SetTimestamp

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 144 · function

```
void UE::CaptureManager::FControlMessage::SetTimestamp(uint64 InTimestamp)
```

Выполняет присваивание Timestamp из InTimestamp. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 144–147

```
146 Записывает в Timestamp значение InTimestamp
```

<a id="sym-857027"></a>

## UE::CaptureManager::FControlMessage::GetSessionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 149 · function

```
const FString & UE::CaptureManager::FControlMessage::GetSessionId() const
```

Границы Ctags · строки 149–152

```
151 Возвращает SessionId
```

<a id="sym-857028"></a>

## UE::CaptureManager::FControlMessage::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 154 · function

```
const FString & UE::CaptureManager::FControlMessage::GetAddressPath() const
```

Границы Ctags · строки 154–157

```
156 Возвращает AddressPath
```

<a id="sym-857029"></a>

## UE::CaptureManager::FControlMessage::GetTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 159 · function

```
uint32 UE::CaptureManager::FControlMessage::GetTransactionId() const
```

AST · строки 159–162

```
161 Возвращает TransactionId
```

<a id="sym-857030"></a>

## UE::CaptureManager::FControlMessage::GetTimestamp

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 164 · function

```
uint64 UE::CaptureManager::FControlMessage::GetTimestamp() const
```

AST · строки 164–167

```
166 Возвращает Timestamp
```

<a id="sym-857031"></a>

## UE::CaptureManager::FControlMessage::GetType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 169 · function

```
FControlMessage::EType UE::CaptureManager::FControlMessage::GetType() const
```

AST · строки 169–172

```
171 Возвращает MessageType
```

<a id="sym-857032"></a>

## UE::CaptureManager::FControlMessage::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 174 · function

```
const TSharedPtr<FJsonObject> & UE::CaptureManager::FControlMessage::GetBody() const
```

Границы Ctags · строки 174–177

```
176 Возвращает Body
```

<a id="sym-857033"></a>

## UE::CaptureManager::FControlMessage::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 179 · function

```
TSharedPtr<FJsonObject> & UE::CaptureManager::FControlMessage::GetBody()
```

Границы Ctags · строки 179–182

```
181 Возвращает Body
```

<a id="sym-857034"></a>

## UE::CaptureManager::FControlMessage::GetErrorName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 184 · function

```
const FString & UE::CaptureManager::FControlMessage::GetErrorName() const
```

Границы Ctags · строки 184–187

```
186 Возвращает Error.Name
```

<a id="sym-857035"></a>

## UE::CaptureManager::FControlMessage::GetErrorDescription

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 189 · function

```
const FString & UE::CaptureManager::FControlMessage::GetErrorDescription() const
```

Границы Ctags · строки 189–192

```
191 Возвращает Error.Description
```

<a id="sym-857036"></a>

## UE::CaptureManager::FControlMessage::DeserializeType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 194 · function

```
FControlMessage::EType UE::CaptureManager::FControlMessage::DeserializeType(FString InMessageTypeStr)
```

AST · строки 194–212

```
196 Если (InMessageTypeStr == CPS::Properties::GRequest)
198   Возвращает EType::Request
200 Иначе
200   Если (InMessageTypeStr == CPS::Properties::GResponse)
202     Возвращает EType::Response
204   Иначе
204     Если (InMessageTypeStr == CPS::Properties::GUpdate)
206       Возвращает EType::Update
208     Иначе
210       Возвращает EType::Invalid
```

<a id="sym-857037"></a>

## UE::CaptureManager::FControlMessage::SerializeType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlMessage.cpp, строка 214 · function

```
FString UE::CaptureManager::FControlMessage::SerializeType(EType InMessageType)
```

AST · строки 214–227

```
216 Выбор ветви — switch (InMessageType)
218   Ветка EType::Request
219     Возвращает CPS::Properties::GRequest
220   Ветка EType::Response
221     Возвращает CPS::Properties::GResponse
222   Ветка EType::Update
223     Возвращает CPS::Properties::GUpdate
224   Ветка default
225     Возвращает TEXT("invalid")
```

<a id="sym-857038"></a>

## UE::CaptureManager::FControlRequest::FControlRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 13 · function

```
UE::CaptureManager::FControlRequest::FControlRequest(FString InAddressPath)
```

AST · строки 13–16

```
14 Инициализирует — : AddressPath(MoveTemp(InAddressPath))
15 Пустое тело функции.
```

<a id="sym-857039"></a>

## UE::CaptureManager::FControlRequest::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 18 · function

```
const FString & UE::CaptureManager::FControlRequest::GetAddressPath() const
```

Границы Ctags · строки 18–21

```
20 Возвращает AddressPath
```

<a id="sym-857040"></a>

## UE::CaptureManager::FControlRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 23 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FControlRequest::GetBody() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 23–26

```
25 Возвращает nullptr
```

<a id="sym-857041"></a>

## UE::CaptureManager::FKeepAliveRequest::FKeepAliveRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 28 · function

```
UE::CaptureManager::FKeepAliveRequest::FKeepAliveRequest()
```

AST · строки 28–31

```
29 Инициализирует — : FControlRequest(CPS::AddressPaths::GKeepAlive)
30 Пустое тело функции.
```

<a id="sym-857042"></a>

## UE::CaptureManager::FStartSessionRequest::FStartSessionRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 33 · function

```
UE::CaptureManager::FStartSessionRequest::FStartSessionRequest()
```

AST · строки 33–36

```
34 Инициализирует — : FControlRequest(CPS::AddressPaths::GStartSession)
35 Пустое тело функции.
```

<a id="sym-857043"></a>

## UE::CaptureManager::FStopSessionRequest::FStopSessionRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 38 · function

```
UE::CaptureManager::FStopSessionRequest::FStopSessionRequest()
```

AST · строки 38–41

```
39 Инициализирует — : FControlRequest(CPS::AddressPaths::GStopSession)
40 Пустое тело функции.
```

<a id="sym-857044"></a>

## UE::CaptureManager::FGetServerInformationRequest::FGetServerInformationRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 43 · function

```
UE::CaptureManager::FGetServerInformationRequest::FGetServerInformationRequest()
```

AST · строки 43–46

```
44 Инициализирует — : FControlRequest(CPS::AddressPaths::GGetServerInformation)
45 Пустое тело функции.
```

<a id="sym-857045"></a>

## UE::CaptureManager::FSubscribeRequest::FSubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 48 · function

```
UE::CaptureManager::FSubscribeRequest::FSubscribeRequest()
```

AST · строки 48–51

```
49 Инициализирует — : FControlRequest(CPS::AddressPaths::GSubscribe)
50 Пустое тело функции.
```

<a id="sym-857046"></a>

## UE::CaptureManager::FUnsubscribeRequest::FUnsubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 53 · function

```
UE::CaptureManager::FUnsubscribeRequest::FUnsubscribeRequest()
```

AST · строки 53–56

```
54 Инициализирует — : FControlRequest(CPS::AddressPaths::GUnsubscribe)
55 Пустое тело функции.
```

<a id="sym-857047"></a>

## UE::CaptureManager::FGetStateRequest::FGetStateRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 58 · function

```
UE::CaptureManager::FGetStateRequest::FGetStateRequest()
```

AST · строки 58–61

```
59 Инициализирует — : FControlRequest(CPS::AddressPaths::GGetState)
60 Пустое тело функции.
```

<a id="sym-857048"></a>

## UE::CaptureManager::FStartRecordingTakeRequest::FStartRecordingTakeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 63 · function

```
UE::CaptureManager::FStartRecordingTakeRequest::FStartRecordingTakeRequest(FString InSlateName,uint16 InTakeNumber,TOptional<FString> InSubject,TOptional<FString> InScenario,TOptional<TArray<FString>> InTags)
```

AST · строки 63–75

```
68 Инициализирует — : FControlRequest(CPS::AddressPaths::GStartRecordingTake) , SlateName(MoveTemp(InSlateName)) , TakeNumber(InTakeNumber) , Subject(MoveTemp(InSubject)) , Scenario(MoveTemp(InScenario)) , Tags(MoveTemp(InTags))
74 Пустое тело функции.
```

<a id="sym-857049"></a>

## UE::CaptureManager::FStartRecordingTakeRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 77 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FStartRecordingTakeRequest::GetBody() const
```

AST · строки 77–105

```
79 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
81 Вызывает Body->SetStringField(CPS::Properties::GSlateName, SlateName)
82 Вызывает Body->SetNumberField(CPS::Properties::GTakeNumber, TakeNumber)
83 Если (Subject.IsSet())
85   Вызывает Body->SetStringField(CPS::Properties::GSubject, Subject.GetValue())
88 Если (Scenario.IsSet())
90   Вызывает Body->SetStringField(CPS::Properties::GScenario, Scenario.GetValue())
93 Если (Tags.IsSet())
95   Объявляет — TArray<TSharedPtr<FJsonValue>> TagsJson;
96   Перебор — for (const FString& Tag : Tags.GetValue())
98     Вызывает TagsJson.Add(MakeShared<FJsonValueString>(Tag))
101   Вызывает Body->SetArrayField(CPS::Properties::GTags, TagsJson)
104 Возвращает Body
```

<a id="sym-857050"></a>

## UE::CaptureManager::FStopRecordingTakeRequest::FStopRecordingTakeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 107 · function

```
UE::CaptureManager::FStopRecordingTakeRequest::FStopRecordingTakeRequest()
```

AST · строки 107–110

```
108 Инициализирует — : FControlRequest(CPS::AddressPaths::GStopRecordingTake)
109 Пустое тело функции.
```

<a id="sym-857051"></a>

## UE::CaptureManager::FAbortRecordingTakeRequest::FAbortRecordingTakeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 112 · function

```
UE::CaptureManager::FAbortRecordingTakeRequest::FAbortRecordingTakeRequest()
```

AST · строки 112–115

```
113 Инициализирует — : FControlRequest(CPS::AddressPaths::GAbortRecordingTake)
114 Пустое тело функции.
```

<a id="sym-857052"></a>

## UE::CaptureManager::FGetTakeListRequest::FGetTakeListRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 117 · function

```
UE::CaptureManager::FGetTakeListRequest::FGetTakeListRequest()
```

AST · строки 117–120

```
118 Инициализирует — : FControlRequest(CPS::AddressPaths::GGetTakeList)
119 Пустое тело функции.
```

<a id="sym-857053"></a>

## UE::CaptureManager::FGetTakeMetadataRequest::FGetTakeMetadataRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 122 · function

```
UE::CaptureManager::FGetTakeMetadataRequest::FGetTakeMetadataRequest(TArray<FString> InNames)
```

AST · строки 122–126

```
123 Инициализирует — : FControlRequest(CPS::AddressPaths::GGetTakeMetadata) , Names(MoveTemp(InNames))
125 Пустое тело функции.
```

<a id="sym-857054"></a>

## UE::CaptureManager::FGetTakeMetadataRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 128 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FGetTakeMetadataRequest::GetBody() const
```

AST · строки 128–141

```
130 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
132 Объявляет — TArray<TSharedPtr<FJsonValue>> NamesJson;
133 Перебор — for (const FString& Name : Names)
135   Вызывает NamesJson.Add(MakeShared<FJsonValueString>(Name))
138 Вызывает Body->SetArrayField(CPS::Properties::GNames, NamesJson)
140 Возвращает Body
```

<a id="sym-857055"></a>

## UE::CaptureManager::FGetStreamingSubjectsRequest::FGetStreamingSubjectsRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 143 · function

```
UE::CaptureManager::FGetStreamingSubjectsRequest::FGetStreamingSubjectsRequest()
```

AST · строки 143–146

```
144 Инициализирует — : FControlRequest(CPS::AddressPaths::GGetStreamingSubjects)
145 Пустое тело функции.
```

<a id="sym-857056"></a>

## UE::CaptureManager::FStartStreamingRequest::FStartStreamingRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 148 · function

```
UE::CaptureManager::FStartStreamingRequest::FStartStreamingRequest(uint16 InStreamPort,TArray<FSubject> InSubjects)
```

AST · строки 148–153

```
149 Инициализирует — : FControlRequest(CPS::AddressPaths::GStartStreaming) , StreamPort(InStreamPort) , Subjects(MoveTemp(InSubjects))
152 Пустое тело функции.
```

<a id="sym-857057"></a>

## UE::CaptureManager::FStartStreamingRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 155 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FStartStreamingRequest::GetBody() const
```

AST · строки 155–174

```
157 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
158 Вызывает Body->SetNumberField(CPS::Properties::GStreamPort, StreamPort)
160 Объявляет — TArray<TSharedPtr<FJsonValue>> SubjectsJson;
161 Перебор — for (const FSubject& Subject : Subjects)
163   Объявляет — TSharedPtr<FJsonObject> SubjectObject = MakeShared<FJsonObject>();
164   Вызывает SubjectObject->SetField(CPS::Properties::GId, MakeShared<FJsonValueString>(Subject.Id))
165   Если (Subject.Name.IsSet())
167     Вызывает SubjectObject->SetField(CPS::Properties::GName, MakeShared<FJsonValueString>(Subject.Name.GetValue()))
169   Вызывает SubjectsJson.Add(MakeShared<FJsonValueObject>(SubjectObject))
171 Вызывает Body->SetArrayField(CPS::Properties::GSubjects, SubjectsJson)
173 Возвращает Body
```

<a id="sym-857058"></a>

## UE::CaptureManager::FStopStreamingRequest::FStopStreamingRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 176 · function

```
UE::CaptureManager::FStopStreamingRequest::FStopStreamingRequest(TOptional<TArray<FString>> InSubjectIds)
```

AST · строки 176–180

```
177 Инициализирует — : FControlRequest(CPS::AddressPaths::GStopStreaming) , SubjectIds(MoveTemp(InSubjectIds))
179 Пустое тело функции.
```

<a id="sym-857059"></a>

## UE::CaptureManager::FStopStreamingRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 182 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FStopStreamingRequest::GetBody() const
```

AST · строки 182–198

```
184 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
186 Если (SubjectIds.IsSet())
188   Объявляет — TArray<TSharedPtr<FJsonValue>> SubjectIdsJson;
189   Объявляет — const TArray<FString>& SubjectIdsArray = SubjectIds.GetValue();
190   Перебор — for (const FString& SubjectId : SubjectIdsArray)
192     Вызывает SubjectIdsJson.Add(MakeShared<FJsonValueString>(SubjectId))
194   Вызывает Body->SetArrayField(CPS::Properties::GSubjectIds, SubjectIdsJson)
197 Возвращает Body
```

<a id="sym-857060"></a>

## UE::CaptureManager::FListAllCapabilitiesRequest::FListAllCapabilitiesRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 200 · function

```
UE::CaptureManager::FListAllCapabilitiesRequest::FListAllCapabilitiesRequest()
```

AST · строки 200–203

```
201 Инициализирует — : FControlRequest(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, CPS::AddressPaths::GCapabilitiesListAll))
202 Пустое тело функции.
```

<a id="sym-857061"></a>

## UE::CaptureManager::FGetCapabilityPropertyRequest::FGetCapabilityPropertyRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 205 · function

```
UE::CaptureManager::FGetCapabilityPropertyRequest::FGetCapabilityPropertyRequest(FString InCapabilityId,FString InPropertyId)
```

AST · строки 205–212

```
206 Инициализирует — : FControlRequest(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, MoveTemp(InCapabilityId), CPS::AddressPaths::GCapabilityProperties, MoveTemp(InPropertyId), CPS::AddressPaths::GCapabilityPropertyGet))
211 Пустое тело функции.
```

<a id="sym-857062"></a>

## UE::CaptureManager::FSetCapabilityPropertyRequest::FSetCapabilityPropertyRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 214 · function

```
UE::CaptureManager::FSetCapabilityPropertyRequest::FSetCapabilityPropertyRequest(FString InCapabilityId,FString InPropertyId,FCapabilityValue InValue)
```

AST · строки 214–224

```
217 Инициализирует — : FControlRequest(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, MoveTemp(InCapabilityId), CPS::AddressPaths::GCapabilityProperties, MoveTemp(InPropertyId), CPS::AddressPaths::GCapabilityPropertySet))
223 Записывает в Value значение MoveTemp(InValue)
```

<a id="sym-857063"></a>

## UE::CaptureManager::FSetCapabilityPropertyRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 226 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FSetCapabilityPropertyRequest::GetBody() const
```

AST · строки 226–231

```
228 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
229 Вызывает FCapabilityUtilities::SetProperJsonFieldType(CPS::Capabilities::GValue, Value, Body)
230 Возвращает Body
```

<a id="sym-857064"></a>

## UE::CaptureManager::FExecuteCapabilityCommandRequest::FExecuteCapabilityCommandRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 233 · function

```
UE::CaptureManager::FExecuteCapabilityCommandRequest::FExecuteCapabilityCommandRequest(FString InCapabilityId,FString InCommandId,FCapabilityValues InArguments)
```

AST · строки 233–243

```
236 Инициализирует — : FControlRequest(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, MoveTemp(InCapabilityId), CPS::AddressPaths::GCapabilityCommands, MoveTemp(InCommandId), CPS::AddressPaths::GCapabilityCommandExecute))
242 Записывает в Arguments значение MoveTemp(InArguments)
```

<a id="sym-857065"></a>

## UE::CaptureManager::FExecuteCapabilityCommandRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 245 · function

```
TSharedPtr<FJsonObject> UE::CaptureManager::FExecuteCapabilityCommandRequest::GetBody() const
```

AST · строки 245–259

```
247 Если (Arguments.Num() > 0)
249   Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
250   Объявляет — TSharedPtr<FJsonObject> JsonArguments = MakeShared<FJsonObject>();
251   Перебор — for (const TPair<FString, FCapabilityValue>& Argument : Arguments)
253     Вызывает FCapabilityUtilities::SetProperJsonFieldType(Argument.Key, Argument.Value, JsonArguments)
255   Вызывает Body->SetObjectField(CPS::Capabilities::GArguments, JsonArguments)
256   Возвращает Body
258 Возвращает nullptr
```

<a id="sym-857066"></a>

## UE::CaptureManager::FCapabilitySubscribeRequest::FCapabilitySubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 261 · function

```
UE::CaptureManager::FCapabilitySubscribeRequest::FCapabilitySubscribeRequest(FString InCapabilityId)
```

AST · строки 261–267

```
262 Инициализирует — : FControlRequest(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, InCapabilityId, CPS::AddressPaths::GCapabilityEvents, CPS::AddressPaths::GCapabilityEventSubscribe))
266 Пустое тело функции.
```

<a id="sym-857067"></a>

## UE::CaptureManager::FCapabilityUnsubscribeRequest::FCapabilityUnsubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlRequest.cpp, строка 269 · function

```
UE::CaptureManager::FCapabilityUnsubscribeRequest::FCapabilityUnsubscribeRequest(FString InCapabilityId)
```

AST · строки 269–275

```
270 Инициализирует — : FControlRequest(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, InCapabilityId, CPS::AddressPaths::GCapabilityEvents, CPS::AddressPaths::GCapabilityEventUnsubscribe))
274 Пустое тело функции.
```

<a id="sym-857068"></a>

## UE::CaptureManager::FControlResponse::FControlResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 15 · function

```
UE::CaptureManager::FControlResponse::FControlResponse(FString InAddressPath)
```

AST · строки 15–18

```
16 Инициализирует — : AddressPath(MoveTemp(InAddressPath))
17 Пустое тело функции.
```

<a id="sym-857069"></a>

## UE::CaptureManager::FControlResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 20 · function

```
TProtocolResult<void> UE::CaptureManager::FControlResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 20–28

```
22 Если (InBody.IsValid() && !InBody->Values.IsEmpty())
24   Возвращает FCaptureProtocolError("Response must NOT have a body")
27 Возвращает ResultOk
```

<a id="sym-857070"></a>

## UE::CaptureManager::FControlResponse::SetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 30 · function

```
void UE::CaptureManager::FControlResponse::SetAddressPath(const FString & InAddressPath)
```

Выполняет присваивание AddressPath из InAddressPath. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 30–33

```
32 Записывает в AddressPath значение InAddressPath
```

<a id="sym-857071"></a>

## UE::CaptureManager::FControlResponse::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 35 · function

```
const FString & UE::CaptureManager::FControlResponse::GetAddressPath() const
```

Границы Ctags · строки 35–38

```
37 Возвращает AddressPath
```

<a id="sym-857072"></a>

## UE::CaptureManager::FKeepAliveResponse::FKeepAliveResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 40 · function

```
UE::CaptureManager::FKeepAliveResponse::FKeepAliveResponse()
```

AST · строки 40–43

```
41 Инициализирует — : FControlResponse(CPS::AddressPaths::GKeepAlive)
42 Пустое тело функции.
```

<a id="sym-857073"></a>

## UE::CaptureManager::FStartSessionResponse::FStartSessionResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 45 · function

```
UE::CaptureManager::FStartSessionResponse::FStartSessionResponse()
```

AST · строки 45–48

```
46 Инициализирует — : FControlResponse(CPS::AddressPaths::GStartSession)
47 Пустое тело функции.
```

<a id="sym-857074"></a>

## UE::CaptureManager::FStartSessionResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 50 · function

```
TProtocolResult<void> UE::CaptureManager::FStartSessionResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 50–55

```
52 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GSessionId, SessionId))
54 Возвращает ResultOk
```

<a id="sym-857075"></a>

## UE::CaptureManager::FStartSessionResponse::GetSessionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 57 · function

```
const FString & UE::CaptureManager::FStartSessionResponse::GetSessionId() const
```

Границы Ctags · строки 57–60

```
59 Возвращает SessionId
```

<a id="sym-857076"></a>

## UE::CaptureManager::FStopSessionResponse::FStopSessionResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 62 · function

```
UE::CaptureManager::FStopSessionResponse::FStopSessionResponse()
```

AST · строки 62–65

```
63 Инициализирует — : FControlResponse(CPS::AddressPaths::GStopSession)
64 Пустое тело функции.
```

<a id="sym-857077"></a>

## UE::CaptureManager::FGetServerInformationResponse::FGetServerInformationResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 67 · function

```
UE::CaptureManager::FGetServerInformationResponse::FGetServerInformationResponse()
```

AST · строки 67–70

```
68 Инициализирует — : FControlResponse(CPS::AddressPaths::GGetServerInformation)
69 Пустое тело функции.
```

<a id="sym-857078"></a>

## UE::CaptureManager::FGetServerInformationResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 72 · function

```
TProtocolResult<void> UE::CaptureManager::FGetServerInformationResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 72–84

```
74 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GId, Id))
75 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GName, Name))
76 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GModel, Model))
77 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GPlatformName, PlatformName))
78 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GPlatformVersion, PlatformVersion))
79 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GSoftwareName, SoftwareName))
80 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GSoftwareVersion, SoftwareVersion))
81 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, CPS::Properties::GExportPort, ExportPort))
83 Возвращает ResultOk
```

<a id="sym-857079"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 86 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetId() const
```

Границы Ctags · строки 86–89

```
88 Возвращает Id
```

<a id="sym-857080"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 91 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetName() const
```

Границы Ctags · строки 91–94

```
93 Возвращает Name
```

<a id="sym-857081"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetModel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 96 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetModel() const
```

Границы Ctags · строки 96–99

```
98 Возвращает Model
```

<a id="sym-857082"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetPlatformName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 101 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetPlatformName() const
```

Границы Ctags · строки 101–104

```
103 Возвращает PlatformName
```

<a id="sym-857083"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetPlatformVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 106 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetPlatformVersion() const
```

Границы Ctags · строки 106–109

```
108 Возвращает PlatformVersion
```

<a id="sym-857084"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetSoftwareName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 111 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetSoftwareName() const
```

Границы Ctags · строки 111–114

```
113 Возвращает SoftwareName
```

<a id="sym-857085"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetSoftwareVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 116 · function

```
const FString & UE::CaptureManager::FGetServerInformationResponse::GetSoftwareVersion() const
```

Границы Ctags · строки 116–119

```
118 Возвращает SoftwareVersion
```

<a id="sym-857086"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetExportPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 121 · function

```
uint16 UE::CaptureManager::FGetServerInformationResponse::GetExportPort() const
```

AST · строки 121–124

```
123 Возвращает ExportPort
```

<a id="sym-857087"></a>

## UE::CaptureManager::FSubscribeResponse::FSubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 126 · function

```
UE::CaptureManager::FSubscribeResponse::FSubscribeResponse()
```

AST · строки 126–129

```
127 Инициализирует — : FControlResponse(CPS::AddressPaths::GSubscribe)
128 Пустое тело функции.
```

<a id="sym-857088"></a>

## UE::CaptureManager::FUnsubscribeResponse::FUnsubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 131 · function

```
UE::CaptureManager::FUnsubscribeResponse::FUnsubscribeResponse()
```

AST · строки 131–134

```
132 Инициализирует — : FControlResponse(CPS::AddressPaths::GUnsubscribe)
133 Пустое тело функции.
```

<a id="sym-857089"></a>

## UE::CaptureManager::FGetStateResponse::FGetStateResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 136 · function

```
UE::CaptureManager::FGetStateResponse::FGetStateResponse()
```

AST · строки 136–139

```
137 Инициализирует — : FControlResponse(CPS::AddressPaths::GGetState)
138 Пустое тело функции.
```

<a id="sym-857090"></a>

## UE::CaptureManager::FGetStateResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 141 · function

```
TProtocolResult<void> UE::CaptureManager::FGetStateResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 141–154

```
143 Вызывает CHECK_PARSE(FJsonUtility::ParseBool(InBody, CPS::Properties::GIsRecording, bIsRecording))
146 Объявляет — const TSharedPtr<FJsonObject>* PlatformStatePtr;
147 Объявляет — TProtocolResult<void> Result = FJsonUtility::ParseObject(InBody, CPS::Properties::GPlatformState, PlatformStatePtr);
148 Если (Result.HasValue())
150   Записывает в PlatformState значение *PlatformStatePtr
153 Возвращает ResultOk
```

<a id="sym-857091"></a>

## UE::CaptureManager::FGetStateResponse::IsRecording

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 156 · function

```
bool UE::CaptureManager::FGetStateResponse::IsRecording() const
```

AST · строки 156–159

```
158 Возвращает bIsRecording
```

<a id="sym-857092"></a>

## UE::CaptureManager::FGetStateResponse::GetPlatformState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 161 · function

```
const TSharedPtr<FJsonObject> & UE::CaptureManager::FGetStateResponse::GetPlatformState() const
```

Границы Ctags · строки 161–164

```
163 Возвращает PlatformState
```

<a id="sym-857093"></a>

## UE::CaptureManager::FStartRecordingTakeResponse::FStartRecordingTakeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 166 · function

```
UE::CaptureManager::FStartRecordingTakeResponse::FStartRecordingTakeResponse()
```

AST · строки 166–169

```
167 Инициализирует — : FControlResponse(CPS::AddressPaths::GStartRecordingTake)
168 Пустое тело функции.
```

<a id="sym-857094"></a>

## UE::CaptureManager::FStopRecordingTakeResponse::FStopRecordingTakeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 171 · function

```
UE::CaptureManager::FStopRecordingTakeResponse::FStopRecordingTakeResponse()
```

AST · строки 171–174

```
172 Инициализирует — : FControlResponse(CPS::AddressPaths::GStopRecordingTake)
173 Пустое тело функции.
```

<a id="sym-857095"></a>

## UE::CaptureManager::FAbortRecordingTakeResponse::FAbortRecordingTakeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 176 · function

```
UE::CaptureManager::FAbortRecordingTakeResponse::FAbortRecordingTakeResponse()
```

AST · строки 176–179

```
177 Инициализирует — : FControlResponse(CPS::AddressPaths::GAbortRecordingTake)
178 Пустое тело функции.
```

<a id="sym-857096"></a>

## UE::CaptureManager::FStopRecordingTakeResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 181 · function

```
TProtocolResult<void> UE::CaptureManager::FStopRecordingTakeResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 181–186

```
183 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GName, TakeName))
185 Возвращает ResultOk
```

<a id="sym-857097"></a>

## UE::CaptureManager::FStopRecordingTakeResponse::GetTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 188 · function

```
const FString & UE::CaptureManager::FStopRecordingTakeResponse::GetTakeName() const
```

Границы Ctags · строки 188–191

```
190 Возвращает TakeName
```

<a id="sym-857098"></a>

## UE::CaptureManager::FGetTakeListResponse::FGetTakeListResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 193 · function

```
UE::CaptureManager::FGetTakeListResponse::FGetTakeListResponse()
```

AST · строки 193–196

```
194 Инициализирует — : FControlResponse(CPS::AddressPaths::GGetTakeList)
195 Пустое тело функции.
```

<a id="sym-857099"></a>

## UE::CaptureManager::FGetTakeListResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 198 · function

```
TProtocolResult<void> UE::CaptureManager::FGetTakeListResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 198–209

```
200 Объявляет — const TArray<TSharedPtr<FJsonValue>>* NamesJson;
201 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, CPS::Properties::GNames, NamesJson))
203 Перебор — for (const TSharedPtr<FJsonValue>& NameJson : *NamesJson)
205   Вызывает Names.Add(NameJson->AsString())
208 Возвращает ResultOk
```

<a id="sym-857100"></a>

## UE::CaptureManager::FGetTakeListResponse::GetNames

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 211 · function

```
const TArray<FString> & UE::CaptureManager::FGetTakeListResponse::GetNames() const
```

Границы Ctags · строки 211–214

```
213 Возвращает Names
```

<a id="sym-857101"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::FGetTakeMetadataResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 216 · function

```
UE::CaptureManager::FGetTakeMetadataResponse::FGetTakeMetadataResponse()
```

AST · строки 216–219

```
217 Инициализирует — : FControlResponse(CPS::AddressPaths::GGetTakeMetadata)
218 Пустое тело функции.
```

<a id="sym-857102"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 221 · function

```
TProtocolResult<void> UE::CaptureManager::FGetTakeMetadataResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 221–236

```
223 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TakesJson;
224 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, CPS::Properties::GTakes, TakesJson))
226 Перебор — for (const TSharedPtr<FJsonValue>& TakeJson : *TakesJson)
228   Объявляет — const TSharedPtr<FJsonObject>& TakeJsonObject = TakeJson->AsObject();
230   Объявляет — FTakeObject Take;
231   Вызывает CHECK_PARSE(CreateTakeObject(TakeJsonObject, Take))
232   Вызывает Takes.Add(MoveTemp(Take))
235 Возвращает ResultOk
```

<a id="sym-857103"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::GetTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 238 · function

```
const TArray<FGetTakeMetadataResponse::FTakeObject> & UE::CaptureManager::FGetTakeMetadataResponse::GetTakes() const
```

Границы Ctags · строки 238–241

```
240 Возвращает Takes
```

<a id="sym-857104"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::CreateTakeObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 243 · function

```
TProtocolResult<void> UE::CaptureManager::FGetTakeMetadataResponse::CreateTakeObject(const TSharedPtr<FJsonObject> & InTakeObject,FTakeObject & OutTake) const
```

AST · строки 243–298

```
245 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, CPS::Properties::GName, OutTake.Name))
246 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, CPS::Properties::GSlateName, OutTake.Slate))
247 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InTakeObject, CPS::Properties::GTakeNumber, OutTake.TakeNumber))
248 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, CPS::Properties::GDateTime, OutTake.DateTime))
249 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, CPS::Properties::GAppVersion, OutTake.AppVersion))
250 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InTakeObject, CPS::Properties::GModel, OutTake.Model))
253 Вызывает FJsonUtility::ParseString(InTakeObject, CPS::Properties::GSubject, OutTake.Subject)
254 Вызывает FJsonUtility::ParseString(InTakeObject, CPS::Properties::GScenario, OutTake.Scenario)
256 Объявляет — const TArray<TSharedPtr<FJsonValue>>* TagsJson;
257 Объявляет — TProtocolResult<void> ParseArrayResult = FJsonUtility::ParseArray(InTakeObject, CPS::Properties::GTags, TagsJson);
259 Если (ParseArrayResult.HasValue())
261   Перебор — for (const TSharedPtr<FJsonValue>& TagJson : *TagsJson)
263     Вызывает OutTake.Tags.Add(TagJson->AsString())
267 Объявляет — const TArray<TSharedPtr<FJsonValue>>* FilesJson;
268 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InTakeObject, CPS::Properties::GFiles, FilesJson))
270 Перебор — for (const TSharedPtr<FJsonValue>& FileJson : *FilesJson)
272   Объявляет — const TSharedPtr<FJsonObject>& FileJsonObject = FileJson->AsObject();
273   Объявляет — FFileObject File;
274   Вызывает CHECK_PARSE(CreateFileObject(FileJsonObject, File))
275   Вызывает OutTake.Files.Add(MoveTemp(File))
278 Объявляет — const TSharedPtr<FJsonObject>* VideoMetadata;
279 Объявляет — TProtocolResult<void> ParseVideoObject = FJsonUtility::ParseObject(InTakeObject, CPS::Properties::GVideo, VideoMetadata);
280 Если (ParseVideoObject.HasValue())
282   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, CPS::Properties::GFrames, OutTake.Video.Frames))
283   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, CPS::Properties::GFrameRate, OutTake.Video.FrameRate))
284   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, CPS::Properties::GHeight, OutTake.Video.Height))
285   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*VideoMetadata, CPS::Properties::GWidth, OutTake.Video.Width))
288 Объявляет — const TSharedPtr<FJsonObject>* AudioMetadata;
289 Объявляет — TProtocolResult<void> ParseAudioObject = FJsonUtility::ParseObject(InTakeObject, CPS::Properties::GAudio, AudioMetadata);
290 Если (ParseAudioObject.HasValue())
292   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*AudioMetadata, CPS::Properties::GChannels, OutTake.Audio.Channels))
293   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*AudioMetadata, CPS::Properties::GSampleRate, OutTake.Audio.SampleRate))
294   Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(*AudioMetadata, CPS::Properties::GBitsPerChannel, OutTake.Audio.BitsPerChannel))
297 Возвращает ResultOk
```

<a id="sym-857105"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::CreateFileObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 300 · function

```
TProtocolResult<void> UE::CaptureManager::FGetTakeMetadataResponse::CreateFileObject(const TSharedPtr<FJsonObject> & InFileObject,FFileObject & OutFile) const
```

AST · строки 300–306

```
302 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InFileObject, CPS::Properties::GName, OutFile.Name))
303 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InFileObject, CPS::Properties::GLength, OutFile.Length))
305 Возвращает ResultOk
```

<a id="sym-857106"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::FGetStreamingSubjectsResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 308 · function

```
UE::CaptureManager::FGetStreamingSubjectsResponse::FGetStreamingSubjectsResponse()
```

AST · строки 308–312

```
309 Инициализирует — : FControlResponse(CPS::AddressPaths::GGetStreamingSubjects)
310 Пустое тело функции.
```

<a id="sym-857107"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 314 · function

```
TProtocolResult<void> UE::CaptureManager::FGetStreamingSubjectsResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 314–329

```
316 Объявляет — const TArray<TSharedPtr<FJsonValue>>* SubjectsJson;
317 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, CPS::Properties::GSubjects, SubjectsJson))
319 Перебор — for (const TSharedPtr<FJsonValue>& SubjectJson : *SubjectsJson)
321   Объявляет — const TSharedPtr<FJsonObject>& SubjectJsonObject = SubjectJson->AsObject();
323   Объявляет — FSubject Subject;
324   Вызывает CHECK_PARSE(CreateSubject(SubjectJsonObject, Subject))
325   Вызывает Subjects.Add(MoveTemp(Subject))
328 Возвращает ResultOk
```

<a id="sym-857108"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::GetSubjects

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 331 · function

```
const TArray<FGetStreamingSubjectsResponse::FSubject> & UE::CaptureManager::FGetStreamingSubjectsResponse::GetSubjects() const
```

Границы Ctags · строки 331–334

```
333 Возвращает Subjects
```

<a id="sym-857109"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::CreateSubject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 336 · function

```
TProtocolResult<void> UE::CaptureManager::FGetStreamingSubjectsResponse::CreateSubject(const TSharedPtr<FJsonObject> & InSubjectObject,FSubject & OutSubject) const
```

AST с фрагментами · строки 336–349

```
338 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InSubjectObject, CPS::Properties::GId, OutSubject.Id))
339 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InSubjectObject, CPS::Properties::GName, OutSubject.Name))
341 Объявляет — const TSharedPtr<FJsonObject>* AnimationMetadataObject;
342 Вызывает CHECK_PARSE(FJsonUtility::ParseObject(InSubjectObject, CPS::Properties::GAnimationMetadata, AnimationMetadataObject))
344 Объявляет — FAnimationMetadata AnimationMetadata;
345 Записывает в CHECK_PARSE(CreateAnimationMetadata(*AnimationMetadataObject, AnimationMetadata)) OutSubject.AnimationMetadata значение MoveTemp(AnimationMetadata)
348 Возвращает ResultOk
```

<a id="sym-857110"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::CreateAnimationMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 351 · function

```
TProtocolResult<void> UE::CaptureManager::FGetStreamingSubjectsResponse::CreateAnimationMetadata(const TSharedPtr<FJsonObject> & InAnimationObject,FAnimationMetadata & OutAnimation) const
```

AST с фрагментами · строки 351–364

```
353 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InAnimationObject, CPS::Properties::GType, OutAnimation.Type))
354 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InAnimationObject, CPS::Properties::GVersion, OutAnimation.Version))
356 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ControlsJson;
357 Объявляет — CHECK_PARSE(FJsonUtility::ParseArray(InAnimationObject, CPS::Properties::GControls, ControlsJson))
358 Перебор — for (const TSharedPtr<FJsonValue>& ControlJson : *ControlsJson)
360   Вызывает OutAnimation.Controls.Add(ControlJson->AsString())
363 Возвращает ResultOk
```

<a id="sym-857111"></a>

## UE::CaptureManager::FStartStreamingResponse::FStartStreamingResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 366 · function

```
UE::CaptureManager::FStartStreamingResponse::FStartStreamingResponse()
```

AST · строки 366–369

```
367 Инициализирует — : FControlResponse(CPS::AddressPaths::GStartStreaming)
368 Пустое тело функции.
```

<a id="sym-857112"></a>

## UE::CaptureManager::FStopStreamingResponse::FStopStreamingResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 371 · function

```
UE::CaptureManager::FStopStreamingResponse::FStopStreamingResponse()
```

AST · строки 371–374

```
372 Инициализирует — : FControlResponse(CPS::AddressPaths::GStopStreaming)
373 Пустое тело функции.
```

<a id="sym-857113"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::FListAllCapabilitiesResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 376 · function

```
UE::CaptureManager::FListAllCapabilitiesResponse::FListAllCapabilitiesResponse()
```

AST · строки 376–379

```
377 Инициализирует — : FControlResponse(FPaths::Combine(CPS::AddressPaths::GCapabilitiesRoot, CPS::AddressPaths::GCapabilitiesListAll))
378 Пустое тело функции.
```

<a id="sym-857114"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 381 · function

```
TProtocolResult<void> UE::CaptureManager::FListAllCapabilitiesResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 381–407

```
383 Если (!InBody.IsValid())
385   Возвращает FCaptureProtocolError(TEXT("Body not found in capabilities list all response."))
388 Объявляет — const TArray<TSharedPtr<FJsonValue>>* CapabilitiesPtr;
389 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, CPS::Capabilities::GValue, CapabilitiesPtr))
391 Перебор — for (const TSharedPtr<FJsonValue>& JsonValue : *CapabilitiesPtr)
393   Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
395   Объявляет — TProtocolResult<FCapability> CapabilityResult = ParseCapability(JsonObject);
396   Если (CapabilityResult.IsValid())
398     Вызывает Capabilities.Add(MoveTemp(CapabilityResult.GetValue()))
400   Иначе
402     Возвращает CapabilityResult.GetError()
406 Возвращает ResultOk
```

<a id="sym-857115"></a>

## UE::CaptureManager::CpsAccessStringToEnum

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 409 · function

```
TProtocolResult<void> UE::CaptureManager::CpsAccessStringToEnum(const FString & InAccessString,ECapabilityAccess::Type & OutType)
```

AST · строки 409–424

```
411 Если (InAccessString == CPS::Capabilities::GReadOnly)
413   Записывает в OutType значение ECapabilityAccess::Type::ReadOnly
415 Иначе
415   Если (InAccessString == CPS::Capabilities::GReadWrite)
417     Записывает в OutType значение ECapabilityAccess::Type::ReadWrite
419   Иначе
421     Возвращает FCaptureProtocolError(FString::Format(TEXT("Invalid access type value: {0}"), { InAccessString }))
423 Возвращает ResultOk
```

<a id="sym-857116"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::ParseCapability

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 426 · function

```
TProtocolResult<FCapability> UE::CaptureManager::FListAllCapabilitiesResponse::ParseCapability(const TSharedPtr<FJsonObject> & InJsonObject)
```

AST · строки 426–584

```
428 Объявляет — FCapability Capability;
430 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InJsonObject, CPS::Capabilities::GId, Capability.Id))
431 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InJsonObject, CPS::Capabilities::GName, Capability.Name))
433 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonProperties;
434 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InJsonObject, CPS::Capabilities::GProperties, JsonProperties))
436 Перебор — for (const TSharedPtr<FJsonValue>& Value : *JsonProperties)
438   Объявляет — TSharedPtr<FJsonObject> JsonProperty = Value->AsObject();
439   Объявляет — FCapabilityProperty Property;
441   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonProperty, CPS::Capabilities::GId, Property.Id))
442   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonProperty, CPS::Capabilities::GName, Property.Name))
444   Объявляет — FString PropertyTypeString;
445   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonProperty, CPS::Capabilities::GType, PropertyTypeString))
446   Вызывает CHECK_PARSE(FCapabilityUtilities::TypeStringToEnum(PropertyTypeString, Property.Type))
448   Объявляет — FString PropertyAccessString;
449   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonProperty, CPS::Capabilities::GAccess, PropertyAccessString))
450   Вызывает CHECK_PARSE(CpsAccessStringToEnum(PropertyAccessString, Property.Access))
452   Если (JsonProperty->HasField(CPS::Capabilities::GMin))
454     Объявляет — TVariant<int32, float> MinVal;
456     Объявляет — float MinLimit;
457     Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(JsonProperty, CPS::Capabilities::GMin, MinLimit))
459     Если (Property.Type == ECapabilityValue::Type::Integer)
461       Вызывает MinVal.Set<int32>(MinLimit)
463     Иначе
465       Вызывает MinVal.Set<float>(MinLimit)
467     Вызывает Property.Min.Emplace(MoveTemp(MinVal))
470   Если (JsonProperty->HasField(CPS::Capabilities::GMax))
472     Объявляет — TVariant<int32, float> MaxVal;
474     Объявляет — float MaxLimit;
475     Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(JsonProperty, CPS::Capabilities::GMax, MaxLimit))
477     Если (Property.Type == ECapabilityValue::Type::Integer)
479       Вызывает MaxVal.Set<int32>(MaxLimit)
481     Иначе
483       Вызывает MaxVal.Set<float>(MaxLimit)
485     Вызывает Property.Max.Emplace(MoveTemp(MaxVal))
488   Если (Property.Type == ECapabilityValue::Type::Enum)
490     Объявляет — TArray<FString> EnumOptions;
491     Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonEnumOptions;
492     Вызывает CHECK_PARSE(FJsonUtility::ParseArray(JsonProperty, CPS::Capabilities::GEnumOptions, JsonEnumOptions))
494     Перебор — for (const TSharedPtr<FJsonValue>& EnumOption : *JsonEnumOptions)
496       Вызывает EnumOptions.Add(EnumOption->AsString())
499     Вызывает Property.EnumOptions.Emplace(MoveTemp(EnumOptions))
502   Вызывает CHECK_PARSE(FCapabilityUtilities::ValueFromJsonObject( JsonProperty, CPS::Capabilities::GCurrentValue, Property.Type, Property.CurrentValue))
505   Вызывает Capability.Properties.Add(Property.Id, MoveTemp(Property))
508 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonCommands;
509 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InJsonObject, CPS::Capabilities::GCommands, JsonCommands))
511 Перебор — for (const TSharedPtr<FJsonValue>& Value : *JsonCommands)
513   Объявляет — TSharedPtr<FJsonObject> JsonCommand = Value->AsObject();
514   Объявляет — FCapabilityCommand Command;
516   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonCommand, CPS::Capabilities::GId, Command.Id))
517   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonCommand, CPS::Capabilities::GName, Command.Name))
519   Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonParameters;
520   Вызывает CHECK_PARSE(FJsonUtility::ParseArray(JsonCommand, CPS::Capabilities::GParameters, JsonParameters))
522   Перебор — for (const TSharedPtr<FJsonValue>& ParameterValue : *JsonParameters)
524     Объявляет — TSharedPtr<FJsonObject> JsonParameter = ParameterValue->AsObject();
525     Объявляет — FCommandParameterDescriptor ParameterDescriptor;
527     Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonParameter, CPS::Capabilities::GName, ParameterDescriptor.Name))
529     Объявляет — FString Type;
530     Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonParameter, CPS::Capabilities::GType, Type))
531     Вызывает CHECK_PARSE(FCapabilityUtilities::TypeStringToEnum(Type, ParameterDescriptor.Type))
533     Вызывает CHECK_PARSE(FJsonUtility::ParseBool(JsonParameter, CPS::Capabilities::GOptional, ParameterDescriptor.Optional))
535     Вызывает CHECK_PARSE(FCapabilityUtilities::ValueFromJsonObject( JsonParameter, CPS::Capabilities::GDefaultValue, ParameterDescriptor.Type, ParameterDescriptor.DefaultValue))
538     Вызывает Command.Parameters.Add(ParameterDescriptor)
541   Если (JsonCommand->HasField(CPS::Capabilities::GReturnType))
543     Объявляет — FString ReturnTypeString;
544     Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonCommand, CPS::Capabilities::GReturnType, ReturnTypeString))
545     Объявляет — ECapabilityValue::Type ReturnType;
546     Вызывает CHECK_PARSE(FCapabilityUtilities::TypeStringToEnum(ReturnTypeString, ReturnType))
547     Записывает в Command.ReturnType значение ReturnType
550   Вызывает Capability.Commands.Add(Command.Id, MoveTemp(Command))
553 Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonEvents;
554 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InJsonObject, CPS::Capabilities::GEvents, JsonEvents))
556 Перебор — for (const TSharedPtr<FJsonValue>& Value : *JsonEvents)
558   Объявляет — TSharedPtr<FJsonObject> JsonEvent = Value->AsObject();
559   Объявляет — FCapabilityEvent Event;
561   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonEvent, CPS::Capabilities::GId, Event.Id))
562   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonEvent, CPS::Capabilities::GName, Event.Name))
564   Объявляет — const TArray<TSharedPtr<FJsonValue>>* JsonArguments;
565   Вызывает CHECK_PARSE(FJsonUtility::ParseArray(JsonEvent, CPS::Capabilities::GArguments, JsonArguments))
567   Перебор — for (const TSharedPtr<FJsonValue>& ArgumentValue : *JsonArguments)
569     Объявляет — TSharedPtr<FJsonObject> JsonArgument = ArgumentValue->AsObject();
571     Объявляет — FEventArgumentDescriptor CpsArgumentDescriptor;
572     Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonArgument, CPS::Capabilities::GName, CpsArgumentDescriptor.Name))
573     Объявляет — FString ArgumentTypeString;
574     Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonArgument, CPS::Capabilities::GType, ArgumentTypeString))
575     Вызывает CHECK_PARSE(FCapabilityUtilities::TypeStringToEnum(ArgumentTypeString, CpsArgumentDescriptor.Type))
577     Вызывает Event.Arguments.Add(MoveTemp(CpsArgumentDescriptor))
580   Вызывает Capability.Events.Add(Event.Id, MoveTemp(Event))
583 Возвращает Capability
```

<a id="sym-857117"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::GetCapabilities

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 586 · function

```
TArray<FCapability> UE::CaptureManager::FListAllCapabilitiesResponse::GetCapabilities()
```

AST · строки 586–589

```
588 Возвращает Capabilities
```

<a id="sym-857118"></a>

## UE::CaptureManager::FSetCapabilityPropertyResponse::FSetCapabilityPropertyResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 591 · function

```
UE::CaptureManager::FSetCapabilityPropertyResponse::FSetCapabilityPropertyResponse()
```

AST · строки 591–594

```
592 Инициализирует — : FControlResponse(CPS::AddressPaths::GCapabilitiesRoot)
593 Пустое тело функции.
```

<a id="sym-857119"></a>

## UE::CaptureManager::FGetCapabilityPropertyResponse::FGetCapabilityPropertyResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 596 · function

```
UE::CaptureManager::FGetCapabilityPropertyResponse::FGetCapabilityPropertyResponse()
```

AST · строки 596–599

```
597 Инициализирует — : FControlResponse(CPS::AddressPaths::GCapabilitiesRoot)
598 Пустое тело функции.
```

<a id="sym-857120"></a>

## UE::CaptureManager::FGetCapabilityPropertyResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 601 · function

```
TProtocolResult<void> UE::CaptureManager::FGetCapabilityPropertyResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 601–611

```
603 Если (!InBody.IsValid())
605   Возвращает FCaptureProtocolError(TEXT("Body not found in capability property operation response."))
608 Записывает в Body значение MoveTemp(InBody)
610 Возвращает ResultOk
```

<a id="sym-857121"></a>

## UE::CaptureManager::FGetCapabilityPropertyResponse::GetValue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 613 · function

```
TProtocolResult<FCapabilityValue> UE::CaptureManager::FGetCapabilityPropertyResponse::GetValue(ECapabilityValue::Type InExpectedType) const
```

AST · строки 613–630

```
615 Если (Body->HasField(CPS::Capabilities::GValue))
617   Объявляет — FCapabilityValue CapabilityValue;
618   Объявляет — TProtocolResult<void> Result = FCapabilityUtilities::ValueFromJsonObject(Body, CPS::Capabilities::GValue, InExpectedType, CapabilityValue);
621   Если (Result.HasError())
623     Возвращает Result.GetError()
626   Возвращает CapabilityValue
629 Возвращает FCaptureProtocolError(TEXT("Command execution did not return value."))
```

<a id="sym-857122"></a>

## UE::CaptureManager::FExecuteCapabilityCommandResponse::FExecuteCapabilityCommandResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 632 · function

```
UE::CaptureManager::FExecuteCapabilityCommandResponse::FExecuteCapabilityCommandResponse()
```

AST · строки 632–635

```
633 Инициализирует — : FControlResponse(CPS::AddressPaths::GCapabilitiesRoot)
634 Пустое тело функции.
```

<a id="sym-857123"></a>

## UE::CaptureManager::FExecuteCapabilityCommandResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 637 · function

```
TProtocolResult<void> UE::CaptureManager::FExecuteCapabilityCommandResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 637–647

```
639 Если (!InBody.IsValid())
641   Возвращает FCaptureProtocolError(TEXT("Body not found in capability execute command operation response."))
644 Записывает в Body значение MoveTemp(InBody)
646 Возвращает ResultOk
```

<a id="sym-857124"></a>

## UE::CaptureManager::FExecuteCapabilityCommandResponse::GetReturnValue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 649 · function

```
TProtocolResult<FCapabilityValue> UE::CaptureManager::FExecuteCapabilityCommandResponse::GetReturnValue(ECapabilityValue::Type InExpectedType) const
```

AST · строки 649–667

```
651 Если (!Body->HasField(CPS::Capabilities::GValue))
653   Возвращает FCaptureProtocolError(TEXT("Command execution did not return value."))
656 Объявляет — FCapabilityValue CapabilityValue;
658 Объявляет — TProtocolResult<void> Result = FCapabilityUtilities::ValueFromJsonObject(Body, CPS::Capabilities::GValue, InExpectedType, CapabilityValue);
660 Если (Result.HasError())
662   Объявляет — FString Message = FString::Format(TEXT("Failed to convert command return value to an expected type: {0}"), { *Result.GetError().GetMessage() });
663   Возвращает FCaptureProtocolError(MoveTemp(Message))
666 Возвращает CapabilityValue
```

<a id="sym-857125"></a>

## UE::CaptureManager::FCapabilitySubscribeResponse::FCapabilitySubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 669 · function

```
UE::CaptureManager::FCapabilitySubscribeResponse::FCapabilitySubscribeResponse()
```

AST · строки 669–672

```
670 Инициализирует — : FControlResponse(CPS::AddressPaths::GCapabilitiesRoot)
671 Пустое тело функции.
```

<a id="sym-857126"></a>

## UE::CaptureManager::FCapabilityUnsubscribeResponse::FCapabilityUnsubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlResponse.cpp, строка 674 · function

```
UE::CaptureManager::FCapabilityUnsubscribeResponse::FCapabilityUnsubscribeResponse()
```

AST · строки 674–677

```
675 Инициализирует — : FControlResponse(CPS::AddressPaths::GCapabilitiesRoot)
676 Пустое тело функции.
```

<a id="sym-857127"></a>

## UE::CaptureManager::FControlUpdateCreator::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 13 · function

```
TProtocolResult<TSharedRef<FControlUpdate>> UE::CaptureManager::FControlUpdateCreator::Create(const FString & InAddressPath)
```

AST · строки 13–55

```
15 Если (InAddressPath == CPS::AddressPaths::GSessionStopped)
17   Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FSessionStopped>())
19 Иначе
19   Если (InAddressPath == CPS::AddressPaths::GTakeAdded)
21     Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FTakeAddedUpdate>())
23   Иначе
23     Если (InAddressPath == CPS::AddressPaths::GTakeRemoved)
25       Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FTakeRemovedUpdate>())
27     Иначе
27       Если (InAddressPath == CPS::AddressPaths::GTakeUpdated)
29         Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FTakeUpdatedUpdate>())
31       Иначе
31         Если (InAddressPath == CPS::AddressPaths::GRecordingStatus)
33           Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FRecordingStatusUpdate>())
35         Иначе
35           Если (InAddressPath == CPS::AddressPaths::GDiskCapacity)
37             Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FDiskCapacityUpdate>())
39           Иначе
39             Если (InAddressPath == CPS::AddressPaths::GBattery)
41               Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FBatteryPercentageUpdate>())
43             Иначе
43               Если (InAddressPath == CPS::AddressPaths::GThermalState)
45                 Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FThermalStateUpdate>())
47               Иначе
47                 Если (InAddressPath.StartsWith(CPS::AddressPaths::GCapabilitiesRoot))
49                   Возвращает TProtocolResult<TSharedRef<FControlUpdate>>(MakeShared<FEventUpdate>(InAddressPath))
51                 Иначе
53                   Возвращает FCaptureProtocolError(TEXT("Unknown update arrived"))
```

<a id="sym-857128"></a>

## UE::CaptureManager::FControlUpdate::FControlUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 57 · function

```
UE::CaptureManager::FControlUpdate::FControlUpdate(FString InAddressPath)
```

AST · строки 57–60

```
58 Инициализирует — : AddressPath(MoveTemp(InAddressPath))
59 Пустое тело функции.
```

<a id="sym-857129"></a>

## UE::CaptureManager::FControlUpdate::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 62 · function

```
const FString & UE::CaptureManager::FControlUpdate::GetAddressPath() const
```

Границы Ctags · строки 62–65

```
64 Возвращает AddressPath
```

<a id="sym-857130"></a>

## UE::CaptureManager::FControlUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 67 · function

```
TProtocolResult<void> UE::CaptureManager::FControlUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 67–75

```
69 Если (InBody.IsValid() && !InBody->Values.IsEmpty())
71   Возвращает FCaptureProtocolError("Update must NOT have a body")
74 Возвращает ResultOk
```

<a id="sym-857131"></a>

## UE::CaptureManager::FSessionStopped::FSessionStopped

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 77 · function

```
UE::CaptureManager::FSessionStopped::FSessionStopped()
```

AST · строки 77–80

```
78 Инициализирует — : FControlUpdate(CPS::AddressPaths::GSessionStopped)
79 Пустое тело функции.
```

<a id="sym-857132"></a>

## UE::CaptureManager::FRecordingStatusUpdate::FRecordingStatusUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 82 · function

```
UE::CaptureManager::FRecordingStatusUpdate::FRecordingStatusUpdate()
```

AST · строки 82–85

```
83 Инициализирует — : FControlUpdate(CPS::AddressPaths::GRecordingStatus)
84 Пустое тело функции.
```

<a id="sym-857133"></a>

## UE::CaptureManager::FRecordingStatusUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 87 · function

```
TProtocolResult<void> UE::CaptureManager::FRecordingStatusUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 87–92

```
89 Вызывает CHECK_PARSE(FJsonUtility::ParseBool(InBody, CPS::Properties::GIsRecording, bIsRecording))
91 Возвращает ResultOk
```

<a id="sym-857134"></a>

## UE::CaptureManager::FRecordingStatusUpdate::IsRecording

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 94 · function

```
bool UE::CaptureManager::FRecordingStatusUpdate::IsRecording() const
```

AST · строки 94–97

```
96 Возвращает bIsRecording
```

<a id="sym-857135"></a>

## UE::CaptureManager::FBaseTakeUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 99 · function

```
TProtocolResult<void> UE::CaptureManager::FBaseTakeUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 99–104

```
101 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GName, TakeName))
103 Возвращает ResultOk
```

<a id="sym-857136"></a>

## UE::CaptureManager::FBaseTakeUpdate::GetTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 106 · function

```
const FString & UE::CaptureManager::FBaseTakeUpdate::GetTakeName() const
```

Границы Ctags · строки 106–109

```
108 Возвращает TakeName
```

<a id="sym-857137"></a>

## UE::CaptureManager::FTakeAddedUpdate::FTakeAddedUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 111 · function

```
UE::CaptureManager::FTakeAddedUpdate::FTakeAddedUpdate()
```

AST · строки 111–114

```
112 Инициализирует — : FBaseTakeUpdate(CPS::AddressPaths::GTakeAdded)
113 Пустое тело функции.
```

<a id="sym-857138"></a>

## UE::CaptureManager::FTakeRemovedUpdate::FTakeRemovedUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 116 · function

```
UE::CaptureManager::FTakeRemovedUpdate::FTakeRemovedUpdate()
```

AST · строки 116–119

```
117 Инициализирует — : FBaseTakeUpdate(CPS::AddressPaths::GTakeRemoved)
118 Пустое тело функции.
```

<a id="sym-857139"></a>

## UE::CaptureManager::FTakeUpdatedUpdate::FTakeUpdatedUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 121 · function

```
UE::CaptureManager::FTakeUpdatedUpdate::FTakeUpdatedUpdate()
```

AST · строки 121–124

```
122 Инициализирует — : FBaseTakeUpdate(CPS::AddressPaths::GTakeUpdated)
123 Пустое тело функции.
```

<a id="sym-857140"></a>

## UE::CaptureManager::FDiskCapacityUpdate::FDiskCapacityUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 126 · function

```
UE::CaptureManager::FDiskCapacityUpdate::FDiskCapacityUpdate()
```

AST · строки 126–129

```
127 Инициализирует — : FControlUpdate(CPS::AddressPaths::GDiskCapacity)
128 Пустое тело функции.
```

<a id="sym-857141"></a>

## UE::CaptureManager::FDiskCapacityUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 131 · function

```
TProtocolResult<void> UE::CaptureManager::FDiskCapacityUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 131–137

```
133 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, CPS::Properties::GTotal, Total))
134 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, CPS::Properties::GRemaining, Remaining))
136 Возвращает ResultOk
```

<a id="sym-857142"></a>

## UE::CaptureManager::FDiskCapacityUpdate::GetTotal

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 139 · function

```
uint64 UE::CaptureManager::FDiskCapacityUpdate::GetTotal() const
```

AST · строки 139–142

```
141 Возвращает Total
```

<a id="sym-857143"></a>

## UE::CaptureManager::FDiskCapacityUpdate::GetRemaining

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 144 · function

```
uint64 UE::CaptureManager::FDiskCapacityUpdate::GetRemaining() const
```

AST · строки 144–147

```
146 Возвращает Remaining
```

<a id="sym-857144"></a>

## UE::CaptureManager::FBatteryPercentageUpdate::FBatteryPercentageUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 149 · function

```
UE::CaptureManager::FBatteryPercentageUpdate::FBatteryPercentageUpdate()
```

AST · строки 149–152

```
150 Инициализирует — : FControlUpdate(CPS::AddressPaths::GBattery)
151 Пустое тело функции.
```

<a id="sym-857145"></a>

## UE::CaptureManager::FBatteryPercentageUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 154 · function

```
TProtocolResult<void> UE::CaptureManager::FBatteryPercentageUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 154–159

```
156 Вызывает CHECK_PARSE(FJsonUtility::ParseNumber(InBody, CPS::Properties::GLevel, Level))
158 Возвращает ResultOk
```

<a id="sym-857146"></a>

## UE::CaptureManager::FBatteryPercentageUpdate::GetLevel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 161 · function

```
float UE::CaptureManager::FBatteryPercentageUpdate::GetLevel() const
```

AST · строки 161–164

```
163 Возвращает Level
```

<a id="sym-857147"></a>

## UE::CaptureManager::FThermalStateUpdate::FThermalStateUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 166 · function

```
UE::CaptureManager::FThermalStateUpdate::FThermalStateUpdate()
```

AST · строки 166–169

```
167 Инициализирует — : FControlUpdate(CPS::AddressPaths::GThermalState)
168 Пустое тело функции.
```

<a id="sym-857148"></a>

## UE::CaptureManager::FThermalStateUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 171 · function

```
TProtocolResult<void> UE::CaptureManager::FThermalStateUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 171–183

```
173 Объявляет — FString StateStr;
174 Вызывает CHECK_PARSE(FJsonUtility::ParseString(InBody, CPS::Properties::GState, StateStr))
176 Записывает в State значение ConvertState(StateStr)
177 Если (State == EState::Invalid)
179   Возвращает FCaptureProtocolError("Invalid thermal state provided: " + StateStr)
182 Возвращает ResultOk
```

<a id="sym-857149"></a>

## UE::CaptureManager::FThermalStateUpdate::GetState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 185 · function

```
FThermalStateUpdate::EState UE::CaptureManager::FThermalStateUpdate::GetState() const
```

AST · строки 185–188

```
187 Возвращает State
```

<a id="sym-857150"></a>

## UE::CaptureManager::FThermalStateUpdate::ConvertState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 190 · function

```
FThermalStateUpdate::EState UE::CaptureManager::FThermalStateUpdate::ConvertState(const FString & InStateString)
```

AST · строки 190–212

```
192 Если (InStateString == CPS::Properties::GNominal)
194   Возвращает EState::Nominal
196 Иначе
196   Если (InStateString == CPS::Properties::GFair)
198     Возвращает EState::Fair
200   Иначе
200     Если (InStateString == CPS::Properties::GSerious)
202       Возвращает EState::Serious
204     Иначе
204       Если (InStateString == CPS::Properties::GCritical)
206         Возвращает EState::Critical
208       Иначе
210         Возвращает EState::Invalid
```

<a id="sym-857151"></a>

## UE::CaptureManager::FEventUpdate::FEventUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 214 · function

```
UE::CaptureManager::FEventUpdate::FEventUpdate(FString InAddressPath)
```

AST · строки 214–217

```
215 Инициализирует — : FControlUpdate(MoveTemp(InAddressPath))
216 Пустое тело функции.
```

<a id="sym-857152"></a>

## UE::CaptureManager::FEventUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 219 · function

```
TProtocolResult<void> UE::CaptureManager::FEventUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

AST · строки 219–240

```
221 Если (!InBody.IsValid())
223   Возвращает FCaptureProtocolError(TEXT("Body not found in capability event update."))
226 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ArgumentsPtr;
227 Вызывает CHECK_PARSE(FJsonUtility::ParseArray(InBody, CPS::Capabilities::GArguments, ArgumentsPtr))
229 Перебор — for (TSharedPtr<FJsonValue> JsonValue : *ArgumentsPtr)
231   Объявляет — TSharedPtr<FJsonObject> JsonObject = JsonValue->AsObject();
233   Объявляет — FString ArgumentId;
234   Вызывает CHECK_PARSE(FJsonUtility::ParseString(JsonObject, CPS::Capabilities::GId, ArgumentId))
236   Вызывает Arguments.Add(MoveTemp(ArgumentId), MoveTemp(JsonObject))
239 Возвращает ResultOk
```

<a id="sym-857153"></a>

## UE::CaptureManager::FEventUpdate::GetArguments

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Control/Messages/ControlUpdate.cpp, строка 242 · function

```
const TProtocolResult<TMap<FString,FCapabilityValue>> UE::CaptureManager::FEventUpdate::GetArguments(const TArray<FEventArgumentDescriptor> & InArgumentsDescriptor) const
```

AST · строки 242–266

```
244 Объявляет — TMap<FString, FCapabilityValue> ArgumentValues;
246 Объявляет — TArray<FString> ArgumentNames;
248 Перебор — for (const FEventArgumentDescriptor& ArgumentDescriptor : InArgumentsDescriptor)
250   Объявляет — const TSharedPtr<FJsonObject>* JsonObjectPtr = Arguments.Find(ArgumentDescriptor.Name);
251   Объявляет — const ECapabilityValue::Type ArgumentType = ArgumentDescriptor.Type;
252   Если (JsonObjectPtr)
254     Объявляет — FCapabilityValue CapabilityValue;
255     Объявляет — TProtocolResult<void> Result = FCapabilityUtilities::ValueFromJsonObject(*JsonObjectPtr, CPS::Capabilities::GValue, ArgumentType, CapabilityValue);
256     Если (Result.HasError())
258       Возвращает Result.GetError()
260     Вызывает ArgumentValues.Add({ ArgumentDescriptor.Name, CapabilityValue })
265 Возвращает ArgumentValues
```

<a id="sym-857154"></a>

## UE::CaptureManager::DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 8 · prototype

```
UE::CaptureManager::DEFINE_LOG_CATEGORY(LogCPSDiscoveryCommunication) const
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-857155"></a>

## UE::CaptureManager::FDiscoveryCommunication::FDiscoveryCommunication

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 12 · function

```
UE::CaptureManager::FDiscoveryCommunication::FDiscoveryCommunication()
```

AST · строки 12–15

```
13 Инициализирует — : SynchronizedReceiver(FRunnerType::FOnProcess::CreateRaw(this, &FDiscoveryCommunication::OnProcessReceivedPacket))
14 Пустое тело функции.
```

<a id="sym-857156"></a>

## UE::CaptureManager::FDiscoveryCommunication::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 17 · function

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryCommunication::Start()
```

AST · строки 17–23

```
19 Вызывает CPS_CHECK_VOID_RESULT(Client.Init({ MulticastPort, MulticastAddress }, FOnSocketDataReceived::CreateRaw(this, &FDiscoveryCommunication::OnPacketArrived)))
20 Вызывает CPS_CHECK_VOID_RESULT(Client.Start())
22 Возвращает ResultOk
```

<a id="sym-857157"></a>

## UE::CaptureManager::FDiscoveryCommunication::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 25 · function

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryCommunication::Stop()
```

Возвращает результат Client.Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 25–28

```
27 Возвращает Client.Stop()
```

<a id="sym-857158"></a>

## UE::CaptureManager::FDiscoveryCommunication::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 30 · function

```
void UE::CaptureManager::FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & InEndpoint)
```

AST · строки 30–41

```
32 Объявляет — TProtocolResult<TArray<uint8>> SerializeResult = FDiscoveryPacket::Serialize(InMessage);
34 Если (SerializeResult.HasError())
36   Вызывает UE_LOGF(LogCPSDiscoveryCommunication, Error, "Invalid message: %ls", *(SerializeResult.StealError().GetMessage()))
37   Завершает вызов без значения
40 Вызывает Client.SendMessage(SerializeResult.StealValue(), InEndpoint)
```

<a id="sym-857159"></a>

## UE::CaptureManager::FDiscoveryCommunication::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 43 · function

```
void UE::CaptureManager::FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & InEndpointIp,const uint16 InEndpointPort)
```

AST · строки 43–46

```
45 Вызывает SendMessage(MoveTemp(InMessage), InEndpointIp + TEXT(":") + FString::FromInt(InEndpointPort))
```

<a id="sym-857160"></a>

## UE::CaptureManager::FDiscoveryCommunication::SetReceiveHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 48 · function

```
void UE::CaptureManager::FDiscoveryCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

AST · строки 48–51

```
50 Записывает в OnPacketReceived значение MoveTemp(InReceiveHandler)
```

<a id="sym-857161"></a>

## UE::CaptureManager::FDiscoveryCommunication::OnPacketArrived

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 53 · function

```
void UE::CaptureManager::FDiscoveryCommunication::OnPacketArrived(const FArrayReaderPtr & InPayload,const FIPv4Endpoint & InEndpoint)
```

AST · строки 53–66

```
55 Объявляет — const TArray<uint8>& Payload = *InPayload;
57 Объявляет — TProtocolResult<FDiscoveryPacket> DeserializeResult = FDiscoveryPacket::Deserialize(Payload);
58 Если (DeserializeResult.HasError())
60   Вызывает UE_LOGF(LogCPSDiscoveryCommunication, Error, "Invalid message: %ls", *(DeserializeResult.StealError().GetMessage()))
61   Завершает вызов без значения
64 Объявляет — FDiscoveryPacket Packet = DeserializeResult.StealValue();
65 Вызывает SynchronizedReceiver.Add({ InEndpoint.Address.ToString(), MoveTemp(Packet) })
```

<a id="sym-857162"></a>

## UE::CaptureManager::FDiscoveryCommunication::OnProcessReceivedPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryCommunication.cpp, строка 68 · function

```
void UE::CaptureManager::FDiscoveryCommunication::OnProcessReceivedPacket(FContext InContex)
```

AST · строки 68–71

```
70 Вызывает OnPacketReceived.ExecuteIfBound(MoveTemp(InContex.ServerIp), MoveTemp(InContex.Packet))
```

<a id="sym-857163"></a>

## UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 12 · function

```
UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket(EMessageType InMessageType,TArray<uint8> InPayload)
```

AST · строки 12–16

```
13 Инициализирует — : MessageType(InMessageType) , Payload(MoveTemp(InPayload))
15 Пустое тело функции.
```

<a id="sym-857164"></a>

## UE::CaptureManager::FDiscoveryPacket::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 18 · function

```
TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryPacket::Deserialize(const TConstArrayView<uint8> & InData)
```

AST · строки 18–54

```
20 Если (InData.Num() < Header.Num() + 2 + 1)
22   Возвращает FCaptureProtocolError(TEXT("Message with incorrect number of bytes arrived"))
25 Объявляет — const uint8* Data = InData.GetData();
26 Объявляет — int32 Result = FMemory::Memcmp(Data, Header.GetData(), Header.Num());
27 Если (Result != 0)
29   Возвращает FCaptureProtocolError(TEXT("Message with incorrect header arrived"))
31 Обновляет Data операцией += с Header.Num()
33 Объявляет — const uint16 PacketVersion = *reinterpret_cast<const uint16*>(Data);
35 Если (PacketVersion != Version)
37   Возвращает FCaptureProtocolError(FString::Format(TEXT("Incompatible discovery packet version {0}"), { PacketVersion }))
39 Обновляет Data операцией += с sizeof(Version)
41 Объявляет — EMessageType MessageType = ToMessageType(*Data);
43 Если (MessageType == EMessageType::Invalid)
45   Возвращает FCaptureProtocolError(TEXT("Invalid message type field"))
48 Объявляет — FDiscoveryPacket Packet;
50 Записывает в Packet.MessageType значение MessageType
51 Записывает в Packet.Payload значение InData.RightChop(Header.Num() + sizeof(PacketVersion) + sizeof(MessageType))
53 Возвращает Packet
```

<a id="sym-857165"></a>

## UE::CaptureManager::FDiscoveryPacket::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 56 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FDiscoveryPacket::Serialize(const FDiscoveryPacket & InMessage)
```

AST · строки 56–66

```
58 Объявляет — TArray<uint8> OutData;
60 Вызывает OutData.Append(InMessage.Header.GetData(), InMessage.Header.Num())
61 Вызывает OutData.Append((uint8*) &Version, sizeof(Version))
62 Вызывает OutData.Add(FromMessageType(InMessage.MessageType))
63 Вызывает OutData.Append(InMessage.Payload.GetData(), InMessage.Payload.Num())
65 Возвращает OutData
```

<a id="sym-857166"></a>

## UE::CaptureManager::FDiscoveryPacket::GetMessageType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 68 · function

```
const FDiscoveryPacket::EMessageType UE::CaptureManager::FDiscoveryPacket::GetMessageType() const
```

AST · строки 68–71

```
70 Возвращает MessageType
```

<a id="sym-857167"></a>

## UE::CaptureManager::FDiscoveryPacket::GetPayload

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 73 · function

```
const TArray<uint8> & UE::CaptureManager::FDiscoveryPacket::GetPayload() const
```

Границы Ctags · строки 73–76

```
75 Возвращает Payload
```

<a id="sym-857168"></a>

## UE::CaptureManager::FDiscoveryPacket::ToMessageType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 78 · function

```
FDiscoveryPacket::EMessageType UE::CaptureManager::FDiscoveryPacket::ToMessageType(uint8 InMessageType)
```

AST · строки 78–96

```
80 Если (InMessageType == static_cast<uint8>(EMessageType::Request))
82   Возвращает EMessageType::Request
84 Иначе
84   Если (InMessageType == static_cast<uint8>(EMessageType::Response))
86     Возвращает EMessageType::Response
88   Иначе
88     Если (InMessageType == static_cast<uint8>(EMessageType::Notify))
90       Возвращает EMessageType::Notify
92     Иначе
94       Возвращает EMessageType::Invalid
```

<a id="sym-857169"></a>

## UE::CaptureManager::FDiscoveryPacket::FromMessageType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Communication/DiscoveryPacket.cpp, строка 98 · function

```
uint8 UE::CaptureManager::FDiscoveryPacket::FromMessageType(EMessageType InMessageType)
```

AST · строки 98–111

```
100 Выбор ветви — switch (InMessageType)
102   Ветка EMessageType::Request
103     Возвращает 0
104   Ветка EMessageType::Response
105     Возвращает 1
106   Ветка EMessageType::Notify
107     Возвращает 2
108   Ветка default
109     Возвращает MAX_uint8
```

<a id="sym-857170"></a>

## UE::CaptureManager::DEFINE_LOG_CATEGORY

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 8 · function

```
UE::CaptureManager::DEFINE_LOG_CATEGORY(LogCPSDiscoveryMessenger)
```

Границы Ctags · строки 8–12

```
11 Пустое тело функции.
```

<a id="sym-857171"></a>

## UE::CaptureManager::FDiscoveryMessenger::~FDiscoveryMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 14 · function

```
UE::CaptureManager::FDiscoveryMessenger::~FDiscoveryMessenger()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 14–17

```
16 Вызывает Stop()
```

<a id="sym-857172"></a>

## UE::CaptureManager::FDiscoveryMessenger::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 19 · function

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryMessenger::Start()
```

AST · строки 19–27

```
21 Вызывает CPS_CHECK_VOID_RESULT(Communication.Start())
23 Вызывает Communication.SetReceiveHandler( FDiscoveryCommunication::FOnPacketReceived::CreateRaw(this, &FDiscoveryMessenger::OnPacketArrived))
26 Возвращает ResultOk
```

<a id="sym-857173"></a>

## UE::CaptureManager::FDiscoveryMessenger::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 29 · function

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryMessenger::Stop()
```

Возвращает результат Communication.Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Communication.Stop()
```

<a id="sym-857174"></a>

## UE::CaptureManager::FDiscoveryMessenger::SendRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 34 · function

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryMessenger::SendRequest()
```

AST · строки 34–48

```
36 Объявляет — FDiscoveryRequest Request;
37 Объявляет — TProtocolResult<FDiscoveryPacket> SerializeResult = FDiscoveryRequest::Serialize(Request);
39 Если (SerializeResult.HasError())
41   Возвращает FCaptureProtocolError(TEXT("Failed to serialize request"))
44 Объявляет — FDiscoveryPacket Packet = SerializeResult.GetValue();
45 Вызывает Communication.SendMessage(MoveTemp(Packet), FDiscoveryCommunication::MulticastAddress, FDiscoveryCommunication::MulticastPort)
47 Возвращает ResultOk
```

<a id="sym-857175"></a>

## UE::CaptureManager::FDiscoveryMessenger::SetResponseHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 50 · function

```
void UE::CaptureManager::FDiscoveryMessenger::SetResponseHandler(FOnResponseArrived InOnResponse)
```

AST · строки 50–53

```
52 Записывает в OnResponse значение MoveTemp(InOnResponse)
```

<a id="sym-857176"></a>

## UE::CaptureManager::FDiscoveryMessenger::SetNotifyHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 55 · function

```
void UE::CaptureManager::FDiscoveryMessenger::SetNotifyHandler(FOnNotifyArrived InOnNotify)
```

AST · строки 55–58

```
57 Записывает в OnNotify значение MoveTemp(InOnNotify)
```

<a id="sym-857177"></a>

## UE::CaptureManager::FDiscoveryMessenger::OnPacketArrived

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/DiscoveryMessenger.cpp, строка 60 · function

```
void UE::CaptureManager::FDiscoveryMessenger::OnPacketArrived(FString InServerIp,FDiscoveryPacket InPacket)
```

AST · строки 60–102

```
62 Объявляет — const TArray<uint8>& Payload = InPacket.GetPayload();
64 Если (InPacket.GetMessageType() == FDiscoveryPacket::EMessageType::Request)
67   Завершает вызов без значения
69 Иначе
69   Если (InPacket.GetMessageType() == FDiscoveryPacket::EMessageType::Response)
71     Объявляет — TProtocolResult<FDiscoveryResponse> DeserializeResult = FDiscoveryResponse::Deserialize(InPacket);
73     Если (DeserializeResult.HasError())
75       Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Failed to parse the response message.")
76       Завершает вызов без значения
79     Объявляет — FDiscoveryResponse Response = DeserializeResult.StealValue();
81     Вызывает OnResponse.ExecuteIfBound(MoveTemp(InServerIp), MoveTemp(Response))
83   Иначе
83     Если (InPacket.GetMessageType() == FDiscoveryPacket::EMessageType::Notify)
85       Объявляет — TProtocolResult<FDiscoveryNotify> DeserializeResult = FDiscoveryNotify::Deserialize(InPacket);
87       Если (DeserializeResult.HasError())
89         Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Failed to parse the notify message.")
90         Завершает вызов без значения
93       Объявляет — FDiscoveryNotify Notify = DeserializeResult.StealValue();
95       Вызывает OnNotify.ExecuteIfBound(MoveTemp(InServerIp), MoveTemp(Notify))
97     Иначе
99       Вызывает UE_LOGF(LogCPSDiscoveryMessenger, Error, "Invalid message arrived.")
100       Завершает вызов без значения
```

<a id="sym-857178"></a>

## UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 13 · function

```
UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify(FServerId InServerId,uint16 InControlPort,EConnectionState InConnectionState,TArray<uint16> InSupportedVersions)
```

AST · строки 13–19

```
14 Инициализирует — : ServerId(MoveTemp(InServerId)) , ControlPort(InControlPort) , ConnectionState(InConnectionState) , SupportedVersions(MoveTemp(InSupportedVersions))
18 Пустое тело функции.
```

<a id="sym-857179"></a>

## UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 21 · function

```
UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify(FServerId InServerId,FString InServerName,const uint16 InControlPort,const EConnectionState InConnectionState)
```

AST · строки 21–27

```
22 Инициализирует — : ServerId(MoveTemp(InServerId)) , ServerName(MoveTemp(InServerName)) , ControlPort(InControlPort) , ConnectionState(InConnectionState)
26 Пустое тело функции.
```

<a id="sym-857180"></a>

## UE::CaptureManager::FDiscoveryNotify::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 29 · function

```
TProtocolResult<FDiscoveryNotify> UE::CaptureManager::FDiscoveryNotify::Deserialize(const FDiscoveryPacket & InPacket)
```

AST · строки 29–72

```
31 Если (InPacket.GetMessageType() != FDiscoveryPacket::EMessageType::Notify)
33   Возвращает FCaptureProtocolError(TEXT("Attempted to deserialize a packet as a 'notify' type but the packet message type does not match."))
36 Объявляет — FMemoryReaderView PayloadReader(InPacket.GetPayload());
38 Если (PayloadReader.TotalSize() < MinPayloadSize)
40   Возвращает FCaptureProtocolError(TEXT("Invalid number of bytes"))
44 Объявляет — FServerId ServerId;
45 Операция — PayloadReader << ServerId
48 Объявляет — uint8 ServerNameLength;
49 Операция — PayloadReader << ServerNameLength
52 Объявляет — TArray<uint8> ServerNameBytes;
53 Вызывает ServerNameBytes.SetNumUninitialized(ServerNameLength)
54 Вызывает PayloadReader.Serialize(ServerNameBytes.GetData(), ServerNameLength)
55 Объявляет — const auto StringConversion = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(ServerNameBytes.GetData()), ServerNameBytes.Num());
56 Объявляет — FString ServerName(StringConversion);
59 Объявляет — uint16 ControlPort;
60 Операция — PayloadReader << ControlPort
63 Объявляет — uint8 ConnectionState;
64 Операция — PayloadReader << ConnectionState
65 Объявляет — const EConnectionState ConnectionStateEnum = ToConnectionState(ConnectionState);
66 Если (ConnectionStateEnum == EConnectionState::Invalid)
68   Возвращает FCaptureProtocolError(TEXT("Invalid connection state field"))
71 Возвращает FDiscoveryNotify(MoveTemp(ServerId), MoveTemp(ServerName), ControlPort, ConnectionStateEnum)
```

<a id="sym-857181"></a>

## UE::CaptureManager::FDiscoveryNotify::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 74 · function

```
TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryNotify::Serialize(const FDiscoveryNotify & InNotify)
```

AST · строки 74–95

```
76 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*InNotify.GetServerName());
77 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
79 Объявляет — TArray<uint8> Payload;
80 Вызывает Payload.Reserve(InNotify.ServerId.Num() + sizeof(ServerNameLength) + ServerNameLength + sizeof(InNotify.ControlPort) + sizeof(InNotify.ConnectionState))
82 Вызывает Payload.Append(InNotify.ServerId.GetData(), InNotify.ServerId.Num())
83 Вызывает Payload.Append(&ServerNameLength, sizeof(ServerNameLength))
84 Вызывает Payload.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
85 Вызывает Payload.Append((uint8*) &InNotify.ControlPort, sizeof(InNotify.ControlPort))
87 Объявляет — const uint8 ConnectionState = FromConnectionState(InNotify.ConnectionState);
88 Если (ConnectionState == MAX_uint8)
90   Возвращает FCaptureProtocolError(TEXT("Invalid connection state field"))
92 Вызывает Payload.Add(ConnectionState)
94 Возвращает FDiscoveryPacket(FDiscoveryPacket::EMessageType::Notify, MoveTemp(Payload))
```

<a id="sym-857182"></a>

## UE::CaptureManager::FDiscoveryNotify::GetServerId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 97 · function

```
const FDiscoveryNotify::FServerId & UE::CaptureManager::FDiscoveryNotify::GetServerId() const
```

Границы Ctags · строки 97–100

```
99 Возвращает ServerId
```

<a id="sym-857183"></a>

## UE::CaptureManager::FDiscoveryNotify::GetServerName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 102 · function

```
const FString & UE::CaptureManager::FDiscoveryNotify::GetServerName() const
```

Границы Ctags · строки 102–105

```
104 Возвращает ServerName
```

<a id="sym-857184"></a>

## UE::CaptureManager::FDiscoveryNotify::GetControlPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 107 · function

```
uint16 UE::CaptureManager::FDiscoveryNotify::GetControlPort() const
```

AST · строки 107–110

```
109 Возвращает ControlPort
```

<a id="sym-857185"></a>

## UE::CaptureManager::FDiscoveryNotify::GetConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 112 · function

```
FDiscoveryNotify::EConnectionState UE::CaptureManager::FDiscoveryNotify::GetConnectionState() const
```

AST · строки 112–115

```
114 Возвращает ConnectionState
```

<a id="sym-857186"></a>

## UE::CaptureManager::FDiscoveryNotify::GetSupportedVersions

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 118 · function

```
const TArray<uint16> & UE::CaptureManager::FDiscoveryNotify::GetSupportedVersions() const
```

Границы Ctags · строки 118–121

```
120 Возвращает SupportedVersions
```

<a id="sym-857187"></a>

## UE::CaptureManager::FDiscoveryNotify::ToConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 123 · function

```
FDiscoveryNotify::EConnectionState UE::CaptureManager::FDiscoveryNotify::ToConnectionState(uint8 InConnectionState)
```

AST · строки 123–137

```
125 Если (InConnectionState == 0)
127   Возвращает EConnectionState::Offline
129 Иначе
129   Если (InConnectionState == 1)
131     Возвращает EConnectionState::Online
133   Иначе
135     Возвращает EConnectionState::Invalid
```

<a id="sym-857188"></a>

## UE::CaptureManager::FDiscoveryNotify::FromConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryNotify.cpp, строка 139 · function

```
uint8 UE::CaptureManager::FDiscoveryNotify::FromConnectionState(EConnectionState InConnectionState)
```

AST · строки 139–151

```
141 Выбор ветви — switch (InConnectionState)
143   Ветка EConnectionState::Offline
144     Возвращает 0
145   Ветка EConnectionState::Online
146     Возвращает 1
147   Ветка EConnectionState::Invalid
148   Ветка default
149     Возвращает MAX_uint8
```

<a id="sym-857189"></a>

## UE::CaptureManager::FDiscoveryRequest::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryRequest.cpp, строка 11 · function

```
TProtocolResult<FDiscoveryRequest> UE::CaptureManager::FDiscoveryRequest::Deserialize(const FDiscoveryPacket & InPacket)
```

AST · строки 11–24

```
13 Если (InPacket.GetMessageType() != FDiscoveryPacket::EMessageType::Request)
15   Возвращает FCaptureProtocolError(TEXT("Invalid request arrived"))
18 Если (InPacket.GetPayload().Num() != PayloadSize)
20   Возвращает FCaptureProtocolError(TEXT("Invalid number of bytes"))
23 Возвращает FDiscoveryRequest()
```

<a id="sym-857190"></a>

## UE::CaptureManager::FDiscoveryRequest::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryRequest.cpp, строка 26 · function

```
TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryRequest::Serialize(const FDiscoveryRequest & InRequest)
```

AST · строки 26–29

```
28 Возвращает FDiscoveryPacket(FDiscoveryPacket::EMessageType::Request, TArray<uint8>())
```

<a id="sym-857191"></a>

## UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 12 · function

```
UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse(FServerId InServerId,uint16 InControlPort,TArray<uint16> InSupportedVersions)
```

AST · строки 12–17

```
13 Инициализирует — : ServerId(MoveTemp(InServerId)) , ControlPort(InControlPort) , SupportedVersions(MoveTemp(InSupportedVersions))
16 Пустое тело функции.
```

<a id="sym-857192"></a>

## UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 19 · function

```
UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse(FServerId InServerId,FString InServerName,const uint16 InControlPort)
```

AST · строки 19–24

```
20 Инициализирует — : ServerId(MoveTemp(InServerId)) , ServerName(MoveTemp(InServerName)) , ControlPort(InControlPort)
23 Пустое тело функции.
```

<a id="sym-857193"></a>

## UE::CaptureManager::FDiscoveryResponse::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 26 · function

```
TProtocolResult<FDiscoveryResponse> UE::CaptureManager::FDiscoveryResponse::Deserialize(const FDiscoveryPacket & InPacket)
```

AST · строки 26–60

```
28 Если (InPacket.GetMessageType() != FDiscoveryPacket::EMessageType::Response)
30   Возвращает FCaptureProtocolError(TEXT("Attempted to deserialize a packet as a 'response' type but the packet message type does not match."))
33 Объявляет — FMemoryReaderView PayloadReader(InPacket.GetPayload());
35 Если (PayloadReader.TotalSize() < MinPayloadSize)
37   Возвращает FCaptureProtocolError(TEXT("Invalid number of bytes"))
41 Объявляет — FServerId ServerId;
42 Операция — PayloadReader << ServerId
45 Объявляет — uint8 ServerNameLength;
46 Операция — PayloadReader << ServerNameLength
49 Объявляет — TArray<uint8> ServerNameBytes;
50 Вызывает ServerNameBytes.SetNumUninitialized(ServerNameLength)
51 Вызывает PayloadReader.Serialize(ServerNameBytes.GetData(), ServerNameLength)
52 Объявляет — const auto StringConversion = StringCast<TCHAR>(reinterpret_cast<const UTF8CHAR*>(ServerNameBytes.GetData()), ServerNameBytes.Num());
53 Объявляет — FString ServerName(StringConversion);
56 Объявляет — uint16 ControlPort;
57 Операция — PayloadReader << ControlPort
59 Возвращает FDiscoveryResponse(MoveTemp(ServerId), MoveTemp(ServerName), ControlPort)
```

<a id="sym-857194"></a>

## UE::CaptureManager::FDiscoveryResponse::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 62 · function

```
TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryResponse::Serialize(const FDiscoveryResponse & InResponse)
```

AST · строки 62–76

```
64 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*InResponse.GetServerName());
65 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
67 Объявляет — TArray<uint8> Payload;
68 Вызывает Payload.Reserve(InResponse.ServerId.Num() + sizeof(ServerNameLength) + ServerNameLength + sizeof(InResponse.ControlPort))
70 Вызывает Payload.Append(InResponse.ServerId.GetData(), InResponse.ServerId.Num())
71 Вызывает Payload.Append(&ServerNameLength, sizeof(ServerNameLength))
72 Вызывает Payload.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
73 Вызывает Payload.Append((uint8*) &InResponse.ControlPort, sizeof(InResponse.ControlPort))
75 Возвращает FDiscoveryPacket(FDiscoveryPacket::EMessageType::Response, MoveTemp(Payload))
```

<a id="sym-857195"></a>

## UE::CaptureManager::FDiscoveryResponse::GetServerId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 78 · function

```
const FDiscoveryResponse::FServerId & UE::CaptureManager::FDiscoveryResponse::GetServerId() const
```

Границы Ctags · строки 78–81

```
80 Возвращает ServerId
```

<a id="sym-857196"></a>

## UE::CaptureManager::FDiscoveryResponse::GetServerName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 83 · function

```
const FString & UE::CaptureManager::FDiscoveryResponse::GetServerName() const
```

Границы Ctags · строки 83–86

```
85 Возвращает ServerName
```

<a id="sym-857197"></a>

## UE::CaptureManager::FDiscoveryResponse::GetControlPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 88 · function

```
uint16 UE::CaptureManager::FDiscoveryResponse::GetControlPort() const
```

AST · строки 88–91

```
90 Возвращает ControlPort
```

<a id="sym-857198"></a>

## UE::CaptureManager::FDiscoveryResponse::GetSupportedVersions

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Discovery/Messages/DiscoveryResponse.cpp, строка 94 · function

```
const TArray<uint16> & UE::CaptureManager::FDiscoveryResponse::GetSupportedVersions() const
```

Границы Ctags · строки 94–97

```
96 Возвращает SupportedVersions
```

<a id="sym-857199"></a>

## UE::CaptureManager::FExportCommunication::FExportCommunication

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 10 · function

```
UE::CaptureManager::FExportCommunication::FExportCommunication()
```

AST · строки 10–12

```
11 Пустое тело функции.
```

<a id="sym-857200"></a>

## UE::CaptureManager::FExportCommunication::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 14 · function

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::Init()
```

Возвращает результат Client.Init без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 14–17

```
16 Возвращает Client.Init()
```

<a id="sym-857201"></a>

## UE::CaptureManager::FExportCommunication::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 19 · function

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

AST · строки 19–22

```
21 Возвращает Client.Start(InServerIp + TEXT(":") + FString::FromInt(InServerPort))
```

<a id="sym-857202"></a>

## UE::CaptureManager::FExportCommunication::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 24 · function

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::Stop()
```

Возвращает результат Client.Stop без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 24–27

```
26 Возвращает Client.Stop()
```

<a id="sym-857203"></a>

## UE::CaptureManager::FExportCommunication::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 29 · function

```
bool UE::CaptureManager::FExportCommunication::IsRunning() const
```

Возвращает результат Client.IsRunning без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 29–32

```
31 Возвращает Client.IsRunning()
```

<a id="sym-857204"></a>

## UE::CaptureManager::FExportCommunication::SendRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 34 · function

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::SendRequest(FExportHeader InHeader,FExportRequest InRequest)
```

AST · строки 34–46

```
36 Объявляет — FExportRequestPacket Packet = { MoveTemp(InHeader) , MoveTemp(InRequest) };
37 Объявляет — FTcpClientWriter Writer(Client);
39 Объявляет — TProtocolResult<void> SerializeResult = FExportRequestPacket::Serialize(Packet, Writer);
40 Если (SerializeResult.HasError())
42   Возвращает SerializeResult.StealError()
45 Возвращает ResultOk
```

<a id="sym-857205"></a>

## UE::CaptureManager::FExportCommunication::ReceiveResponseHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 48 · function

```
TProtocolResult<FExportResponseHeader> UE::CaptureManager::FExportCommunication::ReceiveResponseHeader()
```

AST · строки 48–53

```
50 Объявляет — FTcpClientReader Reader(Client);
52 Возвращает FExportResponseHeader::Deserialize(Reader)
```

<a id="sym-857206"></a>

## UE::CaptureManager::FExportCommunication::ReceiveResponseData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 55 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FExportCommunication::ReceiveResponseData(const uint64 InSize)
```

Возвращает результат Client.ReceiveMessage с аргументами InSize, InactivityTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 55–58

```
57 Возвращает Client.ReceiveMessage(InSize, InactivityTimeoutMs)
```

<a id="sym-857207"></a>

## UE::CaptureManager::FExportCommunication::ReceiveFileHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 60 · function

```
TProtocolResult<TStaticArray<uint8,16>> UE::CaptureManager::FExportCommunication::ReceiveFileHash()
```

AST · строки 60–65

```
62 Объявляет — FTcpClientReader Reader(Client);
64 Возвращает FExportResponse::DeserializeHash(Reader)
```

<a id="sym-857208"></a>

## UE::CaptureManager::FExportRequestPacket::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 67 · function

```
TProtocolResult<void> UE::CaptureManager::FExportRequestPacket::Serialize(const FExportRequestPacket & InRequestPacket,ITcpSocketWriter & InWriter)
```

AST · строки 67–73

```
69 Вызывает CPS_CHECK_VOID_RESULT(FExportHeader::Serialize(InRequestPacket.Header, InWriter))
70 Вызывает CPS_CHECK_VOID_RESULT(FExportRequest::Serialize(InRequestPacket.Request, InWriter))
72 Возвращает ResultOk
```

<a id="sym-857209"></a>

## UE::CaptureManager::FExportResponseHeader::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportCommunication.cpp, строка 75 · function

```
TProtocolResult<FExportResponseHeader> UE::CaptureManager::FExportResponseHeader::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 75–91

```
77 Объявляет — TProtocolResult<FExportHeader> HeaderResult = FExportHeader::Deserialize(InReader);
78 Если (HeaderResult.HasError())
80   Возвращает HeaderResult.StealError()
83 Объявляет — TProtocolResult<FExportResponse> ResponseResult = FExportResponse::Deserialize(InReader);
84 Если (ResponseResult.HasError())
86   Возвращает ResponseResult.StealError()
89 Объявляет — FExportResponseHeader ResponseHeader = { HeaderResult.StealValue(), ResponseResult.StealValue() };
90 Возвращает ResponseHeader
```

<a id="sym-857210"></a>

## UE::CaptureManager::FExportHeader::FExportHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 13 · function

```
UE::CaptureManager::FExportHeader::FExportHeader(uint16 InVersion,uint32 InTransactionId)
```

AST · строки 13–17

```
14 Инициализирует — : Version(InVersion) , TransactionId(InTransactionId)
16 Пустое тело функции.
```

<a id="sym-857211"></a>

## UE::CaptureManager::FExportHeader::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 19 · function

```
TProtocolResult<FExportHeader> UE::CaptureManager::FExportHeader::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 19–48

```
21 Объявляет — FExportHeader ExportHeader;
23 Объявляет — TProtocolResult<TArray<uint8>> HeaderResult = InReader.ReceiveMessage(Header.Num(), InactivityTimeoutMs);
24 Вызывает CPS_CHECK_RESULT_RET_ERROR(HeaderResult)
26 Объявляет — TArray<uint8> HeaderData = HeaderResult.StealValue();
28 Если (FMemory::Memcmp(HeaderData.GetData(), Header.GetData(), Header.Num()) != 0)
30   Возвращает FCaptureProtocolError(TEXT("Header doesn't match"))
33 Объявляет — TProtocolResult<TArray<uint8>> VersionResult = InReader.ReceiveMessage(sizeof(ExportHeader.Version), InactivityTimeoutMs);
34 Вызывает CPS_CHECK_RESULT_RET_ERROR(VersionResult)
36 Объявляет — TArray<uint8> VersionData = VersionResult.StealValue();
38 Записывает в ExportHeader.Version значение *reinterpret_cast<const uint16*>(VersionData.GetData())
40 Объявляет — TProtocolResult<TArray<uint8>> TransactionIdResult = InReader.ReceiveMessage(sizeof(ExportHeader.TransactionId), InactivityTimeoutMs);
41 Вызывает CPS_CHECK_RESULT_RET_ERROR(TransactionIdResult)
43 Объявляет — TArray<uint8> TransactionIdData = TransactionIdResult.StealValue();
45 Записывает в ExportHeader.TransactionId значение *reinterpret_cast<const uint32*>(TransactionIdData.GetData())
47 Возвращает ExportHeader
```

<a id="sym-857212"></a>

## UE::CaptureManager::FExportHeader::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 50 · function

```
TProtocolResult<void> UE::CaptureManager::FExportHeader::Serialize(const FExportHeader & InHeader,ITcpSocketWriter & InWriter)
```

AST · строки 50–61

```
52 Объявляет — uint16 Version = InHeader.GetVersion();
53 Объявляет — uint32 TransactionId = InHeader.GetTransactionId();
55 Объявляет — TArray<uint8> Data;
56 Вызывает Data.Append(Header.GetData(), Header.Num())
57 Вызывает Data.Append(reinterpret_cast<uint8*>(&Version), sizeof(Version))
58 Вызывает Data.Append(reinterpret_cast<uint8*>(&TransactionId), sizeof(TransactionId))
60 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-857213"></a>

## UE::CaptureManager::FExportHeader::GetVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 63 · function

```
uint16 UE::CaptureManager::FExportHeader::GetVersion() const
```

AST · строки 63–66

```
65 Возвращает Version
```

<a id="sym-857214"></a>

## UE::CaptureManager::FExportHeader::GetTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Communication/ExportHeader.cpp, строка 68 · function

```
uint32 UE::CaptureManager::FExportHeader::GetTransactionId() const
```

AST · строки 68–71

```
70 Возвращает TransactionId
```

<a id="sym-857215"></a>

## UE::CaptureManager::FExportTaskStopToken::FExportTaskStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 12 · function

```
UE::CaptureManager::FExportTaskStopToken::FExportTaskStopToken()
```

AST · строки 12–15

```
13 Инициализирует — : bCanceled(false)
14 Пустое тело функции.
```

<a id="sym-857216"></a>

## UE::CaptureManager::FExportTaskStopToken::Cancel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 17 · function

```
void UE::CaptureManager::FExportTaskStopToken::Cancel()
```

Передаёт управление bCanceled.store с аргументами true. Сам вызов записан как отдельная инструкция.

AST · строки 17–20

```
19 Вызывает bCanceled.store(true)
```

<a id="sym-857217"></a>

## UE::CaptureManager::FExportTaskStopToken::IsCanceled

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 22 · function

```
bool UE::CaptureManager::FExportTaskStopToken::IsCanceled()
```

Возвращает результат bCanceled.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 22–25

```
24 Возвращает bCanceled.load()
```

<a id="sym-857218"></a>

## UE::CaptureManager::FExportClient::FExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 27 · function

```
UE::CaptureManager::FExportClient::FExportClient(FString InServerIp,const uint16 InExportPort)
```

AST · строки 27–35

```
28 Инициализирует — : ServerIp(MoveTemp(InServerIp)) , ServerPort(InExportPort) , Communication(MakeUnique<FExportCommunication>()) , ExportWorker(*this) , TransactionIdCounter(0)
34 Вызывает Thread.Reset(FRunnableThread::Create(&ExportWorker, TEXT("Queue Runner"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-857219"></a>

## UE::CaptureManager::FExportClient::~FExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 37 · function

```
UE::CaptureManager::FExportClient::~FExportClient()
```

AST · строки 37–41

```
39 Вызывает Thread->Kill(true)
40 Вызывает Stop()
```

<a id="sym-857220"></a>

## UE::CaptureManager::FExportClient::ExportTakeFiles

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 43 · function

```
FExportClient::FTaskId UE::CaptureManager::FExportClient::ExportTakeFiles(FString InTakeName,FTakeFileArray InTakeFileArray,TUniquePtr<FBaseStream> InStream)
```

AST · строки 43–55

```
45 Вызывает check(InStream)
46 Вызывает check(ServerPort != 0)
48 Объявляет — FExportTakeTask::FExportContexts ExportContexts;
49 Перебор — for (FTakeFile& File : InTakeFileArray)
51   Вызывает ExportContexts.Add({ InTakeName, MoveTemp(File) })
54 Возвращает StartExport(MoveTemp(ExportContexts), MoveTemp(InStream))
```

<a id="sym-857221"></a>

## UE::CaptureManager::FExportClient::ExportFiles

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 57 · function

```
FExportClient::FTaskId UE::CaptureManager::FExportClient::ExportFiles(TMap<FString,FTakeFileArray> InTakesFilesMap,TUniquePtr<FBaseStream> InStream)
```

AST · строки 57–72

```
59 Вызывает check(InStream)
60 Вызывает check(ServerPort != 0)
62 Объявляет — FExportTakeTask::FExportContexts ExportContexts;
63 Перебор — for (TPair<FString, FTakeFileArray>& TakeFiles : InTakesFilesMap)
65   Перебор — for (FTakeFile& File : TakeFiles.Value)
67     Вызывает ExportContexts.Add({ TakeFiles.Key, MoveTemp(File) })
71 Возвращает StartExport(MoveTemp(ExportContexts), MoveTemp(InStream))
```

<a id="sym-857222"></a>

## UE::CaptureManager::FExportClient::AbortExport

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 74 · function

```
void UE::CaptureManager::FExportClient::AbortExport(const FTaskId InTaskId)
```

AST · строки 74–87

```
76 Объявляет — TProtocolResult<TUniquePtr<FExportTakeTask>> RemovedTaskResult = ExportWorker.Remove(InTaskId);
77 Если (RemovedTaskResult.HasValue())
79   Объявляет — TUniquePtr<FExportTakeTask> RemovedTask = RemovedTaskResult.StealValue();
81   Вызывает RemovedTask->Stream->Finalize(FCaptureProtocolError(TEXT("Take aborted"), FExportClient::AbortedError))
83 Иначе
85   Операция — CurrentTaskStopToken.IsValid() ? CurrentTaskStopToken->Cancel() : void()
```

<a id="sym-857223"></a>

## UE::CaptureManager::FExportClient::AbortAllExports

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 89 · function

```
void UE::CaptureManager::FExportClient::AbortAllExports()
```

AST · строки 89–99

```
91 Объявляет — TArray<TUniquePtr<FExportTakeTask>> Tasks = ExportWorker.GetAndEmpty();
93 Перебор — for (const TUniquePtr<FExportTakeTask>& Task : Tasks)
95   Вызывает Task->Stream->Finalize(FCaptureProtocolError(TEXT("Take aborted"), FExportClient::AbortedError))
98 Операция — CurrentTaskStopToken.IsValid() ? CurrentTaskStopToken->Cancel() : void()
```

<a id="sym-857224"></a>

## UE::CaptureManager::FExportClient::StartExport

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 101 · function

```
FExportClient::FTaskId UE::CaptureManager::FExportClient::StartExport(FExportTakeTask::FExportContexts InContexts,TUniquePtr<FBaseStream> InStream)
```

AST · строки 101–111

```
103 Объявляет — TUniquePtr<FExportTakeTask> ExportTakeTask = MakeUnique<FExportTakeTask>(MoveTemp(InContexts), MoveTemp(InStream));
106 Объявляет — FTaskId TaskIdToReturn = CurrentTaskId.fetch_add(1);
108 Вызывает ExportWorker.Add(TaskIdToReturn, MoveTemp(ExportTakeTask))
110 Возвращает TaskIdToReturn
```

<a id="sym-857225"></a>

## UE::CaptureManager::FExportClient::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 113 · function

```
TProtocolResult<void> UE::CaptureManager::FExportClient::Start()
```

AST · строки 113–123

```
115 Если (!Communication->IsRunning())
117   Вызывает CPS_CHECK_VOID_RESULT(Communication->Init())
119   Вызывает CPS_CHECK_VOID_RESULT(Communication->Start(ServerIp, ServerPort))
122 Возвращает ResultOk
```

<a id="sym-857226"></a>

## UE::CaptureManager::FExportClient::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 125 · function

```
TProtocolResult<void> UE::CaptureManager::FExportClient::Stop()
```

AST · строки 125–133

```
127 Если (Communication->IsRunning())
129   Вызывает CPS_CHECK_VOID_RESULT(Communication->Stop())
132 Возвращает ResultOk
```

<a id="sym-857227"></a>

## UE::CaptureManager::FExportClient::OnTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 135 · function

```
void UE::CaptureManager::FExportClient::OnTask(TUniquePtr<FExportTakeTask> InTask)
```

AST · строки 135–156

```
137 Объявляет — TProtocolResult<void> StartResult = Start();
138 Если (StartResult.HasError())
140   Вызывает InTask->Stream->Finalize(StartResult.StealError())
141   Завершает вызов без значения
144 Записывает в CurrentTaskStopToken значение MakeUnique<FExportTaskStopToken>()
146 Объявляет — bool bShouldKeepConnection = OnExportTask(MoveTemp(InTask));
148 Если (ExportWorker.IsEmpty() || CurrentTaskStopToken->IsCanceled() || !bShouldKeepConnection)
152   Записывает в CurrentTaskStopToken значение nullptr
154   Вызывает Stop()
```

<a id="sym-857228"></a>

## UE::CaptureManager::FExportClient::OnExportTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 158 · function

```
bool UE::CaptureManager::FExportClient::OnExportTask(TUniquePtr<FExportTakeTask> InTask)
```

AST · строки 158–187

```
160 Если (!Communication.IsValid())
162   Вызывает InTask->Stream->Finalize(FCaptureProtocolError(TEXT("Failed to start export")))
163   Возвращает false
167 Объявляет — TProtocolResult<TMap<uint32, TPair<FString, FTakeFile>>> SendResult = SendRequests(MoveTemp(InTask->ExportContexts));
168 Если (SendResult.HasError())
170   Вызывает InTask->Stream->Finalize(SendResult.StealError())
171   Возвращает false
174 Объявляет — TMap<uint32, TPair<FString, FTakeFile>> RequestToResponseData = SendResult.StealValue();
177 Объявляет — TProtocolResult<void> ReceiveResult = ReceiveResponses(MoveTemp(RequestToResponseData), *InTask->Stream);
178 Если (ReceiveResult.HasError())
180   Вызывает InTask->Stream->Finalize(ReceiveResult.StealError())
181   Возвращает false
184 Вызывает InTask->Stream->Finalize(ResultOk)
186 Возвращает true
```

<a id="sym-857229"></a>

## UE::CaptureManager::FExportClient::SendRequests

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 189 · function

```
TProtocolResult<TMap<uint32,TPair<FString,FTakeFile>>> UE::CaptureManager::FExportClient::SendRequests(FExportTakeTask::FExportContexts InContexts)
```

AST · строки 189–216

```
191 Объявляет — TMap<uint32, TPair<FString, FTakeFile>> ResponseMap;
193 Перебор — for (FExportTakeTask::FExportContext& ExportContext : InContexts)
195   Если (CurrentTaskStopToken->IsCanceled())
197     Возвращает FCaptureProtocolError(TEXT("Take aborted"), FExportClient::AbortedError)
200   Объявляет — uint32 TransactionId = TransactionIdCounter++;
202   Объявляет — FExportHeader ExportHeader(CPS_VERSION, TransactionId);
203   Объявляет — FExportRequest ExportRequest(ExportContext.TakeName, ExportContext.File.FileName, ExportContext.File.Offset);
205   Объявляет — TProtocolResult<void> SendRequestResult = Communication->SendRequest(MoveTemp(ExportHeader), MoveTemp(ExportRequest));
207   Если (SendRequestResult.HasError())
209     Возвращает SendRequestResult.StealError()
212   Вызывает ResponseMap.Emplace(TransactionId, { ExportContext.TakeName, MoveTemp(ExportContext.File) })
215 Возвращает ResponseMap
```

<a id="sym-857230"></a>

## UE::CaptureManager::FExportClient::ReceiveResponses

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportClient.cpp, строка 218 · function

```
TProtocolResult<void> UE::CaptureManager::FExportClient::ReceiveResponses(TMap<uint32,TPair<FString,FTakeFile>> InResponseMap,FBaseStream & InBaseStream)
```

AST · строки 218–301

```
221 Цикл с условием — while (!InResponseMap.IsEmpty())
223   Если (CurrentTaskStopToken->IsCanceled())
225     Возвращает FCaptureProtocolError(TEXT("Take aborted"), FExportClient::AbortedError)
228   Объявляет — TProtocolResult<FExportResponseHeader> ResponseHeaderResult = Communication->ReceiveResponseHeader();
230   Если (ResponseHeaderResult.HasError())
232     Возвращает ResponseHeaderResult.StealError()
235   Объявляет — FExportResponseHeader ResponseHeader = ResponseHeaderResult.StealValue();
237   Объявляет — uint32 ResponseTransactionId = ResponseHeader.Header.GetTransactionId();
238   Объявляет — FExportResponse::EStatus Status = ResponseHeader.Response.GetStatus();
240   Если (Status != FExportResponse::EStatus::Success)
242     Возвращает FCaptureProtocolError(TEXT("Server responded with error status"), static_cast<int32>(Status))
245   Объявляет — const TPair<FString, FTakeFile>& TakeFile = InResponseMap[ResponseTransactionId];
247   Объявляет — const FTakeFile& File = TakeFile.Value;
248   Объявляет — TProtocolResult<void> StartFileResult = InBaseStream.StartFile(TakeFile.Key, File.FileName);
249   Если (StartFileResult.HasError())
251     Возвращает StartFileResult
254   Объявляет — uint64 BytesLeft = File.Length;
256   Объявляет — constexpr uint32 MaxChunkSize = 64 * 1024;
258   Цикл с условием — while (BytesLeft != 0)
260     Если (CurrentTaskStopToken->IsCanceled())
262       Возвращает FCaptureProtocolError(TEXT("Take aborted"), FExportClient::AbortedError)
265     Объявляет — uint32 ChunkSize = BytesLeft > MaxChunkSize ? MaxChunkSize : BytesLeft;
267     Объявляет — TProtocolResult<TArray<uint8>> FileDataResult = Communication->ReceiveResponseData(ChunkSize);
269     Если (FileDataResult.HasError())
271       Возвращает FileDataResult.StealError()
274     Объявляет — TArray<uint8> FileData = FileDataResult.StealValue();
276     Объявляет — TProtocolResult<void> ProcessDataResult = InBaseStream.ProcessData(TakeFile.Key, File.FileName, FileData);
277     Если (ProcessDataResult.HasError())
279       Возвращает ProcessDataResult
282     Обновляет BytesLeft операцией -= с FileData.Num()
285   Объявляет — TProtocolResult<TStaticArray<uint8, 16>> FileHashResult = Communication->ReceiveFileHash();
286   Если (FileHashResult.HasError())
288     Возвращает FileHashResult.StealError()
291   Объявляет — TProtocolResult<void> FinishStream = InBaseStream.FinishFile(TakeFile.Key, File.FileName, FileHashResult.StealValue());
292   Если (FinishStream.HasError())
294     Возвращает FinishStream
297   Вызывает InResponseMap.Remove(ResponseTransactionId)
300 Возвращает ResultOk
```

<a id="sym-857231"></a>

## UE::CaptureManager::FExportTakeTask::FExportTakeTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 8 · function

```
UE::CaptureManager::FExportTakeTask::FExportTakeTask(FExportContexts InExportContexts,TUniquePtr<FBaseStream> InStream)
```

AST · строки 8–13

```
10 Инициализирует — : ExportContexts(MoveTemp(InExportContexts)) , Stream(MoveTemp(InStream))
12 Пустое тело функции.
```

<a id="sym-857232"></a>

## UE::CaptureManager::FExportQueue::FExportQueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 15 · function

```
UE::CaptureManager::FExportQueue::FExportQueue()
```

AST · строки 15–18

```
16 Инициализирует — : Semaphore(0, MaxNumberOfElements)
17 Пустое тело функции.
```

<a id="sym-857233"></a>

## UE::CaptureManager::FExportQueue::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 21 · function

```
TProtocolResult<void> UE::CaptureManager::FExportQueue::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

AST · строки 21–36

```
24 Объявляет — FScopeLock Lock(&Mutex);
25 Если (Queue.Num() >= MaxNumberOfElements)
27   Возвращает FCaptureProtocolError(TEXT("Number of elements exceeded"))
30 Вызывает Queue.Add({ InTaskId, MoveTemp(InElement) })
33 Вызывает Semaphore.Release()
35 Возвращает ResultOk
```

<a id="sym-857234"></a>

## UE::CaptureManager::FExportQueue::Pop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 38 · function

```
TUniquePtr<FExportTakeTask> UE::CaptureManager::FExportQueue::Pop()
```

AST · строки 38–53

```
40 Цикл с условием — while (true)
42   Вызывает Semaphore.Acquire()
44   Объявляет — FScopeLock Lock(&Mutex);
45   Если (!Queue.IsEmpty())
47     Объявляет — TUniquePtr<FExportTakeTask> RemovedItem = MoveTemp(Queue[0].Value);
48     Вызывает Queue.RemoveAt(0)
50     Возвращает MoveTemp(RemovedItem)
```

<a id="sym-857235"></a>

## UE::CaptureManager::FExportQueue::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 55 · function

```
TProtocolResult<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportQueue::Remove(uint32 InTaskId)
```

AST · строки 55–77

```
57 Объявляет — int32 Index = 0;
59 Объявляет — FScopeLock Lock(&Mutex);
60 Цикл — for (; Index < Queue.Num(); ++Index)
62   Если (Queue[Index].Key == InTaskId)
64     Выходит из ближайшего цикла или switch — break;
68 Если (Index == Queue.Num())
70   Возвращает FCaptureProtocolError(TEXT("Element doesn't exist"))
73 Объявляет — TUniquePtr<FExportTakeTask> RemovedItem = MoveTemp(Queue[Index].Value);
74 Вызывает Queue.RemoveAt(Index)
76 Возвращает RemovedItem
```

<a id="sym-857236"></a>

## UE::CaptureManager::FExportQueue::IsEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 79 · function

```
bool UE::CaptureManager::FExportQueue::IsEmpty() const
```

AST · строки 79–83

```
81 Объявляет — FScopeLock Lock(&Mutex);
82 Возвращает Queue.IsEmpty()
```

<a id="sym-857237"></a>

## UE::CaptureManager::FExportQueue::GetAndEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 85 · function

```
TArray<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportQueue::GetAndEmpty()
```

AST · строки 85–99

```
87 Объявляет — TArray<TUniquePtr<FExportTakeTask>> TaskArray;
89 Объявляет — FScopeLock Lock(&Mutex);
91 Перебор — for (TPair<uint32, TUniquePtr<FExportTakeTask>>& Task : Queue)
93   Вызывает TaskArray.Add(MoveTemp(Task.Value))
96 Вызывает Queue.Empty()
98 Возвращает TaskArray
```

<a id="sym-857238"></a>

## UE::CaptureManager::FExportWorker::FExportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 101 · function

```
UE::CaptureManager::FExportWorker::FExportWorker(FExportTaskExecutor & InClient)
```

AST · строки 101–105

```
102 Инициализирует — : bRunning(true) , Client(InClient)
104 Пустое тело функции.
```

<a id="sym-857239"></a>

## UE::CaptureManager::FExportWorker::~FExportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 107 · function

```
UE::CaptureManager::FExportWorker::~FExportWorker()
```

AST · строки 107–109

```
108 Пустое тело функции.
```

<a id="sym-857240"></a>

## UE::CaptureManager::FExportWorker::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 111 · function

```
TProtocolResult<void> UE::CaptureManager::FExportWorker::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

AST · строки 111–114

```
113 Возвращает Queue.Add(InTaskId, MoveTemp(InElement))
```

<a id="sym-857241"></a>

## UE::CaptureManager::FExportWorker::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 116 · function

```
TProtocolResult<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportWorker::Remove(uint32 InTaskId)
```

Возвращает результат Queue.Remove с аргументами InTaskId. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 116–119

```
118 Возвращает Queue.Remove(InTaskId)
```

<a id="sym-857242"></a>

## UE::CaptureManager::FExportWorker::IsEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 121 · function

```
bool UE::CaptureManager::FExportWorker::IsEmpty() const
```

Возвращает результат Queue.IsEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 121–124

```
123 Возвращает Queue.IsEmpty()
```

<a id="sym-857243"></a>

## UE::CaptureManager::FExportWorker::GetAndEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 126 · function

```
TArray<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportWorker::GetAndEmpty()
```

Возвращает результат Queue.GetAndEmpty без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 126–129

```
128 Возвращает Queue.GetAndEmpty()
```

<a id="sym-857244"></a>

## UE::CaptureManager::FExportWorker::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 131 · function

```
uint32 UE::CaptureManager::FExportWorker::Run()
```

AST · строки 131–143

```
133 Цикл с условием — while (bRunning.load())
135   Объявляет — TUniquePtr<FExportTakeTask> Elem = Queue.Pop();
136   Если (Elem.IsValid())
138     Вызывает Client.OnTask(MoveTemp(Elem))
142 Возвращает 0
```

<a id="sym-857245"></a>

## UE::CaptureManager::FExportWorker::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/ExportWorker.cpp, строка 145 · function

```
void UE::CaptureManager::FExportWorker::Stop()
```

AST · строки 145–150

```
147 Вызывает bRunning.store(false)
149 Вызывает Queue.Add(0, nullptr)
```

<a id="sym-857246"></a>

## UE::CaptureManager::FExportRequest::FExportRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 12 · function

```
UE::CaptureManager::FExportRequest::FExportRequest(FString InTakeName,FString InFileName,uint64 InOffset)
```

AST · строки 12–17

```
13 Инициализирует — : TakeName(MoveTemp(InTakeName)) , FileName(MoveTemp(InFileName)) , Offset(InOffset)
16 Пустое тело функции.
```

<a id="sym-857247"></a>

## UE::CaptureManager::FExportRequest::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 19 · function

```
TProtocolResult<FExportRequest> UE::CaptureManager::FExportRequest::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 19–54

```
21 Объявляет — FExportRequest Request;
23 Объявляет — uint16 Length;
24 Объявляет — TProtocolResult<TArray<uint8>> TakeNameLengthResult = InReader.ReceiveMessage(sizeof(Length));
25 Вызывает CPS_CHECK_RESULT_RET_ERROR(TakeNameLengthResult)
27 Записывает в Length значение *reinterpret_cast<uint16*>(TakeNameLengthResult.StealValue().GetData())
29 Объявляет — TProtocolResult<TArray<uint8>> TakeNameResult = InReader.ReceiveMessage(Length);
30 Вызывает CPS_CHECK_RESULT_RET_ERROR(TakeNameResult)
32 Объявляет — TArray<uint8> TakeNameData = TakeNameResult.StealValue();
33 Записывает в Request.TakeName значение FString::ConstructFromPtrSize((const UTF8CHAR*) TakeNameData.GetData(), Length)
35 Объявляет — TProtocolResult<TArray<uint8>> FileNameLengthResult = InReader.ReceiveMessage(sizeof(Length));
36 Вызывает CPS_CHECK_RESULT_RET_ERROR(FileNameLengthResult)
38 Записывает в Length значение *reinterpret_cast<uint16*>(FileNameLengthResult.StealValue().GetData())
40 Объявляет — TProtocolResult<TArray<uint8>> FileNameResult = InReader.ReceiveMessage(Length);
41 Вызывает CPS_CHECK_RESULT_RET_ERROR(FileNameResult)
43 Объявляет — TArray<uint8> FileNameData = FileNameResult.StealValue();
44 Записывает в Request.FileName значение FString::ConstructFromPtrSize((const UTF8CHAR*) FileNameData.GetData(), Length)
46 Объявляет — TProtocolResult<TArray<uint8>> OffsetResult = InReader.ReceiveMessage(sizeof(Request.Offset));
47 Вызывает CPS_CHECK_RESULT_RET_ERROR(OffsetResult)
49 Объявляет — TArray<uint8> OffsetData = OffsetResult.StealValue();
51 Записывает в Request.Offset значение *reinterpret_cast<uint64*>(OffsetData.GetData())
53 Возвращает Request
```

<a id="sym-857248"></a>

## UE::CaptureManager::FExportRequest::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 56 · function

```
TProtocolResult<void> UE::CaptureManager::FExportRequest::Serialize(const FExportRequest & InRequest,ITcpSocketWriter & InWriter)
```

AST · строки 56–78

```
58 Объявляет — const FString& TakeName = InRequest.GetTakeName();
59 Объявляет — const FString& FileName = InRequest.GetFileName();
61 Объявляет — const uint64 Offset = InRequest.GetOffset();
63 Объявляет — TArray<uint8> Data;
65 Объявляет — auto TakeNameUTF8 = StringCast<UTF8CHAR>(*TakeName);
66 Объявляет — auto FileNameUTF8 = StringCast<UTF8CHAR>(*FileName);
68 Объявляет — const uint16 TakeNameLen = TakeNameUTF8.Length();
69 Объявляет — const uint16 FileNameLen = FileNameUTF8.Length();
71 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
72 Вызывает Data.Append(reinterpret_cast<const uint8*>(TakeNameUTF8.Get()), TakeNameLen)
73 Вызывает Data.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
74 Вызывает Data.Append(reinterpret_cast<const uint8*>(FileNameUTF8.Get()), FileNameLen)
75 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
77 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-857249"></a>

## UE::CaptureManager::FExportRequest::GetTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 80 · function

```
const FString & UE::CaptureManager::FExportRequest::GetTakeName() const
```

Границы Ctags · строки 80–83

```
82 Возвращает TakeName
```

<a id="sym-857250"></a>

## UE::CaptureManager::FExportRequest::GetFileName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 85 · function

```
const FString & UE::CaptureManager::FExportRequest::GetFileName() const
```

Границы Ctags · строки 85–88

```
87 Возвращает FileName
```

<a id="sym-857251"></a>

## UE::CaptureManager::FExportRequest::GetOffset

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportRequest.cpp, строка 90 · function

```
uint64 UE::CaptureManager::FExportRequest::GetOffset() const
```

AST · строки 90–93

```
92 Возвращает Offset
```

<a id="sym-857252"></a>

## UE::CaptureManager::FExportResponse::FExportResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 11 · function

```
UE::CaptureManager::FExportResponse::FExportResponse(EStatus InStatus,uint64 InLength)
```

AST · строки 11–15

```
12 Инициализирует — : Status(InStatus) , Length(InLength)
14 Пустое тело функции.
```

<a id="sym-857253"></a>

## UE::CaptureManager::FExportResponse::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 17 · function

```
TProtocolResult<FExportResponse> UE::CaptureManager::FExportResponse::Deserialize(ITcpSocketReader & InReader)
```

AST · строки 17–37

```
19 Объявляет — FExportResponse Response;
21 Объявляет — TProtocolResult<TArray<uint8>> StatusResult = InReader.ReceiveMessage(sizeof(Response.Status), InactivityTimeoutMs);
22 Вызывает CPS_CHECK_RESULT_RET_ERROR(StatusResult)
24 Записывает в Response.Status значение ToStatus(StatusResult.StealValue()[0])
26 Если (Response.Status == EStatus::Success)
28   Объявляет — TProtocolResult<TArray<uint8>> LengthResult = InReader.ReceiveMessage(sizeof(Response.Length), InactivityTimeoutMs);
29   Вызывает CPS_CHECK_RESULT_RET_ERROR(LengthResult)
31   Объявляет — TArray<uint8> LengthData = LengthResult.StealValue();
33   Записывает в Response.Length значение *reinterpret_cast<const uint64*>(LengthData.GetData())
36 Возвращает Response
```

<a id="sym-857254"></a>

## UE::CaptureManager::FExportResponse::DeserializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 39 · function

```
TProtocolResult<TStaticArray<uint8,16>> UE::CaptureManager::FExportResponse::DeserializeHash(ITcpSocketReader & InReader)
```

AST · строки 39–51

```
41 Объявляет — TStaticArray<uint8, 16> Hash(0);
43 Объявляет — TProtocolResult<TArray<uint8>> HashResult = InReader.ReceiveMessage(Hash.Num(), InactivityTimeoutMs);
44 Вызывает CPS_CHECK_RESULT_RET_ERROR(HashResult)
46 Объявляет — TArray<uint8> HashData = HashResult.StealValue();
48 Вызывает FMemory::Memcpy(Hash.GetData(), HashData.GetData(), Hash.Num())
50 Возвращает Hash
```

<a id="sym-857255"></a>

## UE::CaptureManager::FExportResponse::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 53 · function

```
TProtocolResult<void> UE::CaptureManager::FExportResponse::Serialize(const FExportResponse & InResponse,ITcpSocketWriter & InWriter)
```

AST · строки 53–67

```
55 Объявляет — uint8 Status = FromStatus(InResponse.GetStatus());
57 Объявляет — TArray<uint8> Data;
58 Вызывает Data.Append(reinterpret_cast<uint8*>(&Status), sizeof(Status))
60 Если (InResponse.GetStatus() == EStatus::Success)
62   Объявляет — uint64 Length = InResponse.GetLength();
63   Вызывает Data.Append(reinterpret_cast<uint8*>(&Length), sizeof(Length))
66 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-857256"></a>

## UE::CaptureManager::FExportResponse::SerializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 69 · function

```
TProtocolResult<void> UE::CaptureManager::FExportResponse::SerializeHash(const TStaticArray<uint8,16> & InHash,ITcpSocketWriter & InWriter)
```

AST · строки 69–76

```
71 Объявляет — TArray<uint8> Data;
73 Вызывает Data.Append(InHash.GetData(), InHash.Num())
75 Возвращает InWriter.SendMessage(Data)
```

<a id="sym-857257"></a>

## UE::CaptureManager::FExportResponse::GetStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 78 · function

```
FExportResponse::EStatus UE::CaptureManager::FExportResponse::GetStatus() const
```

AST · строки 78–81

```
80 Возвращает Status
```

<a id="sym-857258"></a>

## UE::CaptureManager::FExportResponse::GetLength

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 83 · function

```
uint64 UE::CaptureManager::FExportResponse::GetLength() const
```

AST · строки 83–86

```
85 Возвращает Length
```

<a id="sym-857259"></a>

## UE::CaptureManager::FExportResponse::ToStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 88 · function

```
FExportResponse::EStatus UE::CaptureManager::FExportResponse::ToStatus(uint8 InStatus)
```

AST · строки 88–114

```
90 Если (InStatus == 0)
92   Возвращает EStatus::Success
94 Иначе
94   Если (InStatus == 1)
96     Возвращает EStatus::InvalidTakeName
98   Иначе
98     Если (InStatus == 2)
100       Возвращает EStatus::InvalidFileName
102     Иначе
102       Если (InStatus == 3)
104         Возвращает EStatus::InvalidOffset
106       Иначе
106         Если (InStatus == 4)
108           Возвращает EStatus::ServerError
110         Иначе
112           Возвращает EStatus::Reserved
```

<a id="sym-857260"></a>

## UE::CaptureManager::FExportResponse::FromStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/ExportClient/Messages/ExportResponse.cpp, строка 116 · function

```
uint8 UE::CaptureManager::FExportResponse::FromStatus(EStatus InStatus)
```

AST · строки 116–134

```
118 Выбор ветви — switch (InStatus)
120   Ветка EStatus::Success
121     Возвращает 0
122   Ветка EStatus::InvalidTakeName
123     Возвращает 1
124   Ветка EStatus::InvalidFileName
125     Возвращает 2
126   Ветка EStatus::InvalidOffset
127     Возвращает 3
128   Ветка EStatus::ServerError
129     Возвращает 4
130   Ветка EStatus::Reserved
131   Ветка default
132     Возвращает 255
```

<a id="sym-857261"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseNumber::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseNumber,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseNumber.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseNumber::RunTest(const FString & InParameters)
```

AST · строки 13–33

```
15 Объявляет — FString KeyInteger = TEXT("KeyInteger");
16 Объявляет — int32 ValueInteger = 10;
17 Объявляет — FString KeyFloat = TEXT("KeyFloat");
18 Объявляет — float ValueFloat = 10.0;
20 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
21 Вызывает Object->SetNumberField(KeyInteger, ValueInteger)
22 Вызывает Object->SetNumberField(KeyFloat, ValueFloat)
24 Объявляет — int32 ParseValueInteger;
25 Вызывает TestTrue(TEXT("ParseNumber"), FJsonUtility::ParseNumber(Object, KeyInteger, ParseValueInteger).HasValue())
26 Вызывает TestEqual(TEXT("ParseNumber"), ParseValueInteger, ValueInteger)
28 Объявляет — float ParseValueFloat;
29 Вызывает TestTrue(TEXT("ParseNumber"), FJsonUtility::ParseNumber(Object, KeyFloat, ParseValueFloat).HasValue())
30 Вызывает TestEqual(TEXT("ParseNumber"), ParseValueFloat, ValueFloat)
32 Возвращает true
```

<a id="sym-857262"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseNumberMissingField::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 36 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseNumberMissingField,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseNumber.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseNumberMissingField::RunTest(const FString & InParameters)
```

AST · строки 36–49

```
38 Объявляет — FString Key = TEXT("KeyInteger");
39 Объявляет — FString KeyInvalid = TEXT("KeyIntegerInvalid");
40 Объявляет — int32 Value = 10;
42 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
43 Вызывает Object->SetNumberField(Key, Value)
45 Объявляет — int32 ParseValue;
46 Вызывает TestTrue(TEXT("ParseNumber"), FJsonUtility::ParseNumber(Object, KeyInvalid, ParseValue).HasError())
48 Возвращает true
```

<a id="sym-857263"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseString::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 52 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseString,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseString.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseString::RunTest(const FString & InParameters)
```

AST · строки 52–65

```
54 Объявляет — FString Key = TEXT("KeyString");
55 Объявляет — FString Value = TEXT("ValueString");
57 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
58 Вызывает Object->SetStringField(Key, Value)
60 Объявляет — FString ParseValue;
61 Вызывает TestTrue(TEXT("ParseString"), FJsonUtility::ParseString(Object, Key, ParseValue).HasValue())
62 Вызывает TestEqual(TEXT("ParseString"), ParseValue, Value)
64 Возвращает true
```

<a id="sym-857264"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseStringMissingField::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 68 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseStringMissingField,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseString.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseStringMissingField::RunTest(const FString & InParameters)
```

AST · строки 68–81

```
70 Объявляет — FString Key = TEXT("KeyString");
71 Объявляет — FString KeyInvalid = TEXT("KeyStringInvalid");
72 Объявляет — FString Value = TEXT("ValueString");
74 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
75 Вызывает Object->SetStringField(Key, Value)
77 Объявляет — FString ParseValue;
78 Вызывает TestTrue(TEXT("ParseString"), FJsonUtility::ParseString(Object, KeyInvalid, ParseValue).HasError())
80 Возвращает true
```

<a id="sym-857265"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseBool::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseBool,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseBool.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseBool::RunTest(const FString & InParameters)
```

AST · строки 84–97

```
86 Объявляет — FString Key = TEXT("KeyBool");
87 Объявляет — bool Value = true;
89 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
90 Вызывает Object->SetBoolField(Key, Value)
92 Объявляет — bool ParseValue;
93 Вызывает TestTrue(TEXT("ParseBool"), FJsonUtility::ParseBool(Object, Key, ParseValue).HasValue())
94 Вызывает TestEqual(TEXT("ParseBool"), ParseValue, Value)
96 Возвращает true
```

<a id="sym-857266"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseBoolMissingField::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 100 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseBoolMissingField,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseString.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseBoolMissingField::RunTest(const FString & InParameters)
```

AST · строки 100–113

```
102 Объявляет — FString Key = TEXT("KeyBool");
103 Объявляет — FString KeyInvalid = TEXT("KeyInvalid");
104 Объявляет — bool Value = true;
106 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
107 Вызывает Object->SetBoolField(Key, Value)
109 Объявляет — bool ParseValue;
110 Вызывает TestTrue(TEXT("ParseBool"), FJsonUtility::ParseBool(Object, KeyInvalid, ParseValue).HasError())
112 Возвращает true
```

<a id="sym-857267"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseObject::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 116 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseObject,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseObject.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseObject::RunTest(const FString & InParameters)
```

AST · строки 116–139

```
118 Объявляет — FString Key = TEXT("KeyObject");
119 Объявляет — TSharedPtr<FJsonObject> Value = MakeShared<FJsonObject>();
120 Вызывает Value->SetStringField(TEXT("Field"), TEXT("Value"))
122 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
123 Вызывает Object->SetObjectField(Key, Value)
125 Объявляет — const TSharedPtr<FJsonObject>* ParseValue;
126 Вызывает TestTrue(TEXT("ParseObject"), FJsonUtility::ParseObject(Object, Key, ParseValue).HasValue())
128 Перебор — for (const TPair<FJsonObject::FStringType, TSharedPtr<FJsonValue>>& Pair : Value->Values)
130   Вызывает TestTrue(TEXT("ParseObject"), (*ParseValue)->HasField(Pair.Key))
132   Объявляет — TSharedPtr<FJsonValue> ParseFieldValue = (*ParseValue)->TryGetField(Pair.Key);
134   Вызывает TestNotNull(TEXT("ParseObject"), ParseFieldValue.Get())
135   Вызывает TestEqual(TEXT("ParseObject"), *Pair.Value, *ParseFieldValue)
138 Возвращает true
```

<a id="sym-857268"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseObjectMissingField::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 142 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseObjectMissingField,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseObject.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseObjectMissingField::RunTest(const FString & InParameters)
```

AST · строки 142–156

```
144 Объявляет — FString Key = TEXT("KeyObject");
145 Объявляет — FString KeyInvalid = TEXT("KeyInvalid");
146 Объявляет — TSharedPtr<FJsonObject> Value = MakeShared<FJsonObject>();
147 Вызывает Value->SetStringField(TEXT("Field"), TEXT("Value"))
149 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
150 Вызывает Object->SetObjectField(Key, Value)
152 Объявляет — const TSharedPtr<FJsonObject>* ParseValue;
153 Вызывает TestTrue(TEXT("ParseObject"), FJsonUtility::ParseObject(Object, KeyInvalid, ParseValue).HasError())
155 Возвращает true
```

<a id="sym-857269"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseArray::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 159 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseArray,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseArray.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseArray::RunTest(const FString & InParameters)
```

AST · строки 159–184

```
161 Объявляет — FString Key = TEXT("KeyArray");
163 Объявляет — constexpr uint32 MaxNumberOfElemens = 10;
164 Объявляет — TArray<TSharedPtr<FJsonValue>> Value;
165 Вызывает Value.Reserve(MaxNumberOfElemens)
167 Цикл — for (int32 ArrayValue = 0; ArrayValue < MaxNumberOfElemens; ++ArrayValue)
169   Вызывает Value.Add(MakeShared<FJsonValueNumber>(ArrayValue))
172 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
173 Вызывает Object->SetArrayField(Key, Value)
175 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ParseValue;
176 Вызывает TestTrue(TEXT("ParseArray"), FJsonUtility::ParseArray(Object, Key, ParseValue).HasValue())
178 Цикл — for (int32 Index = 0; Index < MaxNumberOfElemens; ++Index)
180   Вызывает TestEqual(TEXT("ParseArray"), Value[Index], (*ParseValue)[Index])
183 Возвращает true
```

<a id="sym-857270"></a>

## UE::CaptureManager::TControlJsonUtilitiesParseArrayMissingField::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 187 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesParseArrayMissingField,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.ParseArray.MissingField",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesParseArrayMissingField::RunTest(const FString & InParameters)
```

AST · строки 187–208

```
189 Объявляет — FString Key = TEXT("KeyArray");
190 Объявляет — FString KeyInvalid = TEXT("KeyInvalid");
192 Объявляет — constexpr uint32 MaxNumberOfElemens = 10;
193 Объявляет — TArray<TSharedPtr<FJsonValue>> Value;
194 Вызывает Value.Reserve(MaxNumberOfElemens)
196 Цикл — for (int32 ArrayValue = 0; ArrayValue < MaxNumberOfElemens; ++ArrayValue)
198   Вызывает Value.Add(MakeShared<FJsonValueNumber>(ArrayValue))
201 Объявляет — TSharedPtr<FJsonObject> Object = MakeShared<FJsonObject>();
202 Вызывает Object->SetArrayField(Key, Value)
204 Объявляет — const TArray<TSharedPtr<FJsonValue>>* ParseValue;
205 Вызывает TestTrue(TEXT("ParseArray"), FJsonUtility::ParseArray(Object, KeyInvalid, ParseValue).HasError())
207 Возвращает true
```

<a id="sym-857271"></a>

## UE::CaptureManager::TControlJsonUtilitiesCreateJsonFromData::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 211 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesCreateJsonFromData,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.CreateJsonFromData.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesCreateJsonFromData::RunTest(const FString & InParameters)
```

AST · строки 211–229

```
213 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(TEXT("{\"Hello\":\"World\",\"Time\":123123123}"));
215 Объявляет — TArray<uint8> Data(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
217 Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
218 Вызывает TestTrue(TEXT("CreateJsonFromData"), FJsonUtility::CreateJsonFromUTF8Data(Data, Json))
220 Объявляет — FString ValueStr;
221 Вызывает TestTrue(TEXT("CreateJsonFromData"), Json->TryGetStringField(TEXT("Hello"), ValueStr))
222 Вызывает TestEqual(TEXT("CreateJsonFromData"), TEXT("World"), ValueStr)
224 Объявляет — uint32 ValueInt;
225 Вызывает TestTrue(TEXT("CreateJsonFromData"), Json->TryGetNumberField(TEXT("Time"), ValueInt))
226 Вызывает TestEqual(TEXT("CreateJsonFromData"), 123123123, ValueInt)
228 Возвращает true
```

<a id="sym-857272"></a>

## UE::CaptureManager::TControlJsonUtilitiesCreateJsonFromDataFail::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 232 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesCreateJsonFromDataFail,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.CreateJsonFromData.Failure",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesCreateJsonFromDataFail::RunTest(const FString & InParameters)
```

AST · строки 232–242

```
234 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(TEXT("\"Hello\":\"World\",\"Time\":123123123"));
236 Объявляет — TArray<uint8> Data(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
238 Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
239 Вызывает TestFalse(TEXT("CreateJsonFromData"), FJsonUtility::CreateJsonFromUTF8Data(Data, Json))
241 Возвращает true
```

<a id="sym-857273"></a>

## UE::CaptureManager::TControlJsonUtilitiesCreateDataFromJson::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlJsonUtilities.cpp, строка 245 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlJsonUtilitiesCreateDataFromJson,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlJsonUtilities.CreateDataFromJson.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlJsonUtilitiesCreateDataFromJson::RunTest(const FString & InParameters)
```

AST · строки 245–259

```
247 Объявляет — TSharedPtr<FJsonObject> Json = MakeShared<FJsonObject>();
248 Вызывает Json->SetStringField(TEXT("Hello"), TEXT("World"))
249 Вызывает Json->SetNumberField(TEXT("Time"), 123123123)
251 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(TEXT("{\"Hello\":\"World\",\"Time\":123123123}"));
252 Объявляет — TArray<uint8> ExpectedData(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
254 Объявляет — TArray<uint8> Data;
255 Вызывает TestTrue(TEXT("CreateDataFromJson"), FJsonUtility::CreateUTF8DataFromJson(Json, Data))
256 Вызывает TestEqual(TEXT("CreateDataFromJson"), Data, ExpectedData)
258 Возвращает true
```

<a id="sym-857274"></a>

## UE::CaptureManager::TControlMessageDeserializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 17–38

```
19 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"timestamp\":112233445566,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
21 Объявляет — TArray<uint8> Data;
22 Вызывает Data.Append(Payload)
24 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
25 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasValue())
27 Объявляет — FControlMessage Message = DeserializeResult.StealValue();
28 Вызывает TestEqual(TEXT("Deserialize"), Message.GetAddressPath(), TEXT("/session/start"))
29 Вызывает TestEqual(TEXT("Deserialize"), Message.GetSessionId(), TEXT("handshake"))
30 Вызывает TestEqual(TEXT("Deserialize"), Message.GetTransactionId(), (uint32) 123456789)
31 Вызывает TestEqual(TEXT("Deserialize"), Message.GetTimestamp(), (uint64) 112233445566)
32 Вызывает TestEqual(TEXT("Deserialize"), Message.GetType(), FControlMessage::EType::Request)
33 Вызывает TestNull(TEXT("Deserialize"), Message.GetBody().Get())
34 Вызывает TestTrue(TEXT("Deserialize"), Message.GetErrorName().IsEmpty())
35 Вызывает TestTrue(TEXT("Deserialize"), Message.GetErrorDescription().IsEmpty())
37 Возвращает true
```

<a id="sym-857275"></a>

## UE::CaptureManager::TControlMessageDeserializeTestInvalidPayload::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 41 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeTestInvalidPayload,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.DeserializeOne.InvalidPayload",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeTestInvalidPayload::RunTest(const FString & InParameters)
```

AST · строки 41–53

```
44 Объявляет — FString Payload = TEXT("Hello");
46 Объявляет — TArray<uint8> Data;
47 Вызывает Data.Append(Payload)
49 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
50 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasError())
52 Возвращает true
```

<a id="sym-857276"></a>

## UE::CaptureManager::TControlMessageDeserializeSessionIdMissingTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 56 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeSessionIdMissingTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Deserialize.SessionIdMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeSessionIdMissingTest::RunTest(const FString & InParameters)
```

AST · строки 56–67

```
58 Объявляет — FString Payload = TEXT("{\"transactionId\":123456789,\"timestamp\":112233445566,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
60 Объявляет — TArray<uint8> Data;
61 Вызывает Data.Append(Payload)
63 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
64 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasError())
66 Возвращает true
```

<a id="sym-857277"></a>

## UE::CaptureManager::TControlMessageDeserializeTransactionIdMissingTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 70 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeTransactionIdMissingTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Deserialize.TransactionIdMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeTransactionIdMissingTest::RunTest(const FString & InParameters)
```

AST · строки 70–81

```
72 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"timestamp\":112233445566,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
74 Объявляет — TArray<uint8> Data;
75 Вызывает Data.Append(Payload)
77 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
78 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasError())
80 Возвращает true
```

<a id="sym-857278"></a>

## UE::CaptureManager::TControlMessageDeserializeTimestampMissingTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 84 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeTimestampMissingTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Deserialize.TimestampMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeTimestampMissingTest::RunTest(const FString & InParameters)
```

AST · строки 84–95

```
86 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"type\":\"request\",\"addressPath\":\"/session/start\"}");
88 Объявляет — TArray<uint8> Data;
89 Вызывает Data.Append(Payload)
91 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
92 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasError())
94 Возвращает true
```

<a id="sym-857279"></a>

## UE::CaptureManager::TControlMessageDeserializeTypeMissingTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 98 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeTypeMissingTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Deserialize.TypeMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeTypeMissingTest::RunTest(const FString & InParameters)
```

AST · строки 98–109

```
100 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"timestamp\":112233445566,\"addressPath\":\"/session/start\"}");
102 Объявляет — TArray<uint8> Data;
103 Вызывает Data.Append(Payload)
105 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
106 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasError())
108 Возвращает true
```

<a id="sym-857280"></a>

## UE::CaptureManager::TControlMessageDeserializeAddressPathMissingTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 112 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageDeserializeAddressPathMissingTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Deserialize.AddressPathMissing",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageDeserializeAddressPathMissingTest::RunTest(const FString & InParameters)
```

AST · строки 112–123

```
114 Объявляет — FString Payload = TEXT("{\"sessionId\":\"handshake\",\"transactionId\":123456789,\"timestamp\":112233445566,\"type\":\"request\"}");
116 Объявляет — TArray<uint8> Data;
117 Вызывает Data.Append(Payload)
119 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(FControlPacket(VERSION, MoveTemp(Data)));
120 Вызывает TestTrue(TEXT("Deserialize"), DeserializeResult.HasError())
122 Возвращает true
```

<a id="sym-857281"></a>

## UE::CaptureManager::TControlMessageSerializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlMessage.cpp, строка 126 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlMessageSerializeTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlMessage.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlMessageSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 126–150

```
128 Объявляет — FControlMessage Message(TEXT("/session/start"), FControlMessage::EType::Request, nullptr);
129 Вызывает Message.SetSessionId(TEXT("handshake"))
130 Вызывает Message.SetTransactionId(123456789)
131 Вызывает Message.SetTimestamp(112233445566)
133 Объявляет — TProtocolResult<FControlPacket> SerializeResult = FControlMessage::Serialize(Message);
134 Вызывает TestTrue(TEXT("Serialize"), SerializeResult.HasValue())
136 Объявляет — TProtocolResult<FControlMessage> DeserializeResult = FControlMessage::Deserialize(SerializeResult.StealValue());
137 Вызывает TestTrue(TEXT("Serialize"), DeserializeResult.HasValue())
139 Объявляет — FControlMessage DeserializedMessage = DeserializeResult.StealValue();
140 Вызывает TestEqual(TEXT("Serialize"), Message.GetAddressPath(), DeserializedMessage.GetAddressPath())
141 Вызывает TestEqual(TEXT("Serialize"), Message.GetSessionId(), DeserializedMessage.GetSessionId())
142 Вызывает TestEqual(TEXT("Serialize"), Message.GetTransactionId(), DeserializedMessage.GetTransactionId())
143 Вызывает TestEqual(TEXT("Serialize"), Message.GetTimestamp(), DeserializedMessage.GetTimestamp())
144 Вызывает TestEqual(TEXT("Serialize"), Message.GetType(), DeserializedMessage.GetType())
145 Вызывает TestEqual(TEXT("Serialize"), Message.GetBody(), DeserializedMessage.GetBody())
146 Вызывает TestEqual(TEXT("Serialize"), Message.GetErrorName(), DeserializedMessage.GetErrorName())
147 Вызывает TestEqual(TEXT("Serialize"), Message.GetErrorDescription(), DeserializedMessage.GetErrorDescription())
149 Возвращает true
```

<a id="sym-857282"></a>

## UE::CaptureManager::TControlPacketDeserializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlPacketDeserializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlPacket.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlPacketDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 17–57

```
20 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
21 Объявляет — const uint16 Version = 1;
22 Объявляет — const FString Payload = TEXT("{\"Hello\": \"World\"}");
23 Объявляет — const uint32 Length = Payload.Len();
25 Объявляет — TArray<uint8> Packet;
26 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
27 Вызывает Packet.Append(Header)
28 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
29 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
30 Вызывает Packet.Append(Payload)
32 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
35 Объявляет — TProtocolResult<FControlPacketHeader> HeaderResult = FControlPacketHeader::Deserialize(DataProvider);
36 Вызывает TestTrue(TEXT("Header Deserialize"), HeaderResult.HasValue())
38 Объявляет — FControlPacketHeader ControlHeader = HeaderResult.StealValue();
39 Объявляет — TProtocolResult<FControlPacket> PacketProtocolResult = FControlPacket::Deserialize(ControlHeader, DataProvider);
40 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketProtocolResult.HasValue())
42 Объявляет — FControlPacket ControlPacket = PacketProtocolResult.StealValue();
43 Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetVersion(), Version)
44 Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetPayloadSize(), Length)
46 Объявляет — TArray<uint8> PayloadData = ControlPacket.GetPayload();
48 Объявляет — TSharedPtr<FJsonObject> JsonPayload;
49 Объявляет — bool Result = FJsonUtility::CreateJsonFromUTF8Data(PayloadData, JsonPayload);
50 Вызывает TestTrue(TEXT("Packet Deserialize"), Result)
52 Объявляет — FString Field;
53 Вызывает TestTrue(TEXT("Packet Deserialize"), JsonPayload->TryGetStringField(TEXT("Hello"), Field))
54 Вызывает TestEqual(TEXT("Packet Deserialize"), TEXT("World"), Field)
56 Возвращает true
```

<a id="sym-857283"></a>

## UE::CaptureManager::TControlPacketDeserializeOneTestInvalidHeader::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 60 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlPacketDeserializeOneTestInvalidHeader,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlPacket.DeserializeOne.InvalidHeader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlPacketDeserializeOneTestInvalidHeader::RunTest(const FString & InParameters)
```

AST · строки 60–82

```
63 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', '\0' };
64 Объявляет — const uint16 Version = 1;
65 Объявляет — const FString Payload = TEXT("{\"Hello\": \"World\"}");
66 Объявляет — const uint32 Length = Payload.Len();
68 Объявляет — TArray<uint8> Packet;
69 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
70 Вызывает Packet.Append(Header)
71 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
72 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
73 Вызывает Packet.Append(Payload)
75 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
78 Объявляет — TProtocolResult<FControlPacketHeader> HeaderResult = FControlPacketHeader::Deserialize(DataProvider);
79 Вызывает TestTrue(TEXT("Header Deserialize"), HeaderResult.HasError())
81 Возвращает true
```

<a id="sym-857284"></a>

## UE::CaptureManager::TControlPacketDeserializeMoreTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 85 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlPacketDeserializeMoreTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlPacket.DeserializeMore.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlPacketDeserializeMoreTest::RunTest(const FString & InParameters)
```

AST · строки 85–136

```
88 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
89 Объявляет — const uint16 Version = 1;
90 Объявляет — const FString Payload = TEXT("{\"Hello\": \"World\"}");
91 Объявляет — const uint32 Length = Payload.Len();
93 Объявляет — constexpr uint32 NumberOfPackets = 5;
95 Объявляет — TArray<uint8> Packet;
96 Цикл — for (int32 PacketIndex = 0; PacketIndex < NumberOfPackets; ++PacketIndex)
98   Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
99   Вызывает Packet.Append(Header)
100   Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
101   Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
102   Вызывает Packet.Append(Payload)
105 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
108 Объявляет — uint32 PacketsDeserialized = 0;
109 Цикл с условием — while (PacketsDeserialized != NumberOfPackets)
111   Объявляет — TProtocolResult<FControlPacketHeader> HeaderResult = FControlPacketHeader::Deserialize(DataProvider);
112   Вызывает TestTrue(TEXT("Header Deserialize"), HeaderResult.HasValue())
114   Объявляет — FControlPacketHeader ControlHeader = HeaderResult.StealValue();
115   Объявляет — TProtocolResult<FControlPacket> PacketProtocolResult = FControlPacket::Deserialize(ControlHeader, DataProvider);
116   Вызывает TestTrue(TEXT("Packet Deserialize"), PacketProtocolResult.HasValue())
118   Объявляет — FControlPacket ControlPacket = PacketProtocolResult.StealValue();
119   Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetVersion(), Version)
120   Вызывает TestEqual(TEXT("Packet Deserialize"), ControlPacket.GetPayloadSize(), Length)
122   Объявляет — TArray<uint8> PayloadData = ControlPacket.GetPayload();
124   Объявляет — TSharedPtr<FJsonObject> JsonPayload;
125   Объявляет — bool Result = FJsonUtility::CreateJsonFromUTF8Data(PayloadData, JsonPayload);
126   Вызывает TestTrue(TEXT("Packet Deserialize"), Result)
128   Объявляет — FString Field;
129   Вызывает TestTrue(TEXT("Packet Deserialize"), JsonPayload->TryGetStringField(TEXT("Hello"), Field))
130   Вызывает TestEqual(TEXT("Packet Deserialize"), TEXT("World"), Field)
132   Операция — ++PacketsDeserialized
135 Возвращает true
```

<a id="sym-857285"></a>

## UE::CaptureManager::TControlPacketSerializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 139 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlPacketSerializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlPacket.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlPacketSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 139–165

```
141 Объявляет — FDataSender DataReceiver;
144 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
145 Объявляет — const uint16 Version = 1;
146 Объявляет — const FString Payload = TEXT("{\"Hello\":\"World\"}");
147 Объявляет — const uint32 Length = Payload.Len();
149 Объявляет — TArray<uint8> PayloadData;
150 Вызывает PayloadData.Append(Payload)
152 Объявляет — TArray<uint8> Packet;
153 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
154 Вызывает Packet.Append(Header)
155 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
156 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
157 Вызывает Packet.Append(PayloadData)
159 Объявляет — FControlPacket ControlPacket(Version, MoveTemp(PayloadData));
161 Вызывает TestTrue(TEXT("Packet Serialize"), FControlPacket::Serialize(ControlPacket, DataReceiver).HasValue())
162 Вызывает TestEqual(TEXT("Packet Serialize"), Packet, DataReceiver.GetData())
164 Возвращает true
```

<a id="sym-857286"></a>

## UE::CaptureManager::TControlPacketSerializeOneTestFailed::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlPacket.cpp, строка 168 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TControlPacketSerializeOneTestFailed,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlPacket.SerializeOne.Failure",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TControlPacketSerializeOneTestFailed::RunTest(const FString & InParameters)
```

AST · строки 168–193

```
170 Объявляет — FFailedDataSender DataReceiver;
173 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'C', 'O', 'N', 'T', 'R', 'O', 'L', '\0' };
174 Объявляет — const uint16 Version = 1;
175 Объявляет — const FString Payload = TEXT("{\"Hello\":\"World\"}");
176 Объявляет — const uint32 Length = Payload.Len();
178 Объявляет — TArray<uint8> PayloadData;
179 Вызывает PayloadData.Append(Payload)
181 Объявляет — TArray<uint8> Packet;
182 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(Length) + Length)
183 Вызывает Packet.Append(Header)
184 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
185 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
186 Вызывает Packet.Append(PayloadData)
188 Объявляет — FControlPacket ControlPacket(Version, MoveTemp(PayloadData));
190 Вызывает TestTrue(TEXT("Packet Serialize"), FControlPacket::Serialize(ControlPacket, DataReceiver).HasError())
192 Возвращает true
```

<a id="sym-857287"></a>

## UE::CaptureManager::TGetServerInformationTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetServerInformationTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.GetServerInformation.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetServerInformationTest::RunTest(const FString & InParameters)
```

AST · строки 16–24

```
18 Объявляет — FGetServerInformationRequest Request;
20 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GGetServerInformation)
21 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
23 Возвращает true
```

<a id="sym-857288"></a>

## UE::CaptureManager::TKeepAliveRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 27 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TKeepAliveRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.KeepAlive.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TKeepAliveRequestTest::RunTest(const FString & InParameters)
```

AST · строки 27–35

```
29 Объявляет — FKeepAliveRequest Request;
31 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GKeepAlive)
32 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
34 Возвращает true
```

<a id="sym-857289"></a>

## UE::CaptureManager::TStartSessionRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 38 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStartSessionRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.StartSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStartSessionRequestTest::RunTest(const FString & InParameters)
```

AST · строки 38–46

```
40 Объявляет — FStartSessionRequest Request;
42 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GStartSession)
43 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
45 Возвращает true
```

<a id="sym-857290"></a>

## UE::CaptureManager::TStopSessionRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 49 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStopSessionRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.StopSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStopSessionRequestTest::RunTest(const FString & InParameters)
```

AST · строки 49–57

```
51 Объявляет — FStopSessionRequest Request;
53 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GStopSession)
54 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
56 Возвращает true
```

<a id="sym-857291"></a>

## UE::CaptureManager::TSubscribeRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 60 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TSubscribeRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.Subscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TSubscribeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 60–68

```
62 Объявляет — FSubscribeRequest Request;
64 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GSubscribe)
65 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
67 Возвращает true
```

<a id="sym-857292"></a>

## UE::CaptureManager::TUnsubscribeRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 71 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TUnsubscribeRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.Unsubscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TUnsubscribeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 71–79

```
73 Объявляет — FUnsubscribeRequest Request;
75 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GUnsubscribe)
76 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
78 Возвращает true
```

<a id="sym-857293"></a>

## UE::CaptureManager::TGetStateRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 82 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetStateRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.GetState.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetStateRequestTest::RunTest(const FString & InParameters)
```

AST · строки 82–90

```
84 Объявляет — FGetStateRequest Request;
86 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GGetState)
87 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
89 Возвращает true
```

<a id="sym-857294"></a>

## UE::CaptureManager::TStartRecordingTakeRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 93 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStartRecordingTakeRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.StartRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStartRecordingTakeRequestTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 93–124

```
95 Объявляет — FString String = TEXT("{\
        \"slateName\": \"Slate\",\
        \"takeNumber\": 0,\
        \"subject\": \"Subject\",\
        \"scenario\": \"Scenario\",\
        \"tags\": [\"Tag1\", \"Tag2\", \"Tag3\"]\
    }");
103 Вызывает String.ConvertTabsToSpacesInline(2)
104 Вызывает String.RemoveSpacesInline()
106 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(*String);
108 Объявляет — FString SlateName = TEXT("Slate");
109 Объявляет — FString Subject = TEXT("Subject");
110 Объявляет — FString Scenario = TEXT("Scenario");
111 Объявляет — TArray<FString> Tags = { TEXT("Tag1"), TEXT("Tag2"), TEXT("Tag3") };
113 Объявляет — FStartRecordingTakeRequest Request(SlateName, 0, Subject, Scenario, Tags);
115 Объявляет — TArray<uint8> Body;
116 Вызывает TestTrue(TEXT("CreateDataFromJson"), FJsonUtility::CreateUTF8DataFromJson(Request.GetBody(), Body))
118 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GStartRecordingTake)
120 Объявляет — TArray<uint8> BodyExpected(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
121 Вызывает TestEqual(TEXT("GetBody"), Body, BodyExpected)
123 Возвращает true
```

<a id="sym-857295"></a>

## UE::CaptureManager::TStopRecordingTakeRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 127 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStopRecordingTakeRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.StopRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStopRecordingTakeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 127–135

```
129 Объявляет — FStopRecordingTakeRequest Request;
131 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GStopRecordingTake)
132 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
134 Возвращает true
```

<a id="sym-857296"></a>

## UE::CaptureManager::TAbortRecordingTakeRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 138 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TAbortRecordingTakeRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.AbortRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TAbortRecordingTakeRequestTest::RunTest(const FString & InParameters)
```

AST · строки 138–146

```
140 Объявляет — FAbortRecordingTakeRequest Request;
142 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GAbortRecordingTake)
143 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
145 Возвращает true
```

<a id="sym-857297"></a>

## UE::CaptureManager::TGetTakeListRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 149 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetTakeListRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.GetTakeList.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetTakeListRequestTest::RunTest(const FString & InParameters)
```

AST · строки 149–157

```
151 Объявляет — FGetTakeListRequest Request;
153 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GGetTakeList)
154 Вызывает TestFalse(TEXT("GetBody"), Request.GetBody().IsValid())
156 Возвращает true
```

<a id="sym-857298"></a>

## UE::CaptureManager::TGetTakeMetadataRequestTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlRequest.cpp, строка 160 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetTakeMetadataRequestTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlRequest.GetTakeMetadata.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetTakeMetadataRequestTest::RunTest(const FString & InParameters)
```

AST с фрагментами · строки 160–183

```
162 Объявляет — FString String = TEXT("{\
        \"names\": [\"TakeName1\", \"TakeName2\", \"TakeName3\"]\
    }");
166 Вызывает String.ConvertTabsToSpacesInline(2)
167 Вызывает String.RemoveSpacesInline()
169 Объявляет — auto ConvertedString = StringCast<UTF8CHAR>(*String);
171 Объявляет — TArray<FString> Takes = { TEXT("TakeName1"), TEXT("TakeName2"), TEXT("TakeName3") };
172 Объявляет — FGetTakeMetadataRequest Request(Takes);
174 Объявляет — TArray<uint8> Body;
175 Вызывает TestTrue(TEXT("CreateDataFromJson"), FJsonUtility::CreateUTF8DataFromJson(Request.GetBody(), Body))
177 Вызывает TestEqual(TEXT("GetAddresPath"), Request.GetAddressPath(), CPS::AddressPaths::GGetTakeMetadata)
179 Объявляет — TArray<uint8> BodyExpected(reinterpret_cast<const uint8*>(ConvertedString.Get()), ConvertedString.Length());
180 Вызывает TestEqual(TEXT("GetBody"), Body, BodyExpected)
182 Возвращает true
```

<a id="sym-857299"></a>

## UE::CaptureManager::TKeepAliveResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 17 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TKeepAliveResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.KeepAlive.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TKeepAliveResponseTest::RunTest(const FString & InParameters)
```

AST · строки 17–27

```
19 Объявляет — TSharedPtr<FJsonObject> Body;
21 Объявляет — FKeepAliveResponse Response;
23 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GKeepAlive)
24 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
26 Возвращает true
```

<a id="sym-857300"></a>

## UE::CaptureManager::TStartSessionResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 30 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStartSessionResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.StartSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStartSessionResponseTest::RunTest(const FString & InParameters)
```

AST · строки 30–43

```
32 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
33 Вызывает Body->SetStringField(CPS::Properties::GSessionId, TEXT("SessionId"))
35 Объявляет — FStartSessionResponse Response;
37 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GStartSession)
38 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
40 Вызывает TestEqual(TEXT("Parse"), Response.GetSessionId(), TEXT("SessionId"))
42 Возвращает true
```

<a id="sym-857301"></a>

## UE::CaptureManager::TStopSessionResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 46 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStopSessionResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.StopSession.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStopSessionResponseTest::RunTest(const FString & InParameters)
```

AST · строки 46–56

```
48 Объявляет — TSharedPtr<FJsonObject> Body;
50 Объявляет — FStopSessionResponse Response;
52 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GStopSession)
53 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
55 Возвращает true
```

<a id="sym-857302"></a>

## UE::CaptureManager::TGetServerInformationResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 59 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetServerInformationResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.GetServerInformation.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetServerInformationResponseTest::RunTest(const FString & InParameters)
```

AST · строки 59–86

```
61 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
62 Вызывает Body->SetStringField(CPS::Properties::GId, TEXT("Id"))
63 Вызывает Body->SetStringField(CPS::Properties::GName, TEXT("Name"))
64 Вызывает Body->SetStringField(CPS::Properties::GModel, TEXT("Model"))
65 Вызывает Body->SetStringField(CPS::Properties::GPlatformName, TEXT("PlatformName"))
66 Вызывает Body->SetStringField(CPS::Properties::GPlatformVersion, TEXT("PlatformVersion"))
67 Вызывает Body->SetStringField(CPS::Properties::GSoftwareName, TEXT("SoftwareName"))
68 Вызывает Body->SetStringField(CPS::Properties::GSoftwareVersion, TEXT("SoftwareVersion"))
69 Вызывает Body->SetNumberField(CPS::Properties::GExportPort, 12345)
71 Объявляет — FGetServerInformationResponse Response;
73 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GGetServerInformation)
74 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
76 Вызывает TestEqual(TEXT("Parse"), Response.GetId(), TEXT("Id"))
77 Вызывает TestEqual(TEXT("Parse"), Response.GetName(), TEXT("Name"))
78 Вызывает TestEqual(TEXT("Parse"), Response.GetModel(), TEXT("Model"))
79 Вызывает TestEqual(TEXT("Parse"), Response.GetPlatformName(), TEXT("PlatformName"))
80 Вызывает TestEqual(TEXT("Parse"), Response.GetPlatformVersion(), TEXT("PlatformVersion"))
81 Вызывает TestEqual(TEXT("Parse"), Response.GetSoftwareName(), TEXT("SoftwareName"))
82 Вызывает TestEqual(TEXT("Parse"), Response.GetSoftwareVersion(), TEXT("SoftwareVersion"))
83 Вызывает TestEqual(TEXT("Parse"), Response.GetExportPort(), 12345)
85 Возвращает true
```

<a id="sym-857303"></a>

## UE::CaptureManager::TSubscribeResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 89 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TSubscribeResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.Subscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TSubscribeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 89–99

```
91 Объявляет — TSharedPtr<FJsonObject> Body;
93 Объявляет — FSubscribeResponse Response;
95 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GSubscribe)
96 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
98 Возвращает true
```

<a id="sym-857304"></a>

## UE::CaptureManager::TUnsubscribeResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 102 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TUnsubscribeResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.Unsubscribe.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TUnsubscribeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 102–112

```
104 Объявляет — TSharedPtr<FJsonObject> Body;
106 Объявляет — FUnsubscribeResponse Response;
108 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GUnsubscribe)
109 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
111 Возвращает true
```

<a id="sym-857305"></a>

## UE::CaptureManager::TGetStateResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 115 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetStateResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.GetState.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetStateResponseTest::RunTest(const FString & InParameters)
```

AST · строки 115–141

```
117 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
118 Вызывает Body->SetBoolField(CPS::Properties::GIsRecording, true)
120 Объявляет — TSharedPtr<FJsonObject> IOSSpecific = MakeShared<FJsonObject>();
121 Вызывает IOSSpecific->SetNumberField(CPS::Properties::GTotalCapacity, 100)
122 Вызывает IOSSpecific->SetNumberField(CPS::Properties::GRemainingCapacity, 100)
123 Вызывает IOSSpecific->SetNumberField(CPS::Properties::GBatteryLevel, 100.0)
124 Вызывает IOSSpecific->SetStringField(CPS::Properties::GThermalState, CPS::Properties::GNominal)
126 Вызывает Body->SetObjectField(CPS::Properties::GPlatformState, IOSSpecific)
128 Объявляет — FGetStateResponse Response;
130 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GGetState)
131 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
133 Вызывает TestEqual(TEXT("Parse"), Response.IsRecording(), true)
135 Объявляет — FJsonValueObject PlatformStateObj(Response.GetPlatformState());
136 Объявляет — FJsonValueObject IOSSpecificObj(IOSSpecific);
138 Вызывает TestTrue(TEXT("Parse"), FJsonValue::CompareEqual(PlatformStateObj, IOSSpecificObj))
140 Возвращает true
```

<a id="sym-857306"></a>

## UE::CaptureManager::TStartRecordingTakeResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 144 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStartRecordingTakeResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.StartRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStartRecordingTakeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 144–154

```
146 Объявляет — TSharedPtr<FJsonObject> Body;
148 Объявляет — FStartRecordingTakeResponse Response;
150 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GStartRecordingTake)
151 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
153 Возвращает true
```

<a id="sym-857307"></a>

## UE::CaptureManager::TStopRecordingTakeResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 157 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TStopRecordingTakeResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.StopRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TStopRecordingTakeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 157–170

```
159 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
160 Вызывает Body->SetStringField(CPS::Properties::GName, TEXT("TakeName"))
162 Объявляет — FStopRecordingTakeResponse Response;
164 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GStopRecordingTake)
165 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
167 Вызывает TestEqual(TEXT("Parse"), Response.GetTakeName(), TEXT("TakeName"))
169 Возвращает true
```

<a id="sym-857308"></a>

## UE::CaptureManager::TAbortRecordingTakeResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 173 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TAbortRecordingTakeResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.AbortRecordingTake.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TAbortRecordingTakeResponseTest::RunTest(const FString & InParameters)
```

AST · строки 173–183

```
175 Объявляет — TSharedPtr<FJsonObject> Body;
177 Объявляет — FAbortRecordingTakeResponse Response;
179 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GAbortRecordingTake)
180 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
182 Возвращает true
```

<a id="sym-857309"></a>

## UE::CaptureManager::TGetTakeListResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 186 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetTakeListResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.GetTakeList.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetTakeListResponseTest::RunTest(const FString & InParameters)
```

AST · строки 186–209

```
188 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
190 Объявляет — TArray<TSharedPtr<FJsonValue>> NamesJson = { MakeShared<FJsonValueString>(TEXT("Name1")), MakeShared<FJsonValueString>(TEXT("Name2")), MakeShared<FJsonValueString>(TEXT("Name3")), };
196 Вызывает Body->SetArrayField(CPS::Properties::GNames, NamesJson)
198 Объявляет — FGetTakeListResponse Response;
200 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GGetTakeList)
201 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
203 Объявляет — const TArray<FString>& Names = Response.GetNames();
204 Вызывает TestEqual(TEXT("Parse"), Names[0], TEXT("Name1"))
205 Вызывает TestEqual(TEXT("Parse"), Names[1], TEXT("Name2"))
206 Вызывает TestEqual(TEXT("Parse"), Names[2], TEXT("Name3"))
208 Возвращает true
```

<a id="sym-857310"></a>

## UE::CaptureManager::TGetTakeMetadataResponseTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlResponse.cpp, строка 212 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TGetTakeMetadataResponseTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlResponse.GetTakeMetadata.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TGetTakeMetadataResponseTest::RunTest(const FString & InParameters)
```

AST · строки 212–314

```
215 Объявляет — FString Date = FDateTime::Now().ToIso8601();
216 Объявляет — TSharedPtr<FJsonObject> TakeJson = MakeShared<FJsonObject>();
217 Вызывает TakeJson->SetStringField(CPS::Properties::GName, TEXT("Name"))
218 Вызывает TakeJson->SetStringField(CPS::Properties::GSlateName, TEXT("Slate"))
219 Вызывает TakeJson->SetNumberField(CPS::Properties::GTakeNumber, 0)
220 Вызывает TakeJson->SetStringField(CPS::Properties::GDateTime, Date)
221 Вызывает TakeJson->SetStringField(CPS::Properties::GAppVersion, TEXT("AppVersion"))
222 Вызывает TakeJson->SetStringField(CPS::Properties::GModel, TEXT("Model"))
223 Вызывает TakeJson->SetStringField(CPS::Properties::GSubject, TEXT("Subject"))
224 Вызывает TakeJson->SetStringField(CPS::Properties::GScenario, TEXT("Scenario"))
226 Объявляет — TArray<TSharedPtr<FJsonValue>> TagsJson = { MakeShared<FJsonValueString>(TEXT("Tag1")), MakeShared<FJsonValueString>(TEXT("Tag2")), MakeShared<FJsonValueString>(TEXT("Tag3")), };
232 Вызывает TakeJson->SetArrayField(CPS::Properties::GTags, TagsJson)
234 Объявляет — TSharedPtr<FJsonObject> FileJson1 = MakeShared<FJsonObject>();
235 Вызывает FileJson1->SetStringField(CPS::Properties::GName, TEXT("File1"))
236 Вызывает FileJson1->SetNumberField(CPS::Properties::GLength, 1024)
238 Объявляет — TSharedPtr<FJsonObject> FileJson2 = MakeShared<FJsonObject>();
239 Вызывает FileJson2->SetStringField(CPS::Properties::GName, TEXT("File2"))
240 Вызывает FileJson2->SetNumberField(CPS::Properties::GLength, 1024)
242 Объявляет — TSharedPtr<FJsonObject> FileJson3 = MakeShared<FJsonObject>();
243 Вызывает FileJson3->SetStringField(CPS::Properties::GName, TEXT("File3"))
244 Вызывает FileJson3->SetNumberField(CPS::Properties::GLength, 1024)
246 Объявляет — TArray<TSharedPtr<FJsonValue>> FilesJson = { MakeShared<FJsonValueObject>(FileJson1), MakeShared<FJsonValueObject>(FileJson2), MakeShared<FJsonValueObject>(FileJson3) };
252 Вызывает TakeJson->SetArrayField(CPS::Properties::GFiles, FilesJson)
254 Объявляет — TSharedPtr<FJsonObject> VideoMetadataJson = MakeShared<FJsonObject>();
255 Вызывает VideoMetadataJson->SetNumberField(CPS::Properties::GFrames, 600)
256 Вызывает VideoMetadataJson->SetNumberField(CPS::Properties::GFrameRate, 60)
257 Вызывает VideoMetadataJson->SetNumberField(CPS::Properties::GHeight, 1024)
258 Вызывает VideoMetadataJson->SetNumberField(CPS::Properties::GWidth, 1024)
260 Вызывает TakeJson->SetObjectField(CPS::Properties::GVideo, VideoMetadataJson)
262 Объявляет — TSharedPtr<FJsonObject> AudioMetadataJson = MakeShared<FJsonObject>();
263 Вызывает AudioMetadataJson->SetNumberField(CPS::Properties::GChannels, 2)
264 Вызывает AudioMetadataJson->SetNumberField(CPS::Properties::GSampleRate, 44100)
265 Вызывает AudioMetadataJson->SetNumberField(CPS::Properties::GBitsPerChannel, 8)
267 Вызывает TakeJson->SetObjectField(CPS::Properties::GAudio, AudioMetadataJson)
269 Объявляет — TArray<TSharedPtr<FJsonValue>> TakesJson = { MakeShared<FJsonValueObject>(TakeJson) };
273 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
274 Вызывает Body->SetArrayField(CPS::Properties::GTakes, TakesJson)
276 Объявляет — FGetTakeMetadataResponse Response;
278 Вызывает TestEqual(TEXT("GetAddresPath"), Response.GetAddressPath(), CPS::AddressPaths::GGetTakeMetadata)
279 Вызывает TestTrue(TEXT("Parse"), Response.Parse(Body).HasValue())
281 Объявляет — const TArray<FGetTakeMetadataResponse::FTakeObject>& Takes = Response.GetTakes();
282 Объявляет — const FGetTakeMetadataResponse::FTakeObject& Take = Takes[0];
284 Вызывает TestEqual(TEXT("Parse"), Take.Name, TEXT("Name"))
285 Вызывает TestEqual(TEXT("Parse"), Take.Slate, TEXT("Slate"))
286 Вызывает TestEqual(TEXT("Parse"), Take.TakeNumber, (uint16) 0)
287 Вызывает TestEqual(TEXT("Parse"), Take.DateTime, Date)
288 Вызывает TestEqual(TEXT("Parse"), Take.AppVersion, TEXT("AppVersion"))
289 Вызывает TestEqual(TEXT("Parse"), Take.Model, TEXT("Model"))
290 Вызывает TestEqual(TEXT("Parse"), Take.Subject, TEXT("Subject"))
291 Вызывает TestEqual(TEXT("Parse"), Take.Scenario, TEXT("Scenario"))
293 Вызывает TestEqual(TEXT("Parse"), Take.Tags[0], TEXT("Tag1"))
294 Вызывает TestEqual(TEXT("Parse"), Take.Tags[1], TEXT("Tag2"))
295 Вызывает TestEqual(TEXT("Parse"), Take.Tags[2], TEXT("Tag3"))
297 Вызывает TestEqual(TEXT("Parse"), Take.Files[0].Name, TEXT("File1"))
298 Вызывает TestEqual(TEXT("Parse"), Take.Files[0].Length, (uint64) 1024)
299 Вызывает TestEqual(TEXT("Parse"), Take.Files[1].Name, TEXT("File2"))
300 Вызывает TestEqual(TEXT("Parse"), Take.Files[1].Length, (uint64) 1024)
301 Вызывает TestEqual(TEXT("Parse"), Take.Files[2].Name, TEXT("File3"))
302 Вызывает TestEqual(TEXT("Parse"), Take.Files[2].Length, (uint64) 1024)
304 Вызывает TestEqual(TEXT("Parse"), Take.Video.Frames, (uint64) 600)
305 Вызывает TestEqual(TEXT("Parse"), Take.Video.FrameRate, (uint16) 60)
306 Вызывает TestEqual(TEXT("Parse"), Take.Video.Height, (uint32) 1024)
307 Вызывает TestEqual(TEXT("Parse"), Take.Video.Width, (uint32) 1024)
309 Вызывает TestEqual(TEXT("Parse"), Take.Audio.Channels, (uint8) 2)
310 Вызывает TestEqual(TEXT("Parse"), Take.Audio.SampleRate, (uint32) 44100)
311 Вызывает TestEqual(TEXT("Parse"), Take.Audio.BitsPerChannel, (uint8) 8)
313 Возвращает true
```

<a id="sym-857311"></a>

## UE::CaptureManager::TSessionStoppedUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 16 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TSessionStoppedUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.SessionStopped.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TSessionStoppedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 16–26

```
18 Объявляет — TSharedPtr<FJsonObject> Body;
20 Объявляет — FSessionStopped Update;
22 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GSessionStopped)
23 Вызывает TestTrue(TEXT("Parse"), Update.Parse(Body).HasValue())
25 Возвращает true
```

<a id="sym-857312"></a>

## UE::CaptureManager::TTakeAddedUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 29 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TTakeAddedUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.TakeAdded.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TTakeAddedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 29–43

```
31 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
32 Вызывает Body->SetStringField(CPS::Properties::GName, TEXT("TakeName"))
34 Объявляет — FTakeAddedUpdate Update;
36 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GTakeAdded)
38 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
39 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
40 Вызывает TestEqual(TEXT("Parse"), Update.GetTakeName(), TEXT("TakeName"))
42 Возвращает true
```

<a id="sym-857313"></a>

## UE::CaptureManager::TTakeRemovedUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 46 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TTakeRemovedUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.TakeRemoved.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TTakeRemovedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 46–60

```
48 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
49 Вызывает Body->SetStringField(CPS::Properties::GName, TEXT("TakeName"))
51 Объявляет — FTakeRemovedUpdate Update;
53 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GTakeRemoved)
55 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
56 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
57 Вызывает TestEqual(TEXT("Parse"), Update.GetTakeName(), TEXT("TakeName"))
59 Возвращает true
```

<a id="sym-857314"></a>

## UE::CaptureManager::TTakeUpdatedUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 63 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TTakeUpdatedUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.TakeUpdated.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TTakeUpdatedUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 63–77

```
65 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
66 Вызывает Body->SetStringField(CPS::Properties::GName, TEXT("TakeName"))
68 Объявляет — FTakeUpdatedUpdate Update;
70 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GTakeUpdated)
72 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
73 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
74 Вызывает TestEqual(TEXT("Parse"), Update.GetTakeName(), TEXT("TakeName"))
76 Возвращает true
```

<a id="sym-857315"></a>

## UE::CaptureManager::TRecordingStatusUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 80 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TRecordingStatusUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.RecordingStatus.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TRecordingStatusUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 80–94

```
82 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
83 Вызывает Body->SetBoolField(CPS::Properties::GIsRecording, true)
85 Объявляет — FRecordingStatusUpdate Update;
87 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GRecordingStatus)
89 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
90 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
91 Вызывает TestEqual(TEXT("Parse"), Update.IsRecording(), true)
93 Возвращает true
```

<a id="sym-857316"></a>

## UE::CaptureManager::TDiskCapacityUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 97 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiskCapacityUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.DiskCapacity.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiskCapacityUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 97–113

```
99 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
100 Вызывает Body->SetNumberField(CPS::Properties::GTotal, 1024)
101 Вызывает Body->SetNumberField(CPS::Properties::GRemaining, 512)
103 Объявляет — FDiskCapacityUpdate Update;
105 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GDiskCapacity)
107 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
108 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
109 Вызывает TestEqual(TEXT("Parse"), Update.GetTotal(), (uint64) 1024)
110 Вызывает TestEqual(TEXT("Parse"), Update.GetRemaining(), (uint64) 512)
112 Возвращает true
```

<a id="sym-857317"></a>

## UE::CaptureManager::TBatteryPercentageUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 116 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TBatteryPercentageUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.BatteryPercentage.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TBatteryPercentageUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 116–130

```
118 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
119 Вызывает Body->SetNumberField(CPS::Properties::GLevel, 100.0)
121 Объявляет — FBatteryPercentageUpdate Update;
123 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GBattery)
125 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
126 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
127 Вызывает TestEqual(TEXT("Parse"), Update.GetLevel(), (float) 100.0)
129 Возвращает true
```

<a id="sym-857318"></a>

## UE::CaptureManager::TThermalStateUpdateTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Control/TestControlUpdate.cpp, строка 133 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TThermalStateUpdateTest,"MetaHuman.Capture.CaptureProtocolStack.Control.ControlUpdate.ThermalState.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TThermalStateUpdateTest::RunTest(const FString & InParameters)
```

AST · строки 133–148

```
135 Объявляет — TSharedPtr<FJsonObject> Body = MakeShared<FJsonObject>();
137 Вызывает Body->SetStringField(CPS::Properties::GState, TEXT("nominal"))
139 Объявляет — FThermalStateUpdate Update;
141 Вызывает TestEqual(TEXT("GetAddresPath"), Update.GetAddressPath(), CPS::AddressPaths::GThermalState)
143 Объявляет — TProtocolResult<void> UpdateParseResult = Update.Parse(Body);
144 Вызывает TestTrue(TEXT("Parse"), UpdateParseResult.HasValue())
145 Вызывает TestEqual(TEXT("Parse"), Update.GetState(), FThermalStateUpdate::EState::Nominal)
147 Возвращает true
```

<a id="sym-857319"></a>

## UE::CaptureManager::TDiscoveryNotifyDeserializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryNotifyDeserializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryNotifyDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 13–53

```
16 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
17 Объявляет — constexpr uint16 Version = 2;
18 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
19 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
20 Объявляет — const FString ServerName = "Test Server Name";
21 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*ServerName);
22 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
23 Объявляет — const uint16 ControlPort = 8000;
24 Объявляет — const FDiscoveryNotify::EConnectionState ConnectionState = FDiscoveryNotify::EConnectionState::Online;
26 Объявляет — TArray<uint8> Packet;
27 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType) + ServerId.Num() +sizeof(ServerNameLength) + ServerNameLength + sizeof(ControlPort))
28 Вызывает Packet.Append(Header)
29 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
30 Вызывает Packet.Add(static_cast<uint8>(MessageType))
31 Вызывает Packet.Append(ServerId)
32 Вызывает Packet.Append(&ServerNameLength, sizeof(ServerNameLength))
33 Вызывает Packet.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
34 Вызывает Packet.Append((uint8*) &ControlPort, sizeof(ControlPort))
35 Вызывает Packet.Add(static_cast<uint8>(ConnectionState))
38 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
39 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
41 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
42 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
43 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.HasValue())
45 Объявляет — FDiscoveryNotify Notify = NotifyResult.StealValue();
46 Объявляет — int32 ServerIdCompareResult = FMemory::Memcmp(Notify.GetServerId().GetData(), ServerId.GetData(), ServerId.Num());
47 Вызывает TestTrue(TEXT("Server Id"), (ServerIdCompareResult == 0))
48 Вызывает TestEqual(TEXT("Server Name"), Notify.GetServerName(), ServerName)
49 Вызывает TestEqual(TEXT("Control Port"), Notify.GetControlPort(), ControlPort)
50 Вызывает TestEqual(TEXT("Connection State"), Notify.GetConnectionState(), ConnectionState)
52 Возвращает true
```

<a id="sym-857320"></a>

## UE::CaptureManager::TDiscoveryNotifyDeserializeTestInvalidMessageType::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 56 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryNotifyDeserializeTestInvalidMessageType,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryNotifyDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 56–78

```
59 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
60 Объявляет — constexpr uint16 Version = 2;
61 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
63 Объявляет — TArray<uint8> Packet;
64 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
65 Вызывает Packet.Append(Header)
66 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
67 Вызывает Packet.Add(static_cast<uint8>(MessageType))
70 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
71 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
73 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
74 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
75 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.HasError())
77 Возвращает true
```

<a id="sym-857321"></a>

## UE::CaptureManager::TDiscoveryNotifyDeserializeTestInvalidSize::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 81 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryNotifyDeserializeTestInvalidSize,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryNotifyDeserializeTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 81–105

```
84 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
85 Объявляет — constexpr uint16 Version = 2;
86 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
87 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
89 Объявляет — TArray<uint8> Packet;
90 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
91 Вызывает Packet.Append(Header)
92 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
93 Вызывает Packet.Add(static_cast<uint8>(MessageType))
94 Вызывает Packet.Append(ServerId)
97 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
98 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
100 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
101 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
102 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.HasError())
104 Возвращает true
```

<a id="sym-857322"></a>

## UE::CaptureManager::TDiscoveryNotifyDeserializeTestInvalidConnectionState::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 108 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryNotifyDeserializeTestInvalidConnectionState,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryNotify.Deserialize.InvalidConnectionState",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryNotifyDeserializeTestInvalidConnectionState::RunTest(const FString & InParameters)
```

AST · строки 108–141

```
111 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
112 Объявляет — constexpr uint16 Version = 2;
113 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
114 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
115 Объявляет — const FString ServerName = "Test Server Name";
116 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*ServerName);
117 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
118 Объявляет — const uint16 ControlPort = 8000;
119 Объявляет — const FDiscoveryNotify::EConnectionState ConnectionState = FDiscoveryNotify::EConnectionState::Invalid;
121 Объявляет — TArray<uint8> Packet;
122 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType) + ServerId.Num() + sizeof(ServerNameLength) + ServerNameLength + sizeof(ControlPort))
123 Вызывает Packet.Append(Header)
124 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
125 Вызывает Packet.Add(static_cast<uint8>(MessageType))
126 Вызывает Packet.Append(ServerId)
127 Вызывает Packet.Append(&ServerNameLength, sizeof(ServerNameLength))
128 Вызывает Packet.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
129 Вызывает Packet.Append((uint8*) &ControlPort, sizeof(ControlPort))
130 Вызывает Packet.Add(static_cast<uint8>(ConnectionState))
133 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
134 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
136 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
137 Объявляет — TProtocolResult<FDiscoveryNotify> NotifyResult = FDiscoveryNotify::Deserialize(DiscoveryPacket);
138 Вызывает TestTrue(TEXT("Notify Deserialize"), NotifyResult.HasError())
140 Возвращает true
```

<a id="sym-857323"></a>

## UE::CaptureManager::TDiscoveryNotifySerializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryNotify.cpp, строка 144 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryNotifySerializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryNotify.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryNotifySerializeTest::RunTest(const FString & InParameters)
```

AST · строки 144–179

```
147 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Notify;
149 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
150 Объявляет — constexpr uint16 Version = 2;
151 Объявляет — const FString ServerName = "Test Server Name";
152 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*ServerName);
153 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
154 Объявляет — const uint16 ControlPort = 8000;
155 Объявляет — const FDiscoveryNotify::EConnectionState ConnectionState = FDiscoveryNotify::EConnectionState::Online;
157 Объявляет — TArray<uint8> Payload;
158 Вызывает Payload.Reserve(ServerId.Num() + sizeof(ServerNameLength) + ServerNameLength + sizeof(ControlPort))
159 Вызывает Payload.Append(ServerId)
160 Вызывает Payload.Append(&ServerNameLength, sizeof(ServerNameLength))
161 Вызывает Payload.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
162 Вызывает Payload.Append((uint8*) &ControlPort, sizeof(ControlPort))
163 Вызывает Payload.Add(static_cast<uint8>(ConnectionState))
165 Объявляет — FDiscoveryNotify::FServerId ServerIdStatic;
166 Вызывает FMemory::Memcpy(ServerIdStatic.GetData(), ServerId.GetData(), ServerId.Num())
168 Объявляет — FDiscoveryNotify Notify(MoveTemp(ServerIdStatic), ServerName, ControlPort, ConnectionState);
171 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryNotify::Serialize(Notify);
172 Вызывает TestTrue(TEXT("Packet Serialize"), PacketResult.HasValue())
174 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
175 Вызывает TestEqual(TEXT("Message Type"), DiscoveryPacket.GetMessageType(), MessageType)
176 Вызывает TestEqual(TEXT("Payload"), DiscoveryPacket.GetPayload(), Payload)
178 Возвращает true
```

<a id="sym-857324"></a>

## UE::CaptureManager::TDiscoveryPacketDeserializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryPacketDeserializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryPacketDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 13–38

```
16 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
17 Объявляет — constexpr uint16 Version = 2;
18 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
19 Объявляет — const TArray<uint8> Payload = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x00 };
21 Объявляет — TArray<uint8> Packet;
22 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType) + Payload.Num())
23 Вызывает Packet.Append(Header)
24 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
25 Вызывает Packet.Add(static_cast<uint8>(MessageType))
26 Вызывает Packet.Append(Payload)
29 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
30 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
32 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
33 Вызывает TestEqual(TEXT("Message Type"), DiscoveryPacket.GetMessageType(), MessageType)
34 Вызывает TestEqual(TEXT("Payload Size"), DiscoveryPacket.GetPayload().Num(), Payload.Num())
35 Вызывает TestEqual(TEXT("Payload"), DiscoveryPacket.GetPayload(), Payload)
37 Возвращает true
```

<a id="sym-857325"></a>

## UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidHeaderSize::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 41 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryPacketDeserializeTestInvalidHeaderSize,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidHeaderSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidHeaderSize::RunTest(const FString & InParameters)
```

AST · строки 41–59

```
44 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', '\0' };
45 Объявляет — constexpr uint16 Version = 2;
46 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
48 Объявляет — TArray<uint8> Packet;
49 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
50 Вызывает Packet.Append(Header)
51 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
52 Вызывает Packet.Add(static_cast<uint8>(MessageType))
55 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
56 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasError())
58 Возвращает true
```

<a id="sym-857326"></a>

## UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidHeader::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 62 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryPacketDeserializeTestInvalidHeader,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidHeader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidHeader::RunTest(const FString & InParameters)
```

AST · строки 62–80

```
65 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', '\0' };
66 Объявляет — constexpr uint16 Version = 2;
67 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
69 Объявляет — TArray<uint8> Packet;
70 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
71 Вызывает Packet.Append(Header)
72 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
73 Вызывает Packet.Add(static_cast<uint8>(MessageType))
76 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
77 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasError())
79 Возвращает true
```

<a id="sym-857327"></a>

## UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidVersion::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryPacketDeserializeTestInvalidVersion,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidVersion",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidVersion::RunTest(const FString & InParameters)
```

AST · строки 83–101

```
86 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
87 Объявляет — constexpr uint16 Version = 1;
88 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
90 Объявляет — TArray<uint8> Packet;
91 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
92 Вызывает Packet.Append(Header)
93 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
94 Вызывает Packet.Add(static_cast<uint8>(MessageType))
97 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
98 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasError())
100 Возвращает true
```

<a id="sym-857328"></a>

## UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidMessageType::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 104 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryPacketDeserializeTestInvalidMessageType,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryPacket.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryPacketDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 104–122

```
107 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
108 Объявляет — constexpr uint16 Version = 2;
109 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Invalid;
111 Объявляет — TArray<uint8> Packet;
112 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
113 Вызывает Packet.Append(Header)
114 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
115 Вызывает Packet.Add(static_cast<uint8>(MessageType))
118 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
119 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasError())
121 Возвращает true
```

<a id="sym-857329"></a>

## UE::CaptureManager::TDiscoveryPacketSerializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryPacket.cpp, строка 125 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryPacketSerializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryPacket.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryPacketSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 125–148

```
128 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
129 Объявляет — constexpr uint16 Version = 2;
130 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
132 Объявляет — TArray<uint8> Packet;
133 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
134 Вызывает Packet.Append(Header)
135 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
136 Вызывает Packet.Add(static_cast<uint8>(MessageType))
138 Объявляет — FDiscoveryPacket DiscoveryPacket(MessageType, TArray<uint8>());
141 Объявляет — TProtocolResult<TArray<uint8>> DataResult = FDiscoveryPacket::Serialize(DiscoveryPacket);
142 Вызывает TestTrue(TEXT("Packet Serialize"), DataResult.HasValue())
144 Объявляет — TArray<uint8> Data = DataResult.StealValue();
145 Вызывает TestEqual(TEXT("Packet Serialize"), Packet, Data)
147 Возвращает true
```

<a id="sym-857330"></a>

## UE::CaptureManager::TDiscoveryRequestDeserializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryRequest.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryRequestDeserializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryRequest.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryRequestDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 13–35

```
16 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
17 Объявляет — constexpr uint16 Version = 2;
18 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
20 Объявляет — TArray<uint8> Packet;
21 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
22 Вызывает Packet.Append(Header)
23 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
24 Вызывает Packet.Add(static_cast<uint8>(MessageType))
27 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
28 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
30 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
31 Объявляет — TProtocolResult<FDiscoveryRequest> RequestResult = FDiscoveryRequest::Deserialize(DiscoveryPacket);
32 Вызывает TestTrue(TEXT("Request Deserialize"), RequestResult.HasValue())
34 Возвращает true
```

<a id="sym-857331"></a>

## UE::CaptureManager::TDiscoveryRequestDeserializeTestInvalidMessageType::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryRequest.cpp, строка 38 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryRequestDeserializeTestInvalidMessageType,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryRequest.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryRequestDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 38–61

```
41 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
42 Объявляет — constexpr uint16 Version = 2;
43 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
45 Объявляет — TArray<uint8> Packet;
46 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
47 Вызывает Packet.Append(Header)
48 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
49 Вызывает Packet.Add(static_cast<uint8>(MessageType))
52 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
53 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
55 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
57 Объявляет — TProtocolResult<FDiscoveryRequest> RequestResult = FDiscoveryRequest::Deserialize(DiscoveryPacket);
58 Вызывает TestTrue(TEXT("Request Deserialize"), RequestResult.HasError())
60 Возвращает true
```

<a id="sym-857332"></a>

## UE::CaptureManager::TDiscoveryRequestSerializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryRequest.cpp, строка 64 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryRequestSerializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryRequest.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryRequestSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 64–80

```
67 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
69 Объявляет — FDiscoveryRequest Request;
72 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryRequest::Serialize(Request);
73 Вызывает TestTrue(TEXT("Request Serialize"), PacketResult.HasValue())
75 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
76 Вызывает TestEqual(TEXT("Request Serialize"), DiscoveryPacket.GetMessageType(), MessageType)
77 Вызывает TestTrue(TEXT("Request Serialize"), DiscoveryPacket.GetPayload().IsEmpty())
79 Возвращает true
```

<a id="sym-857333"></a>

## UE::CaptureManager::TDiscoveryResponseDeserializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 13 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryResponseDeserializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryResponse.Deserialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryResponseDeserializeTest::RunTest(const FString & InParameters)
```

AST · строки 13–50

```
16 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
17 Объявляет — constexpr uint16 Version = 2;
18 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
19 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
20 Объявляет — const FString ServerName = "Test Server Name";
21 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*ServerName);
22 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
23 Объявляет — const uint16 ControlPort = 8000;
25 Объявляет — TArray<uint8> Packet;
26 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType) + ServerId.Num() + sizeof(ServerNameLength) + ServerNameLength + sizeof(ControlPort))
27 Вызывает Packet.Append(Header)
28 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
29 Вызывает Packet.Add(static_cast<uint8>(MessageType))
30 Вызывает Packet.Append(ServerId)
31 Вызывает Packet.Append(&ServerNameLength, sizeof(ServerNameLength))
32 Вызывает Packet.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
33 Вызывает Packet.Append((uint8*) &ControlPort, sizeof(ControlPort))
36 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
37 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
39 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
40 Объявляет — TProtocolResult<FDiscoveryResponse> ResponseResult = FDiscoveryResponse::Deserialize(DiscoveryPacket);
41 Вызывает TestTrue(TEXT("Response Deserialize"), ResponseResult.HasValue())
43 Объявляет — FDiscoveryResponse Response = ResponseResult.StealValue();
44 Объявляет — int32 ServerIdCompareResult = FMemory::Memcmp(Response.GetServerId().GetData(), ServerId.GetData(), ServerId.Num());
45 Вызывает TestTrue(TEXT("ServerId"), (ServerIdCompareResult == 0))
46 Вызывает TestEqual(TEXT("Server Name"), Response.GetServerName(), ServerName)
47 Вызывает TestEqual(TEXT("Control Port"), Response.GetControlPort(), ControlPort)
49 Возвращает true
```

<a id="sym-857334"></a>

## UE::CaptureManager::TDiscoveryResponseDeserializeTestInvalidMessageType::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 53 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryResponseDeserializeTestInvalidMessageType,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryResponse.Deserialize.InvalidMessageType",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryResponseDeserializeTestInvalidMessageType::RunTest(const FString & InParameters)
```

AST · строки 53–75

```
56 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
57 Объявляет — constexpr uint16 Version = 2;
58 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Request;
60 Объявляет — TArray<uint8> Packet;
61 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
62 Вызывает Packet.Append(Header)
63 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
64 Вызывает Packet.Add(static_cast<uint8>(MessageType))
67 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
68 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
70 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
71 Объявляет — TProtocolResult<FDiscoveryResponse> ResponseResult = FDiscoveryResponse::Deserialize(DiscoveryPacket);
72 Вызывает TestTrue(TEXT("Response Deserialize"), ResponseResult.HasError())
74 Возвращает true
```

<a id="sym-857335"></a>

## UE::CaptureManager::TDiscoveryResponseDeserializeTestInvalidSize::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 78 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryResponseDeserializeTestInvalidSize,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryResponse.Deserialize.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryResponseDeserializeTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 78–102

```
81 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'D', 'I', 'S', 'C', 'O', 'V', 'E', 'R', '\0' };
82 Объявляет — constexpr uint16 Version = 2;
83 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
84 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
86 Объявляет — TArray<uint8> Packet;
87 Вызывает Packet.Reserve(Header.Num() + sizeof(Version) + sizeof(MessageType))
88 Вызывает Packet.Append(Header)
89 Вызывает Packet.Append((uint8*) &Version, sizeof(Version))
90 Вызывает Packet.Add(static_cast<uint8>(MessageType))
91 Вызывает Packet.Append(ServerId)
94 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryPacket::Deserialize(Packet);
95 Вызывает TestTrue(TEXT("Packet Deserialize"), PacketResult.HasValue())
97 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
98 Объявляет — TProtocolResult<FDiscoveryResponse> ResponseResult = FDiscoveryResponse::Deserialize(DiscoveryPacket);
99 Вызывает TestTrue(TEXT("Response Deserialize"), ResponseResult.HasError())
101 Возвращает true
```

<a id="sym-857336"></a>

## UE::CaptureManager::TDiscoveryResponseSerializeTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Discovery/TestDiscoveryResponse.cpp, строка 105 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TDiscoveryResponseSerializeTest,"MetaHuman.Capture.CaptureProtocolStack.Discovery.DiscoveryResponse.Serialize.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TDiscoveryResponseSerializeTest::RunTest(const FString & InParameters)
```

AST · строки 105–137

```
108 Объявляет — const FDiscoveryPacket::EMessageType MessageType = FDiscoveryPacket::EMessageType::Response;
110 Объявляет — const TArray<uint8> ServerId = { 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f, 0x0d, 0x0e, 0x0a, 0x0d, 0x0b, 0x0e, 0x0e, 0x0f };
111 Объявляет — const FString ServerName = "Test Server Name";
112 Объявляет — const auto UTF8ServerName = StringCast<UTF8CHAR>(*ServerName);
113 Объявляет — const uint8 ServerNameLength = UTF8ServerName.Length();
114 Объявляет — const uint16 ControlPort = 8000;
116 Объявляет — TArray<uint8> Payload;
117 Вызывает Payload.Reserve(ServerId.Num() + sizeof(ServerNameLength) + ServerNameLength + sizeof(ControlPort))
118 Вызывает Payload.Append(ServerId)
119 Вызывает Payload.Append(&ServerNameLength, sizeof(ServerNameLength))
120 Вызывает Payload.Append((uint8*) UTF8ServerName.Get(), UTF8ServerName.Length())
121 Вызывает Payload.Append((uint8*) &ControlPort, sizeof(ControlPort))
123 Объявляет — FDiscoveryResponse::FServerId ServerIdStatic;
124 Вызывает FMemory::Memcpy(ServerIdStatic.GetData(), ServerId.GetData(), ServerId.Num())
126 Объявляет — FDiscoveryResponse Response(MoveTemp(ServerIdStatic), ServerName, ControlPort);
129 Объявляет — TProtocolResult<FDiscoveryPacket> PacketResult = FDiscoveryResponse::Serialize(Response);
130 Вызывает TestTrue(TEXT("Packet Serialize"), PacketResult.HasValue())
132 Объявляет — FDiscoveryPacket DiscoveryPacket = PacketResult.StealValue();
133 Вызывает TestEqual(TEXT("Message Type"), DiscoveryPacket.GetMessageType(), MessageType)
134 Вызывает TestEqual(TEXT("Payload"), DiscoveryPacket.GetPayload(), Payload)
136 Возвращает true
```

<a id="sym-857337"></a>

## UE::CaptureManager::TExportHeaderDeserializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportHeaderDeserializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportHeader.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportHeaderDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 15–39

```
18 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
19 Объявляет — const uint16 Version = 1;
20 Объявляет — const uint32 TransactionId = 11223344;
22 Объявляет — TArray<uint8> Data;
23 Вызывает Data.Append(Header)
24 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
25 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
27 Объявляет — FDataProvider DataProvider(MoveTemp(Data));
30 Объявляет — TProtocolResult<FExportHeader> ExportHeaderResult = FExportHeader::Deserialize(DataProvider);
31 Вызывает TestTrue(TEXT("Header Deserialize"), ExportHeaderResult.HasValue())
33 Объявляет — FExportHeader ExportHeader = ExportHeaderResult.StealValue();
35 Вызывает TestEqual(TEXT("Header Deserialize"), ExportHeader.GetVersion(), Version)
36 Вызывает TestEqual(TEXT("Header Deserialize"), ExportHeader.GetTransactionId(), TransactionId)
38 Возвращает true
```

<a id="sym-857338"></a>

## UE::CaptureManager::TExportHeaderDeserializeOneTestInvalidHeader::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 42 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportHeaderDeserializeOneTestInvalidHeader,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportHeader.DeserializeOne.InvalidHeader",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportHeaderDeserializeOneTestInvalidHeader::RunTest(const FString & InParameters)
```

AST · строки 42–61

```
45 Объявляет — const TArray<uint8> Header = { 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', 'A', '\0' };
46 Объявляет — const uint16 Version = 1;
47 Объявляет — const uint32 TransactionId = 11223344;
49 Объявляет — TArray<uint8> Data;
50 Вызывает Data.Append(Header)
51 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
52 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
54 Объявляет — FDataProvider DataProvider(MoveTemp(Data));
57 Объявляет — TProtocolResult<FExportHeader> ExportHeaderResult = FExportHeader::Deserialize(DataProvider);
58 Вызывает TestTrue(TEXT("Header Deserialize"), ExportHeaderResult.HasError())
60 Возвращает true
```

<a id="sym-857339"></a>

## UE::CaptureManager::TExportHeaderDeserializeOneTestInvalidSize::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 64 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportHeaderDeserializeOneTestInvalidSize,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportHeader.DeserializeOne.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportHeaderDeserializeOneTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 64–80

```
67 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
69 Объявляет — TArray<uint8> Data;
70 Вызывает Data.Reserve(Header.Num())
71 Вызывает Data.Append(Header)
73 Объявляет — FDataProvider DataProvider(MoveTemp(Data));
76 Объявляет — TProtocolResult<FExportHeader> ExportHeaderResult = FExportHeader::Deserialize(DataProvider);
77 Вызывает TestTrue(TEXT("Header Deserialize"), ExportHeaderResult.HasError())
79 Возвращает true
```

<a id="sym-857340"></a>

## UE::CaptureManager::TExportHeaderSerializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 83 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportHeaderSerializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportHeader.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportHeaderSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 83–105

```
86 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
87 Объявляет — const uint16 Version = 1;
88 Объявляет — const uint32 TransactionId = 11223344;
90 Объявляет — TArray<uint8> Data;
91 Вызывает Data.Append(Header)
92 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
93 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
95 Объявляет — FDataSender DataSender;
98 Объявляет — FExportHeader ExportHeader(Version, TransactionId);
99 Объявляет — TProtocolResult<void> ExportHeaderResult = FExportHeader::Serialize(ExportHeader, DataSender);
100 Вызывает TestTrue(TEXT("Header Serialize"), ExportHeaderResult.HasValue())
102 Вызывает TestEqual(TEXT("Header Serialize"), DataSender.GetData(), Data)
104 Возвращает true
```

<a id="sym-857341"></a>

## UE::CaptureManager::TExportHeaderSerializeOneTestError::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportHeader.cpp, строка 108 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportHeaderSerializeOneTestError,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportHeader.SerializeOne.Error",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportHeaderSerializeOneTestError::RunTest(const FString & InParameters)
```

AST · строки 108–128

```
111 Объявляет — const TArray<uint8> Header = { 'C', 'P', 'S', 'E', 'X', 'P', 'O', 'R', 'T', '\0' };
112 Объявляет — const uint16 Version = 1;
113 Объявляет — const uint32 TransactionId = 11223344;
115 Объявляет — TArray<uint8> Data;
116 Вызывает Data.Append(Header)
117 Вызывает Data.Append(reinterpret_cast<const uint8*>(&Version), sizeof(Version))
118 Вызывает Data.Append(reinterpret_cast<const uint8*>(&TransactionId), sizeof(TransactionId))
120 Объявляет — FFailedDataSender DataSender;
123 Объявляет — FExportHeader ExportHeader(Version, TransactionId);
124 Объявляет — TProtocolResult<void> ExportHeaderResult = FExportHeader::Serialize(ExportHeader, DataSender);
125 Вызывает TestTrue(TEXT("Header Serialize"), ExportHeaderResult.HasError())
127 Возвращает true
```

<a id="sym-857342"></a>

## UE::CaptureManager::TExportRequestDeserializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 15 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportRequestDeserializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportRequest.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportRequestDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 15–45

```
18 Объявляет — const FString TakeName = TEXT("TakeName");
19 Объявляет — const FString FileName = TEXT("FileName");
20 Объявляет — const uint16 TakeNameLen = TakeName.Len();
21 Объявляет — const uint16 FileNameLen = FileName.Len();
23 Объявляет — const uint64 Offset = 0;
25 Объявляет — TArray<uint8> Packet;
26 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
27 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*TakeName)), TakeName.Len())
28 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
29 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*FileName)), FileName.Len())
30 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
32 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
35 Объявляет — TProtocolResult<FExportRequest> ExportRequestResult = FExportRequest::Deserialize(DataProvider);
36 Вызывает TestTrue(TEXT("Request Deserialize"), ExportRequestResult.HasValue())
38 Объявляет — FExportRequest ExportRequest = ExportRequestResult.StealValue();
40 Вызывает TestEqual(TEXT("Request Deserialize"), ExportRequest.GetTakeName(), TakeName)
41 Вызывает TestEqual(TEXT("Request Deserialize"), ExportRequest.GetFileName(), FileName)
42 Вызывает TestEqual(TEXT("Request Deserialize"), ExportRequest.GetOffset(), Offset)
44 Возвращает true
```

<a id="sym-857343"></a>

## UE::CaptureManager::TExportRequestDeserializeOneTestInvalidSize::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 48 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportRequestDeserializeOneTestInvalidSize,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportRequest.DeserializeOne.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportRequestDeserializeOneTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 48–60

```
51 Объявляет — TArray<uint8> Packet;
53 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
56 Объявляет — TProtocolResult<FExportRequest> ExportRequestResult = FExportRequest::Deserialize(DataProvider);
57 Вызывает TestTrue(TEXT("Request Deserialize"), ExportRequestResult.HasError())
59 Возвращает true
```

<a id="sym-857344"></a>

## UE::CaptureManager::TExportRequestSerializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 63 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportRequestSerializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportRequest.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportRequestSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 63–91

```
66 Объявляет — const FString TakeName = TEXT("TakeName");
67 Объявляет — const FString FileName = TEXT("FileName");
68 Объявляет — const uint16 TakeNameLen = TakeName.Len();
69 Объявляет — const uint16 FileNameLen = FileName.Len();
71 Объявляет — const uint64 Offset = 0;
73 Объявляет — TArray<uint8> Packet;
74 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
75 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*TakeName)), TakeName.Len())
76 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
77 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*FileName)), FileName.Len())
78 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
80 Объявляет — FDataSender DataSender;
82 Объявляет — FExportRequest Request(TakeName, FileName, Offset);
85 Объявляет — TProtocolResult<void> ExportRequestResult = FExportRequest::Serialize(Request, DataSender);
86 Вызывает TestTrue(TEXT("Request Serialize"), ExportRequestResult.HasValue())
88 Вызывает TestEqual(TEXT("Request Serialize"), DataSender.GetData(), Packet)
90 Возвращает true
```

<a id="sym-857345"></a>

## UE::CaptureManager::TExportRequestSerializeOneTestError::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportRequest.cpp, строка 94 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportRequestSerializeOneTestError,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportRequest.SerializeOne.Error",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportRequestSerializeOneTestError::RunTest(const FString & InParameters)
```

AST · строки 94–120

```
97 Объявляет — const FString TakeName = TEXT("TakeName");
98 Объявляет — const FString FileName = TEXT("FileName");
99 Объявляет — const uint16 TakeNameLen = TakeName.Len();
100 Объявляет — const uint16 FileNameLen = FileName.Len();
102 Объявляет — const uint64 Offset = 0;
104 Объявляет — TArray<uint8> Packet;
105 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&TakeNameLen), sizeof(TakeNameLen))
106 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*TakeName)), TakeName.Len())
107 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&FileNameLen), sizeof(FileNameLen))
108 Вызывает Packet.Append(reinterpret_cast<const uint8*>(TCHAR_TO_UTF8(*FileName)), FileName.Len())
109 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Offset), sizeof(Offset))
111 Объявляет — FFailedDataSender DataSender;
113 Объявляет — FExportRequest Request(TakeName, FileName, Offset);
116 Объявляет — TProtocolResult<void> ExportRequestResult = FExportRequest::Serialize(Request, DataSender);
117 Вызывает TestTrue(TEXT("Request Serialize"), ExportRequestResult.HasError())
119 Возвращает true
```

<a id="sym-857346"></a>

## UE::CaptureManager::CreateHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 14 · function

```
TStaticArray<uint8,16> UE::CaptureManager::CreateHash()
```

AST · строки 14–23

```
16 Объявляет — TStaticArray<uint8, 16> StaticArray(0);
17 Цикл — for (int32 Index = 0; Index < StaticArray.Num(); ++Index)
19   Записывает в StaticArray[Index] значение Index
22 Возвращает StaticArray
```

<a id="sym-857347"></a>

## UE::CaptureManager::TExportResponseDeserializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 26 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportResponseDeserializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportResponse.DeserializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportResponseDeserializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 26–48

```
29 Объявляет — const FExportResponse::EStatus Status = FExportResponse::EStatus::Success;
30 Объявляет — const uint64 Length = 50;
32 Объявляет — TArray<uint8> Packet;
33 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Status), sizeof(Status))
34 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
36 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
39 Объявляет — TProtocolResult<FExportResponse> ExportResponseResult = FExportResponse::Deserialize(DataProvider);
40 Вызывает TestTrue(TEXT("Response Deserialize"), ExportResponseResult.HasValue())
42 Объявляет — FExportResponse ExportResponse = ExportResponseResult.StealValue();
44 Вызывает TestEqual(TEXT("Response Deserialize"), ExportResponse.GetStatus(), Status)
45 Вызывает TestEqual(TEXT("Response Deserialize"), ExportResponse.GetLength(), Length)
47 Возвращает true
```

<a id="sym-857348"></a>

## UE::CaptureManager::TExportResponseDeserializeOneTestInvalidSize::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 51 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportResponseDeserializeOneTestInvalidSize,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportResponse.DeserializeOne.InvalidSize",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportResponseDeserializeOneTestInvalidSize::RunTest(const FString & InParameters)
```

AST · строки 51–63

```
54 Объявляет — TArray<uint8> Packet;
56 Объявляет — FDataProvider DataProvider(MoveTemp(Packet));
59 Объявляет — TProtocolResult<FExportResponse> ExportResponseResult = FExportResponse::Deserialize(DataProvider);
60 Вызывает TestTrue(TEXT("Response Deserialize"), ExportResponseResult.HasError())
62 Возвращает true
```

<a id="sym-857349"></a>

## UE::CaptureManager::TExportResponseSerializeOneTest::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 66 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportResponseSerializeOneTest,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportResponse.SerializeOne.Success",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportResponseSerializeOneTest::RunTest(const FString & InParameters)
```

AST · строки 66–87

```
69 Объявляет — const FExportResponse::EStatus Status = FExportResponse::EStatus::Success;
70 Объявляет — const uint64 Length = 50;
72 Объявляет — TArray<uint8> Packet;
73 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Status), sizeof(Status))
74 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
76 Объявляет — FDataSender DataSender;
78 Объявляет — FExportResponse Response(Status, Length);
81 Объявляет — TProtocolResult<void> ExportResponseResult = FExportResponse::Serialize(Response, DataSender);
82 Вызывает TestTrue(TEXT("Response Serialize"), ExportResponseResult.HasValue())
84 Вызывает TestEqual(TEXT("Response Serialize"), DataSender.GetData(), Packet)
86 Возвращает true
```

<a id="sym-857350"></a>

## UE::CaptureManager::TExportResponseSerializeOneTestError::RunTest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Export/TestExportResponse.cpp, строка 90 · function

```
IMPLEMENT_SIMPLE_AUTOMATION_TEST (TExportResponseSerializeOneTestError,"MetaHuman.Capture.CaptureProtocolStack.Export.ExportResponse.SerializeOne.Error",EAutomationTestFlags_ApplicationContextMask|EAutomationTestFlags::SmokeFilter)bool UE::CaptureManager::TExportResponseSerializeOneTestError::RunTest(const FString & InParameters)
```

AST · строки 90–109

```
93 Объявляет — const FExportResponse::EStatus Status = FExportResponse::EStatus::Success;
94 Объявляет — const uint64 Length = 50;
96 Объявляет — TArray<uint8> Packet;
97 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Status), sizeof(Status))
98 Вызывает Packet.Append(reinterpret_cast<const uint8*>(&Length), sizeof(Length))
100 Объявляет — FFailedDataSender DataSender;
102 Объявляет — FExportResponse Response(Status, Length);
105 Объявляет — TProtocolResult<void> ExportResponseResult = FExportResponse::Serialize(Response, DataSender);
106 Вызывает TestTrue(TEXT("Response Serialize"), ExportResponseResult.HasError())
108 Возвращает true
```

<a id="sym-857351"></a>

## UE::CaptureManager::FDataProvider::FDataProvider

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Utility.h, строка 14 · function

```
UE::CaptureManager::FDataProvider::FDataProvider(TArray<uint8> InData)
```

AST · строки 14–17

```
15 Инициализирует — : Data(MoveTemp(InData))
16 Пустое тело функции.
```

<a id="sym-857352"></a>

## UE::CaptureManager::FDataProvider::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Utility.h, строка 19 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FDataProvider::ReceiveMessage(const uint64 InSize,const uint32 InMaxWaitTimeMs=DefaultWaitTimeoutMs)
```

AST · строки 19–31

```
21 Если (InSize > Data.Num())
23   Возвращает FCaptureProtocolError(TEXT("Failed to receive data"))
26 Объявляет — TArray<uint8> DataToBeReturned(Data.GetData(), InSize);
28 Вызывает Data.RemoveAt(0, InSize)
30 Возвращает DataToBeReturned
```

<a id="sym-857353"></a>

## UE::CaptureManager::FDataSender::FDataSender

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Utility.h, строка 42 · function

```
UE::CaptureManager::FDataSender::FDataSender()
```

AST · строки 42–44

```
43 Пустое тело функции.
```

<a id="sym-857354"></a>

## UE::CaptureManager::FDataSender::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Utility.h, строка 46 · function

```
TProtocolResult<void> UE::CaptureManager::FDataSender::SendMessage(const TArray<uint8> & InPayload)
```

AST · строки 46–51

```
48 Вызывает Data.Append(InPayload.GetData(), InPayload.Num())
50 Возвращает ResultOk
```

<a id="sym-857355"></a>

## UE::CaptureManager::FDataSender::GetData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Utility.h, строка 53 · function

```
const TArray<uint8> & UE::CaptureManager::FDataSender::GetData() const
```

Границы Ctags · строки 53–56

```
55 Возвращает Data
```

<a id="sym-857356"></a>

## UE::CaptureManager::FFailedDataSender::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Private/Tests/Utility.h, строка 67 · function

```
TProtocolResult<void> UE::CaptureManager::FFailedDataSender::SendMessage(const TArray<uint8> & InPayload)
```

AST · строки 67–70

```
69 Возвращает FCaptureProtocolError(TEXT("Failed to send the data"))
```

<a id="sym-857357"></a>

## UE::CaptureManager::FControlCommunication::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 23 · prototype

```
UE::CaptureManager::FControlCommunication::DECLARE_DELEGATE_OneParam(FOnPacketReceived,FControlPacket InPacket)
```

Явное объявление · строки 23–23

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnPacketReceived,FControlPacket InPacket). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-857358"></a>

## UE::CaptureManager::FControlCommunication::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 28 · prototype

```
TProtocolResult<void> UE::CaptureManager::FControlCommunication::Init()
```

[Разбор связанной реализации](symbols-0857.md#sym-856946)

<a id="sym-857359"></a>

## UE::CaptureManager::FControlCommunication::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 29 · prototype

```
TProtocolResult<void> UE::CaptureManager::FControlCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

[Разбор связанной реализации](symbols-0857.md#sym-856947)

<a id="sym-857360"></a>

## UE::CaptureManager::FControlCommunication::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 30 · prototype

```
void UE::CaptureManager::FControlCommunication::Stop()
```

[Разбор связанной реализации](symbols-0857.md#sym-856948)

<a id="sym-857361"></a>

## UE::CaptureManager::FControlCommunication::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 32 · prototype

```
bool UE::CaptureManager::FControlCommunication::IsRunning() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856950)

<a id="sym-857362"></a>

## UE::CaptureManager::FControlCommunication::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 34 · prototype

```
void UE::CaptureManager::FControlCommunication::SendMessage(FControlPacket InMessage)
```

[Разбор связанной реализации](symbols-0857.md#sym-856951)

<a id="sym-857363"></a>

## UE::CaptureManager::FControlCommunication::SetReceiveHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 36 · prototype

```
void UE::CaptureManager::FControlCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

[Разбор связанной реализации](symbols-0857.md#sym-856952)

<a id="sym-857364"></a>

## UE::CaptureManager::FControlCommunication::SetCommunicationStoppedHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 37 · prototype

```
void UE::CaptureManager::FControlCommunication::SetCommunicationStoppedHandler(FCommunicationStoppedHandler InConnectionStateHandler)
```

[Разбор связанной реализации](symbols-0857.md#sym-856953)

<a id="sym-857365"></a>

## UE::CaptureManager::FControlCommunication::FCommunicationRunnable::FCommunicationRunnable

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 45 · prototype

```
UE::CaptureManager::FControlCommunication::FCommunicationRunnable::FCommunicationRunnable(FControlCommunication & InCommunication)
```

[Разбор связанной реализации](symbols-0857.md#sym-856960)

<a id="sym-857366"></a>

## UE::CaptureManager::FControlCommunication::FCommunicationRunnable::~FCommunicationRunnable

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 46 · prototype

```
UE::CaptureManager::FControlCommunication::FCommunicationRunnable::~FCommunicationRunnable()
```

[Разбор связанной реализации](symbols-0857.md#sym-856961)

<a id="sym-857367"></a>

## UE::CaptureManager::FControlCommunication::FCommunicationRunnable::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 48 · prototype

```
uint32 UE::CaptureManager::FControlCommunication::FCommunicationRunnable::Run()
```

[Разбор связанной реализации](symbols-0857.md#sym-856962)

<a id="sym-857368"></a>

## UE::CaptureManager::FControlCommunication::FCommunicationRunnable::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 49 · prototype

```
void UE::CaptureManager::FControlCommunication::FCommunicationRunnable::Stop()
```

[Разбор связанной реализации](symbols-0857.md#sym-856963)

<a id="sym-857369"></a>

## UE::CaptureManager::FControlCommunication::FCommunicationRunnable::Join

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 51 · prototype

```
void UE::CaptureManager::FControlCommunication::FCommunicationRunnable::Join()
```

[Разбор связанной реализации](symbols-0857.md#sym-856964)

<a id="sym-857370"></a>

## UE::CaptureManager::FControlCommunication::FCommunicationRunnable::HandleError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 55 · prototype

```
void UE::CaptureManager::FControlCommunication::FCommunicationRunnable::HandleError(const FCaptureProtocolError & Error)
```

[Разбор связанной реализации](symbols-0857.md#sym-856965)

<a id="sym-857371"></a>

## UE::CaptureManager::FControlCommunication::RunnableHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 63 · prototype

```
void UE::CaptureManager::FControlCommunication::RunnableHandler(TSharedPtr<FRunnable> InRunnable)
```

[Разбор связанной реализации](symbols-0857.md#sym-856954)

<a id="sym-857372"></a>

## UE::CaptureManager::FControlCommunication::CommunicationRunnableStopped

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 64 · prototype

```
void UE::CaptureManager::FControlCommunication::CommunicationRunnableStopped()
```

[Разбор связанной реализации](symbols-0857.md#sym-856949)

<a id="sym-857373"></a>

## UE::CaptureManager::FControlCommunication::SendNextPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 66 · prototype

```
void UE::CaptureManager::FControlCommunication::SendNextPacket()
```

[Разбор связанной реализации](symbols-0857.md#sym-856955)

<a id="sym-857374"></a>

## UE::CaptureManager::FControlCommunication::SendPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 67 · prototype

```
void UE::CaptureManager::FControlCommunication::SendPacket(FControlPacket InPacket)
```

[Разбор связанной реализации](symbols-0857.md#sym-856956)

<a id="sym-857375"></a>

## UE::CaptureManager::FControlCommunication::ReceiveNextPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 68 · prototype

```
void UE::CaptureManager::FControlCommunication::ReceiveNextPacket()
```

[Разбор связанной реализации](symbols-0857.md#sym-856957)

<a id="sym-857376"></a>

## UE::CaptureManager::FControlCommunication::ReceiveControlHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 70 · prototype

```
TProtocolResult<FControlPacketHeader> UE::CaptureManager::FControlCommunication::ReceiveControlHeader()
```

[Разбор связанной реализации](symbols-0857.md#sym-856958)

<a id="sym-857377"></a>

## UE::CaptureManager::FControlCommunication::ReceiveControlPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlCommunication.h, строка 71 · prototype

```
TProtocolResult<void> UE::CaptureManager::FControlCommunication::ReceiveControlPacket(const FControlPacketHeader & InHeader)
```

[Разбор связанной реализации](symbols-0857.md#sym-856959)

<a id="sym-857378"></a>

## UE::CaptureManager::FControlPacketHeader::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 22 · prototype

```
TProtocolResult<FControlPacketHeader> UE::CaptureManager::FControlPacketHeader::Deserialize(ITcpSocketReader & InReader,uint32 InTimeoutForControlHeader=ITcpSocketReader::DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0857.md#sym-856966)

<a id="sym-857379"></a>

## UE::CaptureManager::FControlPacketHeader::GetHeaderSize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 24 · prototype

```
uint32 UE::CaptureManager::FControlPacketHeader::GetHeaderSize()
```

[Разбор связанной реализации](symbols-0857.md#sym-856967)

<a id="sym-857380"></a>

## UE::CaptureManager::FControlPacketHeader::FControlPacketHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 26 · prototype

```
UE::CaptureManager::FControlPacketHeader::FControlPacketHeader()
```

[Разбор связанной реализации](symbols-0857.md#sym-856968)

<a id="sym-857381"></a>

## UE::CaptureManager::FControlPacketHeader::FControlPacketHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 27 · prototype

```
UE::CaptureManager::FControlPacketHeader::FControlPacketHeader(uint16 InVersion,uint32 InPayloadSize)
```

[Разбор связанной реализации](symbols-0857.md#sym-856969)

<a id="sym-857382"></a>

## UE::CaptureManager::FControlPacketHeader::GetVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 29 · prototype

```
uint16 UE::CaptureManager::FControlPacketHeader::GetVersion() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856970)

<a id="sym-857383"></a>

## UE::CaptureManager::FControlPacketHeader::GetPayloadSize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 30 · prototype

```
uint32 UE::CaptureManager::FControlPacketHeader::GetPayloadSize() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856971)

<a id="sym-857384"></a>

## UE::CaptureManager::FControlPacket::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 42 · prototype

```
TProtocolResult<FControlPacket> UE::CaptureManager::FControlPacket::Deserialize(const FControlPacketHeader & InPacketHeader,ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0857.md#sym-856972)

<a id="sym-857385"></a>

## UE::CaptureManager::FControlPacket::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 43 · prototype

```
TProtocolResult<void> UE::CaptureManager::FControlPacket::Serialize(const FControlPacket & InMessage,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0857.md#sym-856973)

<a id="sym-857386"></a>

## UE::CaptureManager::FControlPacket::FControlPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 45 · prototype

```
UE::CaptureManager::FControlPacket::FControlPacket()
```

[Разбор связанной реализации](symbols-0857.md#sym-856974)

<a id="sym-857387"></a>

## UE::CaptureManager::FControlPacket::FControlPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 46 · prototype

```
UE::CaptureManager::FControlPacket::FControlPacket(uint16 InVersion,TArray<uint8> InPayload)
```

[Разбор связанной реализации](symbols-0857.md#sym-856975)

<a id="sym-857388"></a>

## UE::CaptureManager::FControlPacket::FControlPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 48 · prototype

```
UE::CaptureManager::FControlPacket::FControlPacket(const FControlPacket & InOther)
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857389"></a>

## UE::CaptureManager::FControlPacket::FControlPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 49 · prototype

```
UE::CaptureManager::FControlPacket::FControlPacket(FControlPacket && InOther)
```

Явное объявление · строки 49–49

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857390"></a>

## UE::CaptureManager::FControlPacket::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 51 · prototype

```
FControlPacket & UE::CaptureManager::FControlPacket::operator =(const FControlPacket & InOther)
```

Явное объявление · строки 51–51

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857391"></a>

## UE::CaptureManager::FControlPacket::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 52 · prototype

```
FControlPacket & UE::CaptureManager::FControlPacket::operator =(FControlPacket && InOther)
```

Явное объявление · строки 52–52

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857392"></a>

## UE::CaptureManager::FControlPacket::GetVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 54 · prototype

```
uint16 UE::CaptureManager::FControlPacket::GetVersion() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856976)

<a id="sym-857393"></a>

## UE::CaptureManager::FControlPacket::GetPayload

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 55 · prototype

```
const TArray<uint8> & UE::CaptureManager::FControlPacket::GetPayload() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856977)

<a id="sym-857394"></a>

## UE::CaptureManager::FControlPacket::GetPayloadSize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Communication/ControlPacket.h, строка 56 · prototype

```
uint32 UE::CaptureManager::FControlPacket::GetPayloadSize() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856978)

<a id="sym-857395"></a>

## UE::CaptureManager::FKeepAliveCounter::FKeepAliveCounter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 32 · prototype

```
UE::CaptureManager::FKeepAliveCounter::FKeepAliveCounter()
```

Реализация для этой записи пока не установлена.

<a id="sym-857396"></a>

## UE::CaptureManager::FKeepAliveCounter::Increment

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 34 · prototype

```
void UE::CaptureManager::FKeepAliveCounter::Increment()
```

[Разбор связанной реализации](symbols-0857.md#sym-856980)

<a id="sym-857397"></a>

## UE::CaptureManager::FKeepAliveCounter::Reset

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 35 · prototype

```
void UE::CaptureManager::FKeepAliveCounter::Reset()
```

[Разбор связанной реализации](symbols-0857.md#sym-856981)

<a id="sym-857398"></a>

## UE::CaptureManager::FKeepAliveCounter::HasReached

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 36 · prototype

```
bool UE::CaptureManager::FKeepAliveCounter::HasReached(uint16 InBound)
```

[Разбор связанной реализации](symbols-0857.md#sym-856982)

<a id="sym-857399"></a>

## UE::CaptureManager::FControlMessenger::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 50 · prototype

```
UE::CaptureManager::FControlMessenger::DECLARE_DELEGATE_OneParam(FOnDisconnect,const FString & InCause)
```

Явное объявление · строки 50–50

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnDisconnect,const FString & InCause). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-857400"></a>

## UE::CaptureManager::FControlMessenger::FControlMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 56 · prototype

```
UE_API UE::CaptureManager::FControlMessenger::FControlMessenger()
```

[Разбор связанной реализации](symbols-0857.md#sym-856983)

<a id="sym-857401"></a>

## UE::CaptureManager::FControlMessenger::~FControlMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 57 · prototype

```
UE_API UE::CaptureManager::FControlMessenger::~FControlMessenger()
```

[Разбор связанной реализации](symbols-0857.md#sym-856984)

<a id="sym-857402"></a>

## UE::CaptureManager::FControlMessenger::RegisterUpdateHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 59 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::RegisterUpdateHandler(FString InAddressPath,FControlUpdate::FOnUpdateMessage InUpdateHandler)
```

[Разбор связанной реализации](symbols-0857.md#sym-856985)

<a id="sym-857403"></a>

## UE::CaptureManager::FControlMessenger::RegisterDisconnectHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 60 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::RegisterDisconnectHandler(FOnDisconnect InOnDisconnectHandler)
```

[Разбор связанной реализации](symbols-0857.md#sym-856986)

<a id="sym-857404"></a>

## UE::CaptureManager::FControlMessenger::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 62 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FControlMessenger::Start(const FString & InServerIp,const uint16 InServerPort)
```

[Разбор связанной реализации](symbols-0857.md#sym-856987)

<a id="sym-857405"></a>

## UE::CaptureManager::FControlMessenger::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 63 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::Stop()
```

[Разбор связанной реализации](symbols-0857.md#sym-856988)

<a id="sym-857406"></a>

## UE::CaptureManager::FControlMessenger::StartSession

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 65 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FControlMessenger::StartSession()
```

[Разбор связанной реализации](symbols-0857.md#sym-856989)

<a id="sym-857407"></a>

## UE::CaptureManager::FControlMessenger::GetServerInformation

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 66 · prototype

```
UE_API TProtocolResult<FGetServerInformationResponse> UE::CaptureManager::FControlMessenger::GetServerInformation()
```

[Разбор связанной реализации](symbols-0857.md#sym-856990)

<a id="sym-857408"></a>

## UE::CaptureManager::FControlMessenger::GetTakeList

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 67 · prototype

```
UE_API TProtocolResult<FGetTakeListResponse> UE::CaptureManager::FControlMessenger::GetTakeList()
```

[Разбор связанной реализации](symbols-0857.md#sym-856991)

<a id="sym-857409"></a>

## UE::CaptureManager::FControlMessenger::SendRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 70 · function

```
TProtocolResult<typename RequestType::ResponseType> UE::CaptureManager::FControlMessenger::SendRequest(RequestType InRequest)
```

AST · строки 70–150

```
72 Объявляет — FControlMessage Message(InRequest.GetAddressPath(), FControlMessage::EType::Request, InRequest.GetBody());
74 Объявляет — uint32 TransactionId = GenerateTransactionId();
77 Объявляет — FScopeLock SessionLock(&SessionIdMutex);
78 Вызывает Message.SetSessionId(SessionId)
81 Вызывает Message.SetTransactionId(TransactionId)
82 Вызывает Message.SetTimestamp(GetTimestamp())
84 Объявляет — TProtocolResult<FControlPacket> SerializeResult = FControlMessage::Serialize(Message);
86 Если (SerializeResult.HasError())
88   Возвращает FCaptureProtocolError(TEXT("Failed to serialize a request."))
91 Объявляет — TPromise<TProtocolResult<FControlMessage>> Promise;
92 Объявляет — TFuture<TProtocolResult<FControlMessage>> Future = Promise.GetFuture();
95 Объявляет — FScopeLock Lock(&RequestsMutex);
96 Вызывает RequestContexts.Emplace(TransactionId, MakeUnique<FRequestContext>(MoveTemp(Message), MoveTemp(Promise)))
99 Вызывает SendPacket(SerializeResult.StealValue())
101 Если (!Future.WaitFor(FTimespan::FromSeconds(ResponseWaitTime)))
103   Объявляет — FScopeLock Lock(&RequestsMutex);
104   Если (TUniquePtr<FRequestContext>* Found = RequestContexts.Find(TransactionId))
107     Если (!Future.IsReady())
109       Вызывает (*Found)->Promise.SetValue(FCaptureProtocolError("Broken promise"))
111     Вызывает RequestContexts.Remove(TransactionId)
114   Возвращает FCaptureProtocolError(TEXT("Server failed to respond within 3 seconds."))
118 Объявляет — FScopeLock Lock(&RequestsMutex);
119 Вызывает RequestContexts.Remove(TransactionId)
122 Объявляет — const TProtocolResult<FControlMessage>& FutureResult = Future.Get();
123 Вызывает check(FutureResult.HasValue())
125 Объявляет — const FControlMessage& ResponseMessage = FutureResult.GetValue();
128 Объявляет — FScopeLock SessionLock(&SessionIdMutex);
129 Если (ResponseMessage.GetSessionId() != SessionId)
131   Возвращает FCaptureProtocolError(TEXT("Invalid session ID arrived"))
135 Если (!ResponseMessage.GetErrorName().IsEmpty())
137   Возвращает FCaptureProtocolError(FString::Format(TEXT("Server responded with error: {0} : {1}"), { ResponseMessage.GetErrorName(), ResponseMessage.GetErrorDescription() }))
140 Объявляет — typename RequestType::ResponseType Response;
141 Вызывает Response.SetAddressPath(InRequest.GetAddressPath())
143 Объявляет — TProtocolResult<void> ParseResult = Response.Parse(ResponseMessage.GetBody());
144 Если (ParseResult.HasError())
146   Возвращает FCaptureProtocolError(TEXT("Failed to parse the response: ") + ParseResult.StealError().GetMessage())
149 Возвращает Response
```

<a id="sym-857410"></a>

## UE::CaptureManager::FControlMessenger::SendAsyncRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 153 · function

```
void UE::CaptureManager::FControlMessenger::SendAsyncRequest(RequestType InRequest,FOnControlResponse<RequestType> InOnResponse)
```

AST с фрагментами · строки 153–161

```
155 Фрагмент с неоднозначным синтаксисом — AsyncRequestRunner.Add(FAsyncRequestDelegate::CreateLambda([this, Request(MoveTemp(InRequest)), OnResponse(MoveTemp(InOnResponse))]() mutable
157 Объявляет — TProtocolResult<typename RequestType::ResponseType> Result = SendRequest(MoveTemp(Request));
159 Вызывает OnResponse.ExecuteIfBound(MoveTemp(Result))
160 Фрагмент с неоднозначным синтаксисом — ))
160 Операция — ;
```

<a id="sym-857411"></a>

## UE::CaptureManager::FControlMessenger::SendAsyncRequest::__anon827566210102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 156 · function

```
UE::CaptureManager::FControlMessenger::SendAsyncRequest::__anon827566210102()
```

Тело лямбды · строки 156–160

```
157 Объявляет — TProtocolResult<typename RequestType::ResponseType> Result = SendRequest(MoveTemp(Request));
159 Вызывает OnResponse.ExecuteIfBound(MoveTemp(Result))
```

<a id="sym-857412"></a>

## UE::CaptureManager::FControlMessenger::FRequestContext::FRequestContext

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 168 · function

```
UE::CaptureManager::FControlMessenger::FRequestContext::FRequestContext(FControlMessage InRequest,TPromise<TProtocolResult<FControlMessage>> InPromise)
```

AST · строки 168–172

```
169 Инициализирует — : Request(MoveTemp(InRequest)) , Promise(MoveTemp(InPromise))
171 Пустое тело функции.
```

<a id="sym-857413"></a>

## UE::CaptureManager::FControlMessenger::SendPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 179 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::SendPacket(FControlPacket InPacket)
```

[Разбор связанной реализации](symbols-0857.md#sym-856992)

<a id="sym-857414"></a>

## UE::CaptureManager::FControlMessenger::KeepAlive

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 180 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::KeepAlive()
```

[Разбор связанной реализации](symbols-0857.md#sym-856993)

<a id="sym-857415"></a>

## UE::CaptureManager::FControlMessenger::MessageHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 181 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::MessageHandler(FControlPacket InPacket)
```

[Разбор связанной реализации](symbols-0857.md#sym-856995)

<a id="sym-857416"></a>

## UE::CaptureManager::FControlMessenger::CommunicationStoppedHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 182 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::CommunicationStoppedHandler()
```

[Разбор связанной реализации](symbols-0857.md#sym-856996)

<a id="sym-857417"></a>

## UE::CaptureManager::FControlMessenger::GenerateTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 184 · prototype

```
UE_API uint32 UE::CaptureManager::FControlMessenger::GenerateTransactionId() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856997)

<a id="sym-857418"></a>

## UE::CaptureManager::FControlMessenger::GetTimestamp

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 185 · prototype

```
UE_API uint64 UE::CaptureManager::FControlMessenger::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0857.md#sym-856998)

<a id="sym-857419"></a>

## UE::CaptureManager::FControlMessenger::StartKeepAliveTimer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 187 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::StartKeepAliveTimer()
```

[Разбор связанной реализации](symbols-0857.md#sym-856999)

<a id="sym-857420"></a>

## UE::CaptureManager::FControlMessenger::StopKeepAliveTimer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 188 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::StopKeepAliveTimer()
```

[Разбор связанной реализации](symbols-0857.md#sym-857000)

<a id="sym-857421"></a>

## UE::CaptureManager::FControlMessenger::OnAsyncRequestProcess

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/ControlMessenger.h, строка 190 · prototype

```
UE_API void UE::CaptureManager::FControlMessenger::OnAsyncRequestProcess(FAsyncRequestDelegate InAsyncDelegate)
```

[Разбор связанной реализации](symbols-0858.md#sym-857001)

<a id="sym-857422"></a>

## UE::CaptureManager::FJsonUtility::CreateJsonFromUTF8Data

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 23 · prototype

```
UE_API bool UE::CaptureManager::FJsonUtility::CreateJsonFromUTF8Data(const TArray<uint8> & InData,TSharedPtr<FJsonObject> & OutObject)
```

[Разбор связанной реализации](symbols-0858.md#sym-857014)

<a id="sym-857423"></a>

## UE::CaptureManager::FJsonUtility::CreateUTF8DataFromJson

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 24 · prototype

```
UE_API bool UE::CaptureManager::FJsonUtility::CreateUTF8DataFromJson(TSharedPtr<FJsonObject> InObject,TArray<uint8> & OutData)
```

[Разбор связанной реализации](symbols-0858.md#sym-857015)

<a id="sym-857424"></a>

## UE::CaptureManager::FJsonUtility::ParseNumber

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 27 · function

```
TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseNumber(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,T & OutFieldValue)
```

AST · строки 27–35

```
29 Если (!InBody->TryGetNumberField(InFieldName, OutFieldValue))
31   Возвращает FCaptureProtocolError(TEXT("Failed to parse key: ") + InFieldName)
34 Возвращает ResultOk
```

<a id="sym-857425"></a>

## UE::CaptureManager::FJsonUtility::ParseString

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 36 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseString(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,FString & OutFieldValue)
```

[Разбор связанной реализации](symbols-0858.md#sym-857016)

<a id="sym-857426"></a>

## UE::CaptureManager::FJsonUtility::ParseBool

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 37 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseBool(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,bool & OutFieldValue)
```

[Разбор связанной реализации](symbols-0858.md#sym-857017)

<a id="sym-857427"></a>

## UE::CaptureManager::FJsonUtility::ParseObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 38 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseObject(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TSharedPtr<FJsonObject> * & OutFieldValue)
```

[Разбор связанной реализации](symbols-0858.md#sym-857018)

<a id="sym-857428"></a>

## UE::CaptureManager::FJsonUtility::ParseArray

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlJsonUtilities.h, строка 39 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FJsonUtility::ParseArray(const TSharedPtr<FJsonObject> & InBody,const FString & InFieldName,const TArray<TSharedPtr<FJsonValue>> * & OutFieldValue)
```

[Разбор связанной реализации](symbols-0858.md#sym-857019)

<a id="sym-857429"></a>

## UE::CaptureManager::FControlMessage::FControlMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 25 · prototype

```
UE_API UE::CaptureManager::FControlMessage::FControlMessage(FString InAddressPath,EType InType,TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857023)

<a id="sym-857430"></a>

## UE::CaptureManager::FControlMessage::FControlMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 27 · prototype

```
UE::CaptureManager::FControlMessage::FControlMessage(const FControlMessage & InOther)
```

Явное объявление · строки 27–27

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857431"></a>

## UE::CaptureManager::FControlMessage::FControlMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 28 · prototype

```
UE::CaptureManager::FControlMessage::FControlMessage(FControlMessage && InOther)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857432"></a>

## UE::CaptureManager::FControlMessage::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 30 · prototype

```
FControlMessage & UE::CaptureManager::FControlMessage::operator =(const FControlMessage & InOther)
```

Явное объявление · строки 30–30

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857433"></a>

## UE::CaptureManager::FControlMessage::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 31 · prototype

```
FControlMessage & UE::CaptureManager::FControlMessage::operator =(FControlMessage && InOther)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857434"></a>

## UE::CaptureManager::FControlMessage::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 33 · prototype

```
UE_API TProtocolResult<FControlMessage> UE::CaptureManager::FControlMessage::Deserialize(const FControlPacket & InPacket)
```

[Разбор связанной реализации](symbols-0858.md#sym-857020)

<a id="sym-857435"></a>

## UE::CaptureManager::FControlMessage::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 34 · prototype

```
UE_API TProtocolResult<FControlPacket> UE::CaptureManager::FControlMessage::Serialize(const FControlMessage & InMessage)
```

[Разбор связанной реализации](symbols-0858.md#sym-857021)

<a id="sym-857436"></a>

## UE::CaptureManager::FControlMessage::SetSessionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 36 · prototype

```
UE_API void UE::CaptureManager::FControlMessage::SetSessionId(FString InSessionId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857024)

<a id="sym-857437"></a>

## UE::CaptureManager::FControlMessage::SetTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 37 · prototype

```
UE_API void UE::CaptureManager::FControlMessage::SetTransactionId(uint32 InTrasactionId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857025)

<a id="sym-857438"></a>

## UE::CaptureManager::FControlMessage::SetTimestamp

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 38 · prototype

```
UE_API void UE::CaptureManager::FControlMessage::SetTimestamp(uint64 InTimestamp)
```

[Разбор связанной реализации](symbols-0858.md#sym-857026)

<a id="sym-857439"></a>

## UE::CaptureManager::FControlMessage::GetSessionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 40 · prototype

```
UE_API const FString & UE::CaptureManager::FControlMessage::GetSessionId() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857027)

<a id="sym-857440"></a>

## UE::CaptureManager::FControlMessage::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 41 · prototype

```
UE_API const FString & UE::CaptureManager::FControlMessage::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857028)

<a id="sym-857441"></a>

## UE::CaptureManager::FControlMessage::GetTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 42 · prototype

```
UE_API uint32 UE::CaptureManager::FControlMessage::GetTransactionId() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857029)

<a id="sym-857442"></a>

## UE::CaptureManager::FControlMessage::GetTimestamp

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 43 · prototype

```
UE_API uint64 UE::CaptureManager::FControlMessage::GetTimestamp() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857030)

<a id="sym-857443"></a>

## UE::CaptureManager::FControlMessage::GetType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 44 · prototype

```
UE_API EType UE::CaptureManager::FControlMessage::GetType() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857031)

<a id="sym-857444"></a>

## UE::CaptureManager::FControlMessage::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 45 · prototype

```
UE_API const TSharedPtr<FJsonObject> & UE::CaptureManager::FControlMessage::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857032)

<a id="sym-857445"></a>

## UE::CaptureManager::FControlMessage::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 46 · prototype

```
UE_API TSharedPtr<FJsonObject> & UE::CaptureManager::FControlMessage::GetBody()
```

[Разбор связанной реализации](symbols-0858.md#sym-857033)

<a id="sym-857446"></a>

## UE::CaptureManager::FControlMessage::GetErrorName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 48 · prototype

```
UE_API const FString & UE::CaptureManager::FControlMessage::GetErrorName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857034)

<a id="sym-857447"></a>

## UE::CaptureManager::FControlMessage::GetErrorDescription

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 49 · prototype

```
UE_API const FString & UE::CaptureManager::FControlMessage::GetErrorDescription() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857035)

<a id="sym-857448"></a>

## UE::CaptureManager::FControlMessage::FControlMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 59 · prototype

```
UE_API UE::CaptureManager::FControlMessage::FControlMessage(FString InSessionId,FString InAddressPath,uint32 InTransactionId,uint64 InTimestamp,EType InMessageType,TSharedPtr<FJsonObject> InBody,FErrorResponse InError)
```

[Разбор связанной реализации](symbols-0858.md#sym-857022)

<a id="sym-857449"></a>

## UE::CaptureManager::FControlMessage::DeserializeType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 67 · prototype

```
UE_API EType UE::CaptureManager::FControlMessage::DeserializeType(FString InMessageTypeStr)
```

[Разбор связанной реализации](symbols-0858.md#sym-857036)

<a id="sym-857450"></a>

## UE::CaptureManager::FControlMessage::SerializeType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlMessage.h, строка 68 · prototype

```
UE_API FString UE::CaptureManager::FControlMessage::SerializeType(EType InMessageType)
```

[Разбор связанной реализации](symbols-0858.md#sym-857037)

<a id="sym-857451"></a>

## UE::CaptureManager::FControlRequest::FControlRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 17 · prototype

```
UE_API UE::CaptureManager::FControlRequest::FControlRequest(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0858.md#sym-857038)

<a id="sym-857452"></a>

## UE::CaptureManager::FControlRequest::~FControlRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 18 · prototype

```
UE::CaptureManager::FControlRequest::~FControlRequest()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857453"></a>

## UE::CaptureManager::FControlRequest::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 20 · prototype

```
UE_API const FString & UE::CaptureManager::FControlRequest::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857039)

<a id="sym-857454"></a>

## UE::CaptureManager::FControlRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 21 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FControlRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857040)

<a id="sym-857455"></a>

## UE::CaptureManager::FKeepAliveRequest::FKeepAliveRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 34 · prototype

```
UE_API UE::CaptureManager::FKeepAliveRequest::FKeepAliveRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857041)

<a id="sym-857456"></a>

## UE::CaptureManager::FStartSessionRequest::FStartSessionRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 43 · prototype

```
UE_API UE::CaptureManager::FStartSessionRequest::FStartSessionRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857042)

<a id="sym-857457"></a>

## UE::CaptureManager::FStopSessionRequest::FStopSessionRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 52 · prototype

```
UE_API UE::CaptureManager::FStopSessionRequest::FStopSessionRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857043)

<a id="sym-857458"></a>

## UE::CaptureManager::FGetServerInformationRequest::FGetServerInformationRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 62 · prototype

```
UE_API UE::CaptureManager::FGetServerInformationRequest::FGetServerInformationRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857044)

<a id="sym-857459"></a>

## UE::CaptureManager::FSubscribeRequest::FSubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 71 · prototype

```
UE_API UE::CaptureManager::FSubscribeRequest::FSubscribeRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857045)

<a id="sym-857460"></a>

## UE::CaptureManager::FUnsubscribeRequest::FUnsubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 80 · prototype

```
UE_API UE::CaptureManager::FUnsubscribeRequest::FUnsubscribeRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857046)

<a id="sym-857461"></a>

## UE::CaptureManager::FGetStateRequest::FGetStateRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 89 · prototype

```
UE_API UE::CaptureManager::FGetStateRequest::FGetStateRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857047)

<a id="sym-857462"></a>

## UE::CaptureManager::FStartRecordingTakeRequest::FStartRecordingTakeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 98 · prototype

```
UE_API UE::CaptureManager::FStartRecordingTakeRequest::FStartRecordingTakeRequest(FString InSlateName,uint16 InTakeNumber,TOptional<FString> InSubject=TOptional<FString> (),TOptional<FString> InScenario=TOptional<FString> (),TOptional<TArray<FString>> InTags=TOptional<TArray<FString>> ())
```

[Разбор связанной реализации](symbols-0858.md#sym-857048)

<a id="sym-857463"></a>

## UE::CaptureManager::FStartRecordingTakeRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 104 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FStartRecordingTakeRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857049)

<a id="sym-857464"></a>

## UE::CaptureManager::FStopRecordingTakeRequest::FStopRecordingTakeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 121 · prototype

```
UE_API UE::CaptureManager::FStopRecordingTakeRequest::FStopRecordingTakeRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857050)

<a id="sym-857465"></a>

## UE::CaptureManager::FAbortRecordingTakeRequest::FAbortRecordingTakeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 130 · prototype

```
UE_API UE::CaptureManager::FAbortRecordingTakeRequest::FAbortRecordingTakeRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857051)

<a id="sym-857466"></a>

## UE::CaptureManager::FGetTakeListRequest::FGetTakeListRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 139 · prototype

```
UE_API UE::CaptureManager::FGetTakeListRequest::FGetTakeListRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857052)

<a id="sym-857467"></a>

## UE::CaptureManager::FGetTakeMetadataRequest::FGetTakeMetadataRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 148 · prototype

```
UE_API UE::CaptureManager::FGetTakeMetadataRequest::FGetTakeMetadataRequest(TArray<FString> InNames)
```

[Разбор связанной реализации](symbols-0858.md#sym-857053)

<a id="sym-857468"></a>

## UE::CaptureManager::FGetTakeMetadataRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 150 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FGetTakeMetadataRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857054)

<a id="sym-857469"></a>

## UE::CaptureManager::FGetStreamingSubjectsRequest::FGetStreamingSubjectsRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 162 · prototype

```
UE_API UE::CaptureManager::FGetStreamingSubjectsRequest::FGetStreamingSubjectsRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857055)

<a id="sym-857470"></a>

## UE::CaptureManager::FStartStreamingRequest::FSubject::FSubject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 174 · prototype

```
UE::CaptureManager::FStartStreamingRequest::FSubject::FSubject()
```

Явное объявление · строки 174–174

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-857471"></a>

## UE::CaptureManager::FStartStreamingRequest::FSubject::FSubject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 176 · function

```
UE::CaptureManager::FStartStreamingRequest::FSubject::FSubject(const FString & InId)
```

AST · строки 176–179

```
177 Инициализирует — : Id(InId)
178 Пустое тело функции.
```

<a id="sym-857472"></a>

## UE::CaptureManager::FStartStreamingRequest::FSubject::FSubject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 181 · function

```
UE::CaptureManager::FStartStreamingRequest::FSubject::FSubject(const FString & InId,const FString & InName)
```

AST · строки 181–185

```
182 Инициализирует — : Id(InId) , Name(InName)
184 Пустое тело функции.
```

<a id="sym-857473"></a>

## UE::CaptureManager::FStartStreamingRequest::FStartStreamingRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 190 · prototype

```
UE_API UE::CaptureManager::FStartStreamingRequest::FStartStreamingRequest(uint16 InStreamPort,TArray<FSubject> InSubjects)
```

[Разбор связанной реализации](symbols-0858.md#sym-857056)

<a id="sym-857474"></a>

## UE::CaptureManager::FStartStreamingRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 192 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FStartStreamingRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857057)

<a id="sym-857475"></a>

## UE::CaptureManager::FStopStreamingRequest::FStopStreamingRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 206 · prototype

```
UE_API UE::CaptureManager::FStopStreamingRequest::FStopStreamingRequest(TOptional<TArray<FString>> InSubjectIds=TOptional<TArray<FString>> ())
```

[Разбор связанной реализации](symbols-0858.md#sym-857058)

<a id="sym-857476"></a>

## UE::CaptureManager::FStopStreamingRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 208 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FStopStreamingRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857059)

<a id="sym-857477"></a>

## UE::CaptureManager::FListAllCapabilitiesRequest::FListAllCapabilitiesRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 219 · prototype

```
UE_API UE::CaptureManager::FListAllCapabilitiesRequest::FListAllCapabilitiesRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857060)

<a id="sym-857478"></a>

## UE::CaptureManager::FSetCapabilityPropertyRequest::FSetCapabilityPropertyRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 227 · prototype

```
UE_API UE::CaptureManager::FSetCapabilityPropertyRequest::FSetCapabilityPropertyRequest(FString InCapabilityId,FString InPropertyId,FCapabilityValue InValue)
```

[Разбор связанной реализации](symbols-0858.md#sym-857062)

<a id="sym-857479"></a>

## UE::CaptureManager::FSetCapabilityPropertyRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 229 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FSetCapabilityPropertyRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857063)

<a id="sym-857480"></a>

## UE::CaptureManager::FGetCapabilityPropertyRequest::FGetCapabilityPropertyRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 240 · prototype

```
UE_API UE::CaptureManager::FGetCapabilityPropertyRequest::FGetCapabilityPropertyRequest(FString InCapabilityId,FString InPropertyId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857061)

<a id="sym-857481"></a>

## UE::CaptureManager::FExecuteCapabilityCommandRequest::FExecuteCapabilityCommandRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 248 · prototype

```
UE_API UE::CaptureManager::FExecuteCapabilityCommandRequest::FExecuteCapabilityCommandRequest(FString InCapabilityId,FString InCommandId,FCapabilityValues InArguments)
```

[Разбор связанной реализации](symbols-0858.md#sym-857064)

<a id="sym-857482"></a>

## UE::CaptureManager::FExecuteCapabilityCommandRequest::GetBody

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 250 · prototype

```
UE_API TSharedPtr<FJsonObject> UE::CaptureManager::FExecuteCapabilityCommandRequest::GetBody() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857065)

<a id="sym-857483"></a>

## UE::CaptureManager::FCapabilitySubscribeRequest::FCapabilitySubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 261 · prototype

```
UE_API UE::CaptureManager::FCapabilitySubscribeRequest::FCapabilitySubscribeRequest(FString InCapabilityId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857066)

<a id="sym-857484"></a>

## UE::CaptureManager::FCapabilityUnsubscribeRequest::FCapabilityUnsubscribeRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlRequest.h, строка 269 · prototype

```
UE_API UE::CaptureManager::FCapabilityUnsubscribeRequest::FCapabilityUnsubscribeRequest(FString InCapabilityId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857067)

<a id="sym-857485"></a>

## UE::CaptureManager::FControlResponse::FControlResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 17 · prototype

```
UE_API UE::CaptureManager::FControlResponse::FControlResponse(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0858.md#sym-857068)

<a id="sym-857486"></a>

## UE::CaptureManager::FControlResponse::~FControlResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 18 · prototype

```
UE::CaptureManager::FControlResponse::~FControlResponse()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857487"></a>

## UE::CaptureManager::FControlResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 20 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FControlResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857069)

<a id="sym-857488"></a>

## UE::CaptureManager::FControlResponse::SetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 22 · prototype

```
UE_API void UE::CaptureManager::FControlResponse::SetAddressPath(const FString & InAddressPath)
```

[Разбор связанной реализации](symbols-0858.md#sym-857070)

<a id="sym-857489"></a>

## UE::CaptureManager::FControlResponse::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 23 · prototype

```
UE_API const FString & UE::CaptureManager::FControlResponse::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857071)

<a id="sym-857490"></a>

## UE::CaptureManager::FKeepAliveResponse::FKeepAliveResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 34 · prototype

```
UE_API UE::CaptureManager::FKeepAliveResponse::FKeepAliveResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857072)

<a id="sym-857491"></a>

## UE::CaptureManager::FStartSessionResponse::FStartSessionResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 41 · prototype

```
UE_API UE::CaptureManager::FStartSessionResponse::FStartSessionResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857073)

<a id="sym-857492"></a>

## UE::CaptureManager::FStartSessionResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 43 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FStartSessionResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857074)

<a id="sym-857493"></a>

## UE::CaptureManager::FStartSessionResponse::GetSessionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 45 · prototype

```
UE_API const FString & UE::CaptureManager::FStartSessionResponse::GetSessionId() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857075)

<a id="sym-857494"></a>

## UE::CaptureManager::FStopSessionResponse::FStopSessionResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 56 · prototype

```
UE_API UE::CaptureManager::FStopSessionResponse::FStopSessionResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857076)

<a id="sym-857495"></a>

## UE::CaptureManager::FGetServerInformationResponse::FGetServerInformationResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 63 · prototype

```
UE_API UE::CaptureManager::FGetServerInformationResponse::FGetServerInformationResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857077)

<a id="sym-857496"></a>

## UE::CaptureManager::FGetServerInformationResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 65 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetServerInformationResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857078)

<a id="sym-857497"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 67 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetId() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857079)

<a id="sym-857498"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 68 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857080)

<a id="sym-857499"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetModel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 69 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetModel() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857081)

<a id="sym-857500"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetPlatformName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 70 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetPlatformName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857082)

<a id="sym-857501"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetPlatformVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 71 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetPlatformVersion() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857083)

<a id="sym-857502"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetSoftwareName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 72 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetSoftwareName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857084)

<a id="sym-857503"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetSoftwareVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 73 · prototype

```
UE_API const FString & UE::CaptureManager::FGetServerInformationResponse::GetSoftwareVersion() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857085)

<a id="sym-857504"></a>

## UE::CaptureManager::FGetServerInformationResponse::GetExportPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 74 · prototype

```
UE_API uint16 UE::CaptureManager::FGetServerInformationResponse::GetExportPort() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857086)

<a id="sym-857505"></a>

## UE::CaptureManager::FSubscribeResponse::FSubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 92 · prototype

```
UE_API UE::CaptureManager::FSubscribeResponse::FSubscribeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857087)

<a id="sym-857506"></a>

## UE::CaptureManager::FUnsubscribeResponse::FUnsubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 99 · prototype

```
UE_API UE::CaptureManager::FUnsubscribeResponse::FUnsubscribeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857088)

<a id="sym-857507"></a>

## UE::CaptureManager::FGetStateResponse::FGetStateResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 107 · prototype

```
UE_API UE::CaptureManager::FGetStateResponse::FGetStateResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857089)

<a id="sym-857508"></a>

## UE::CaptureManager::FGetStateResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 109 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetStateResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857090)

<a id="sym-857509"></a>

## UE::CaptureManager::FGetStateResponse::IsRecording

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 111 · prototype

```
UE_API bool UE::CaptureManager::FGetStateResponse::IsRecording() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857091)

<a id="sym-857510"></a>

## UE::CaptureManager::FGetStateResponse::GetPlatformState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 112 · prototype

```
UE_API const TSharedPtr<FJsonObject> & UE::CaptureManager::FGetStateResponse::GetPlatformState() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857092)

<a id="sym-857511"></a>

## UE::CaptureManager::FStartRecordingTakeResponse::FStartRecordingTakeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 124 · prototype

```
UE_API UE::CaptureManager::FStartRecordingTakeResponse::FStartRecordingTakeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857093)

<a id="sym-857512"></a>

## UE::CaptureManager::FStopRecordingTakeResponse::FStopRecordingTakeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 131 · prototype

```
UE_API UE::CaptureManager::FStopRecordingTakeResponse::FStopRecordingTakeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857094)

<a id="sym-857513"></a>

## UE::CaptureManager::FStopRecordingTakeResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 133 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FStopRecordingTakeResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857096)

<a id="sym-857514"></a>

## UE::CaptureManager::FStopRecordingTakeResponse::GetTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 135 · prototype

```
UE_API const FString & UE::CaptureManager::FStopRecordingTakeResponse::GetTakeName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857097)

<a id="sym-857515"></a>

## UE::CaptureManager::FAbortRecordingTakeResponse::FAbortRecordingTakeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 145 · prototype

```
UE_API UE::CaptureManager::FAbortRecordingTakeResponse::FAbortRecordingTakeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857095)

<a id="sym-857516"></a>

## UE::CaptureManager::FGetTakeListResponse::FGetTakeListResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 152 · prototype

```
UE_API UE::CaptureManager::FGetTakeListResponse::FGetTakeListResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857098)

<a id="sym-857517"></a>

## UE::CaptureManager::FGetTakeListResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 154 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetTakeListResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857099)

<a id="sym-857518"></a>

## UE::CaptureManager::FGetTakeListResponse::GetNames

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 156 · prototype

```
UE_API const TArray<FString> & UE::CaptureManager::FGetTakeListResponse::GetNames() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857100)

<a id="sym-857519"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::FGetTakeMetadataResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 206 · prototype

```
UE_API UE::CaptureManager::FGetTakeMetadataResponse::FGetTakeMetadataResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857101)

<a id="sym-857520"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 208 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetTakeMetadataResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857102)

<a id="sym-857521"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::GetTakes

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 210 · prototype

```
UE_API const TArray<FTakeObject> & UE::CaptureManager::FGetTakeMetadataResponse::GetTakes() const
```

Реализация для этой записи пока не установлена.

<a id="sym-857522"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::CreateTakeObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 214 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetTakeMetadataResponse::CreateTakeObject(const TSharedPtr<FJsonObject> & InTakeObject,FTakeObject & OutTake) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857104)

<a id="sym-857523"></a>

## UE::CaptureManager::FGetTakeMetadataResponse::CreateFileObject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 215 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetTakeMetadataResponse::CreateFileObject(const TSharedPtr<FJsonObject> & InFileObject,FFileObject & OutFile) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857105)

<a id="sym-857524"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::FGetStreamingSubjectsResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 238 · prototype

```
UE_API UE::CaptureManager::FGetStreamingSubjectsResponse::FGetStreamingSubjectsResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857106)

<a id="sym-857525"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 240 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetStreamingSubjectsResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857107)

<a id="sym-857526"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::GetSubjects

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 242 · prototype

```
UE_API const TArray<FSubject> & UE::CaptureManager::FGetStreamingSubjectsResponse::GetSubjects() const
```

Реализация для этой записи пока не установлена.

<a id="sym-857527"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::CreateSubject

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 248 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetStreamingSubjectsResponse::CreateSubject(const TSharedPtr<FJsonObject> & InSubjectObject,FSubject & OutSubject) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857109)

<a id="sym-857528"></a>

## UE::CaptureManager::FGetStreamingSubjectsResponse::CreateAnimationMetadata

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 249 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetStreamingSubjectsResponse::CreateAnimationMetadata(const TSharedPtr<FJsonObject> & InAnimationObject,FAnimationMetadata & OutAnimationMetadata) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857110)

<a id="sym-857529"></a>

## UE::CaptureManager::FStartStreamingResponse::FStartStreamingResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 256 · prototype

```
UE_API UE::CaptureManager::FStartStreamingResponse::FStartStreamingResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857111)

<a id="sym-857530"></a>

## UE::CaptureManager::FStopStreamingResponse::FStopStreamingResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 263 · prototype

```
UE_API UE::CaptureManager::FStopStreamingResponse::FStopStreamingResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857112)

<a id="sym-857531"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::FListAllCapabilitiesResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 269 · prototype

```
UE_API UE::CaptureManager::FListAllCapabilitiesResponse::FListAllCapabilitiesResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857113)

<a id="sym-857532"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 271 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FListAllCapabilitiesResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857114)

<a id="sym-857533"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::GetCapabilities

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 273 · prototype

```
UE_API TArray<FCapability> UE::CaptureManager::FListAllCapabilitiesResponse::GetCapabilities()
```

[Разбор связанной реализации](symbols-0858.md#sym-857117)

<a id="sym-857534"></a>

## UE::CaptureManager::FListAllCapabilitiesResponse::ParseCapability

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 278 · prototype

```
TProtocolResult<FCapability> UE::CaptureManager::FListAllCapabilitiesResponse::ParseCapability(const TSharedPtr<FJsonObject> & InJsonObject)
```

[Разбор связанной реализации](symbols-0858.md#sym-857116)

<a id="sym-857535"></a>

## UE::CaptureManager::FSetCapabilityPropertyResponse::FSetCapabilityPropertyResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 284 · prototype

```
UE_API UE::CaptureManager::FSetCapabilityPropertyResponse::FSetCapabilityPropertyResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857118)

<a id="sym-857536"></a>

## UE::CaptureManager::FGetCapabilityPropertyResponse::FGetCapabilityPropertyResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 290 · prototype

```
UE_API UE::CaptureManager::FGetCapabilityPropertyResponse::FGetCapabilityPropertyResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857119)

<a id="sym-857537"></a>

## UE::CaptureManager::FGetCapabilityPropertyResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 292 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FGetCapabilityPropertyResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857120)

<a id="sym-857538"></a>

## UE::CaptureManager::FGetCapabilityPropertyResponse::GetValue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 294 · prototype

```
UE_API TProtocolResult<FCapabilityValue> UE::CaptureManager::FGetCapabilityPropertyResponse::GetValue(ECapabilityValue::Type InExpectedType) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857121)

<a id="sym-857539"></a>

## UE::CaptureManager::FExecuteCapabilityCommandResponse::FExecuteCapabilityCommandResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 303 · prototype

```
UE_API UE::CaptureManager::FExecuteCapabilityCommandResponse::FExecuteCapabilityCommandResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857122)

<a id="sym-857540"></a>

## UE::CaptureManager::FExecuteCapabilityCommandResponse::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 305 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FExecuteCapabilityCommandResponse::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857123)

<a id="sym-857541"></a>

## UE::CaptureManager::FExecuteCapabilityCommandResponse::GetReturnValue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 307 · prototype

```
UE_API TProtocolResult<FCapabilityValue> UE::CaptureManager::FExecuteCapabilityCommandResponse::GetReturnValue(ECapabilityValue::Type InExpectedType) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857124)

<a id="sym-857542"></a>

## UE::CaptureManager::FCapabilitySubscribeResponse::FCapabilitySubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 316 · prototype

```
UE_API UE::CaptureManager::FCapabilitySubscribeResponse::FCapabilitySubscribeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857125)

<a id="sym-857543"></a>

## UE::CaptureManager::FCapabilityUnsubscribeResponse::FCapabilityUnsubscribeResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlResponse.h, строка 322 · prototype

```
UE_API UE::CaptureManager::FCapabilityUnsubscribeResponse::FCapabilityUnsubscribeResponse()
```

[Разбор связанной реализации](symbols-0858.md#sym-857126)

<a id="sym-857544"></a>

## UE::CaptureManager::FControlUpdateCreator::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 22 · prototype

```
TProtocolResult<TSharedRef<FControlUpdate>> UE::CaptureManager::FControlUpdateCreator::Create(const FString & InAddressPath)
```

[Разбор связанной реализации](symbols-0858.md#sym-857127)

<a id="sym-857545"></a>

## UE::CaptureManager::FControlUpdate::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 29 · prototype

```
UE::CaptureManager::FControlUpdate::DECLARE_DELEGATE_OneParam(FOnUpdateMessage,TSharedPtr<FControlUpdate> InUpdateMessage)
```

Явное объявление · строки 29–29

```
Объявляет одноадресный делегат. Аргументы объявления — (FOnUpdateMessage,TSharedPtr<FControlUpdate> InUpdateMessage). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-857546"></a>

## UE::CaptureManager::FControlUpdate::FControlUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 31 · prototype

```
UE_API UE::CaptureManager::FControlUpdate::FControlUpdate(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0858.md#sym-857128)

<a id="sym-857547"></a>

## UE::CaptureManager::FControlUpdate::~FControlUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 32 · prototype

```
UE::CaptureManager::FControlUpdate::~FControlUpdate()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857548"></a>

## UE::CaptureManager::FControlUpdate::GetAddressPath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 34 · prototype

```
UE_API const FString & UE::CaptureManager::FControlUpdate::GetAddressPath() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857129)

<a id="sym-857549"></a>

## UE::CaptureManager::FControlUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 36 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FControlUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857130)

<a id="sym-857550"></a>

## UE::CaptureManager::FSessionStopped::FSessionStopped

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 47 · prototype

```
UE_API UE::CaptureManager::FSessionStopped::FSessionStopped()
```

[Разбор связанной реализации](symbols-0858.md#sym-857131)

<a id="sym-857551"></a>

## UE::CaptureManager::FRecordingStatusUpdate::FRecordingStatusUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 54 · prototype

```
UE_API UE::CaptureManager::FRecordingStatusUpdate::FRecordingStatusUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857132)

<a id="sym-857552"></a>

## UE::CaptureManager::FRecordingStatusUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 56 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FRecordingStatusUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857133)

<a id="sym-857553"></a>

## UE::CaptureManager::FRecordingStatusUpdate::IsRecording

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 58 · prototype

```
UE_API bool UE::CaptureManager::FRecordingStatusUpdate::IsRecording() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857134)

<a id="sym-857554"></a>

## UE::CaptureManager::FBaseTakeUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 71 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FBaseTakeUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857135)

<a id="sym-857555"></a>

## UE::CaptureManager::FBaseTakeUpdate::GetTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 73 · prototype

```
UE_API const FString & UE::CaptureManager::FBaseTakeUpdate::GetTakeName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857136)

<a id="sym-857556"></a>

## UE::CaptureManager::FTakeAddedUpdate::FTakeAddedUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 84 · prototype

```
UE_API UE::CaptureManager::FTakeAddedUpdate::FTakeAddedUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857137)

<a id="sym-857557"></a>

## UE::CaptureManager::FTakeRemovedUpdate::FTakeRemovedUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 91 · prototype

```
UE_API UE::CaptureManager::FTakeRemovedUpdate::FTakeRemovedUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857138)

<a id="sym-857558"></a>

## UE::CaptureManager::FTakeUpdatedUpdate::FTakeUpdatedUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 98 · prototype

```
UE_API UE::CaptureManager::FTakeUpdatedUpdate::FTakeUpdatedUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857139)

<a id="sym-857559"></a>

## UE::CaptureManager::FDiskCapacityUpdate::FDiskCapacityUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 107 · prototype

```
UE_API UE::CaptureManager::FDiskCapacityUpdate::FDiskCapacityUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857140)

<a id="sym-857560"></a>

## UE::CaptureManager::FDiskCapacityUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 109 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FDiskCapacityUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857141)

<a id="sym-857561"></a>

## UE::CaptureManager::FDiskCapacityUpdate::GetTotal

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 111 · prototype

```
UE_API uint64 UE::CaptureManager::FDiskCapacityUpdate::GetTotal() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857142)

<a id="sym-857562"></a>

## UE::CaptureManager::FDiskCapacityUpdate::GetRemaining

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 112 · prototype

```
UE_API uint64 UE::CaptureManager::FDiskCapacityUpdate::GetRemaining() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857143)

<a id="sym-857563"></a>

## UE::CaptureManager::FBatteryPercentageUpdate::FBatteryPercentageUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 124 · prototype

```
UE_API UE::CaptureManager::FBatteryPercentageUpdate::FBatteryPercentageUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857144)

<a id="sym-857564"></a>

## UE::CaptureManager::FBatteryPercentageUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 126 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FBatteryPercentageUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857145)

<a id="sym-857565"></a>

## UE::CaptureManager::FBatteryPercentageUpdate::GetLevel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 128 · prototype

```
UE_API float UE::CaptureManager::FBatteryPercentageUpdate::GetLevel() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857146)

<a id="sym-857566"></a>

## UE::CaptureManager::FThermalStateUpdate::FThermalStateUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 149 · prototype

```
UE_API UE::CaptureManager::FThermalStateUpdate::FThermalStateUpdate()
```

[Разбор связанной реализации](symbols-0858.md#sym-857147)

<a id="sym-857567"></a>

## UE::CaptureManager::FThermalStateUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 151 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FThermalStateUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857148)

<a id="sym-857568"></a>

## UE::CaptureManager::FThermalStateUpdate::GetState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 153 · prototype

```
UE_API EState UE::CaptureManager::FThermalStateUpdate::GetState() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857149)

<a id="sym-857569"></a>

## UE::CaptureManager::FThermalStateUpdate::ConvertState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 157 · prototype

```
UE_API EState UE::CaptureManager::FThermalStateUpdate::ConvertState(const FString & InStateString)
```

[Разбор связанной реализации](symbols-0858.md#sym-857150)

<a id="sym-857570"></a>

## UE::CaptureManager::FEventUpdate::FEventUpdate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 165 · prototype

```
UE_API UE::CaptureManager::FEventUpdate::FEventUpdate(FString InAddressPath)
```

[Разбор связанной реализации](symbols-0858.md#sym-857151)

<a id="sym-857571"></a>

## UE::CaptureManager::FEventUpdate::Parse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 167 · prototype

```
UE_API UE::CaptureManager::TProtocolResult<void> UE::CaptureManager::FEventUpdate::Parse(TSharedPtr<FJsonObject> InBody)
```

[Разбор связанной реализации](symbols-0858.md#sym-857152)

<a id="sym-857572"></a>

## UE::CaptureManager::FEventUpdate::GetArguments

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Control/Messages/ControlUpdate.h, строка 169 · prototype

```
UE_API const TProtocolResult<TMap<FString,FCapabilityValue>> UE::CaptureManager::FEventUpdate::GetArguments(const TArray<FEventArgumentDescriptor> & InArgumentsDescriptor) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857153)

<a id="sym-857573"></a>

## UE::CaptureManager::FDiscoveryCommunication::FDiscoveryCommunication

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 33 · prototype

```
UE::CaptureManager::FDiscoveryCommunication::FDiscoveryCommunication()
```

[Разбор связанной реализации](symbols-0858.md#sym-857155)

<a id="sym-857574"></a>

## UE::CaptureManager::FDiscoveryCommunication::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 35 · prototype

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryCommunication::Start()
```

[Разбор связанной реализации](symbols-0858.md#sym-857156)

<a id="sym-857575"></a>

## UE::CaptureManager::FDiscoveryCommunication::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 36 · prototype

```
TProtocolResult<void> UE::CaptureManager::FDiscoveryCommunication::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857157)

<a id="sym-857576"></a>

## UE::CaptureManager::FDiscoveryCommunication::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 38 · prototype

```
void UE::CaptureManager::FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & Endpoint)
```

[Разбор связанной реализации](symbols-0858.md#sym-857158)

<a id="sym-857577"></a>

## UE::CaptureManager::FDiscoveryCommunication::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 39 · prototype

```
void UE::CaptureManager::FDiscoveryCommunication::SendMessage(FDiscoveryPacket InMessage,const FString & EndpointIp,const uint16 EndpointPort)
```

[Разбор связанной реализации](symbols-0858.md#sym-857159)

<a id="sym-857578"></a>

## UE::CaptureManager::FDiscoveryCommunication::SetReceiveHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 41 · prototype

```
void UE::CaptureManager::FDiscoveryCommunication::SetReceiveHandler(FOnPacketReceived InReceiveHandler)
```

[Разбор связанной реализации](symbols-0858.md#sym-857160)

<a id="sym-857579"></a>

## UE::CaptureManager::FDiscoveryCommunication::OnProcessReceivedPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 45 · prototype

```
void UE::CaptureManager::FDiscoveryCommunication::OnProcessReceivedPacket(FContext InContext)
```

[Разбор связанной реализации](symbols-0858.md#sym-857162)

<a id="sym-857580"></a>

## UE::CaptureManager::FDiscoveryCommunication::OnPacketArrived

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryCommunication.h, строка 46 · prototype

```
void UE::CaptureManager::FDiscoveryCommunication::OnPacketArrived(const FArrayReaderPtr & InPayload,const FIPv4Endpoint & InEndpoint)
```

[Разбор связанной реализации](symbols-0858.md#sym-857161)

<a id="sym-857581"></a>

## UE::CaptureManager::FDiscoveryPacket::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 29 · prototype

```
TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryPacket::Deserialize(const TConstArrayView<uint8> & InData)
```

[Разбор связанной реализации](symbols-0858.md#sym-857164)

<a id="sym-857582"></a>

## UE::CaptureManager::FDiscoveryPacket::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 30 · prototype

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FDiscoveryPacket::Serialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0858.md#sym-857165)

<a id="sym-857583"></a>

## UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 32 · prototype

```
UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857584"></a>

## UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 33 · prototype

```
UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket(EMessageType InMessageType,TArray<uint8> InPayload)
```

[Разбор связанной реализации](symbols-0858.md#sym-857163)

<a id="sym-857585"></a>

## UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 35 · prototype

```
UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket(const FDiscoveryPacket & InOther)
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857586"></a>

## UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 36 · prototype

```
UE::CaptureManager::FDiscoveryPacket::FDiscoveryPacket(FDiscoveryPacket && InOther)
```

Явное объявление · строки 36–36

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857587"></a>

## UE::CaptureManager::FDiscoveryPacket::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 38 · prototype

```
FDiscoveryPacket & UE::CaptureManager::FDiscoveryPacket::operator =(const FDiscoveryPacket & InOther)
```

Явное объявление · строки 38–38

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857588"></a>

## UE::CaptureManager::FDiscoveryPacket::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 39 · prototype

```
FDiscoveryPacket & UE::CaptureManager::FDiscoveryPacket::operator =(FDiscoveryPacket && InOther)
```

Явное объявление · строки 39–39

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857589"></a>

## UE::CaptureManager::FDiscoveryPacket::GetMessageType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 41 · prototype

```
const EMessageType UE::CaptureManager::FDiscoveryPacket::GetMessageType() const
```

Реализация для этой записи пока не установлена.

<a id="sym-857590"></a>

## UE::CaptureManager::FDiscoveryPacket::GetPayload

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 42 · prototype

```
const TArray<uint8> & UE::CaptureManager::FDiscoveryPacket::GetPayload() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857167)

<a id="sym-857591"></a>

## UE::CaptureManager::FDiscoveryPacket::ToMessageType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 46 · prototype

```
EMessageType UE::CaptureManager::FDiscoveryPacket::ToMessageType(uint8 InMessageType)
```

[Разбор связанной реализации](symbols-0858.md#sym-857168)

<a id="sym-857592"></a>

## UE::CaptureManager::FDiscoveryPacket::FromMessageType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Communication/DiscoveryPacket.h, строка 47 · prototype

```
uint8 UE::CaptureManager::FDiscoveryPacket::FromMessageType(EMessageType InMessageType)
```

[Разбор связанной реализации](symbols-0858.md#sym-857169)

<a id="sym-857593"></a>

## UE::CaptureManager::FDiscoveryMessenger::FDiscoveryMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 25 · prototype

```
UE_API UE::CaptureManager::FDiscoveryMessenger::FDiscoveryMessenger()
```

Реализация для этой записи пока не установлена.

<a id="sym-857594"></a>

## UE::CaptureManager::FDiscoveryMessenger::~FDiscoveryMessenger

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 26 · prototype

```
UE_API UE::CaptureManager::FDiscoveryMessenger::~FDiscoveryMessenger()
```

[Разбор связанной реализации](symbols-0858.md#sym-857171)

<a id="sym-857595"></a>

## UE::CaptureManager::FDiscoveryMessenger::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 28 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FDiscoveryMessenger::Start()
```

[Разбор связанной реализации](symbols-0858.md#sym-857172)

<a id="sym-857596"></a>

## UE::CaptureManager::FDiscoveryMessenger::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 29 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FDiscoveryMessenger::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857173)

<a id="sym-857597"></a>

## UE::CaptureManager::FDiscoveryMessenger::SendRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 31 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FDiscoveryMessenger::SendRequest()
```

[Разбор связанной реализации](symbols-0858.md#sym-857174)

<a id="sym-857598"></a>

## UE::CaptureManager::FDiscoveryMessenger::SetResponseHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 33 · prototype

```
UE_API void UE::CaptureManager::FDiscoveryMessenger::SetResponseHandler(FOnResponseArrived InOnResponse)
```

[Разбор связанной реализации](symbols-0858.md#sym-857175)

<a id="sym-857599"></a>

## UE::CaptureManager::FDiscoveryMessenger::SetNotifyHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 34 · prototype

```
UE_API void UE::CaptureManager::FDiscoveryMessenger::SetNotifyHandler(FOnNotifyArrived InOnNotify)
```

[Разбор связанной реализации](symbols-0858.md#sym-857176)

<a id="sym-857600"></a>

## UE::CaptureManager::FDiscoveryMessenger::OnPacketArrived

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/DiscoveryMessenger.h, строка 38 · prototype

```
UE_API void UE::CaptureManager::FDiscoveryMessenger::OnPacketArrived(FString InServerIp,FDiscoveryPacket InPacket)
```

[Разбор связанной реализации](symbols-0858.md#sym-857177)

<a id="sym-857601"></a>

## UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 34 · prototype

```
UE_API UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify(FServerId InServerId,uint16 InControlPort,EConnectionState InConnectionState,TArray<uint16> InSupportedVersions)
```

[Разбор связанной реализации](symbols-0858.md#sym-857178)

<a id="sym-857602"></a>

## UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 36 · prototype

```
UE_API UE::CaptureManager::FDiscoveryNotify::FDiscoveryNotify(FServerId InServerId,FString InServerName,uint16 InControlPort,EConnectionState InConnectionState)
```

[Разбор связанной реализации](symbols-0858.md#sym-857179)

<a id="sym-857603"></a>

## UE::CaptureManager::FDiscoveryNotify::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 38 · prototype

```
UE_API TProtocolResult<FDiscoveryNotify> UE::CaptureManager::FDiscoveryNotify::Deserialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0858.md#sym-857180)

<a id="sym-857604"></a>

## UE::CaptureManager::FDiscoveryNotify::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 39 · prototype

```
UE_API TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryNotify::Serialize(const FDiscoveryNotify & InNotify)
```

[Разбор связанной реализации](symbols-0858.md#sym-857181)

<a id="sym-857605"></a>

## UE::CaptureManager::FDiscoveryNotify::GetServerId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 41 · prototype

```
UE_API const FServerId & UE::CaptureManager::FDiscoveryNotify::GetServerId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-857606"></a>

## UE::CaptureManager::FDiscoveryNotify::GetServerName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 42 · prototype

```
UE_API const FString & UE::CaptureManager::FDiscoveryNotify::GetServerName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857183)

<a id="sym-857607"></a>

## UE::CaptureManager::FDiscoveryNotify::GetControlPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 43 · prototype

```
UE_API uint16 UE::CaptureManager::FDiscoveryNotify::GetControlPort() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857184)

<a id="sym-857608"></a>

## UE::CaptureManager::FDiscoveryNotify::GetConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 44 · prototype

```
UE_API EConnectionState UE::CaptureManager::FDiscoveryNotify::GetConnectionState() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857185)

<a id="sym-857609"></a>

## UE::CaptureManager::FDiscoveryNotify::GetSupportedVersions

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 47 · prototype

```
UE_API const TArray<uint16> & UE::CaptureManager::FDiscoveryNotify::GetSupportedVersions() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857186)

<a id="sym-857610"></a>

## UE::CaptureManager::FDiscoveryNotify::ToConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 51 · prototype

```
UE_API EConnectionState UE::CaptureManager::FDiscoveryNotify::ToConnectionState(uint8 InConnectionState)
```

[Разбор связанной реализации](symbols-0858.md#sym-857187)

<a id="sym-857611"></a>

## UE::CaptureManager::FDiscoveryNotify::FromConnectionState

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryNotify.h, строка 52 · prototype

```
UE_API uint8 UE::CaptureManager::FDiscoveryNotify::FromConnectionState(EConnectionState InConnectionState)
```

[Разбор связанной реализации](symbols-0858.md#sym-857188)

<a id="sym-857612"></a>

## UE::CaptureManager::FDiscoveryRequest::FDiscoveryRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryRequest.h, строка 21 · prototype

```
UE::CaptureManager::FDiscoveryRequest::FDiscoveryRequest()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857613"></a>

## UE::CaptureManager::FDiscoveryRequest::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryRequest.h, строка 23 · prototype

```
TProtocolResult<FDiscoveryRequest> UE::CaptureManager::FDiscoveryRequest::Deserialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0858.md#sym-857189)

<a id="sym-857614"></a>

## UE::CaptureManager::FDiscoveryRequest::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryRequest.h, строка 24 · prototype

```
TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryRequest::Serialize(const FDiscoveryRequest & InRequest)
```

[Разбор связанной реализации](symbols-0858.md#sym-857190)

<a id="sym-857615"></a>

## UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 26 · prototype

```
UE_API UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse(FServerId InServerId,uint16 InControlPort,TArray<uint16> InSupportedVersions)
```

[Разбор связанной реализации](symbols-0858.md#sym-857191)

<a id="sym-857616"></a>

## UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 28 · prototype

```
UE_API UE::CaptureManager::FDiscoveryResponse::FDiscoveryResponse(FServerId InServerId,FString InServerName,uint16 InControlPort)
```

[Разбор связанной реализации](symbols-0858.md#sym-857192)

<a id="sym-857617"></a>

## UE::CaptureManager::FDiscoveryResponse::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 30 · prototype

```
UE_API TProtocolResult<FDiscoveryResponse> UE::CaptureManager::FDiscoveryResponse::Deserialize(const FDiscoveryPacket & InPacket)
```

[Разбор связанной реализации](symbols-0858.md#sym-857193)

<a id="sym-857618"></a>

## UE::CaptureManager::FDiscoveryResponse::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 31 · prototype

```
UE_API TProtocolResult<FDiscoveryPacket> UE::CaptureManager::FDiscoveryResponse::Serialize(const FDiscoveryResponse & InResponse)
```

[Разбор связанной реализации](symbols-0858.md#sym-857194)

<a id="sym-857619"></a>

## UE::CaptureManager::FDiscoveryResponse::GetServerId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 33 · prototype

```
UE_API const FServerId & UE::CaptureManager::FDiscoveryResponse::GetServerId() const
```

Реализация для этой записи пока не установлена.

<a id="sym-857620"></a>

## UE::CaptureManager::FDiscoveryResponse::GetServerName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 34 · prototype

```
UE_API const FString & UE::CaptureManager::FDiscoveryResponse::GetServerName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857196)

<a id="sym-857621"></a>

## UE::CaptureManager::FDiscoveryResponse::GetControlPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 35 · prototype

```
UE_API uint16 UE::CaptureManager::FDiscoveryResponse::GetControlPort() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857197)

<a id="sym-857622"></a>

## UE::CaptureManager::FDiscoveryResponse::GetSupportedVersions

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Discovery/Messages/DiscoveryResponse.h, строка 38 · prototype

```
UE_API const TArray<uint16> & UE::CaptureManager::FDiscoveryResponse::GetSupportedVersions() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857198)

<a id="sym-857623"></a>

## UE::CaptureManager::FExportRequestPacket::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 22 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportRequestPacket::Serialize(const FExportRequestPacket & InRequestPacket,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0858.md#sym-857208)

<a id="sym-857624"></a>

## UE::CaptureManager::FExportResponseHeader::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 30 · prototype

```
TProtocolResult<FExportResponseHeader> UE::CaptureManager::FExportResponseHeader::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0858.md#sym-857209)

<a id="sym-857625"></a>

## UE::CaptureManager::FExportCommunication::FExportCommunication

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 40 · prototype

```
UE::CaptureManager::FExportCommunication::FExportCommunication()
```

[Разбор связанной реализации](symbols-0858.md#sym-857199)

<a id="sym-857626"></a>

## UE::CaptureManager::FExportCommunication::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 42 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::Init()
```

[Разбор связанной реализации](symbols-0858.md#sym-857200)

<a id="sym-857627"></a>

## UE::CaptureManager::FExportCommunication::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 43 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::Start(const FString & InServerIp,const uint16 InServerPort)
```

[Разбор связанной реализации](symbols-0858.md#sym-857201)

<a id="sym-857628"></a>

## UE::CaptureManager::FExportCommunication::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 44 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857202)

<a id="sym-857629"></a>

## UE::CaptureManager::FExportCommunication::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 46 · prototype

```
bool UE::CaptureManager::FExportCommunication::IsRunning() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857203)

<a id="sym-857630"></a>

## UE::CaptureManager::FExportCommunication::SendRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 48 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportCommunication::SendRequest(FExportHeader InHeader,FExportRequest InRequest)
```

[Разбор связанной реализации](symbols-0858.md#sym-857204)

<a id="sym-857631"></a>

## UE::CaptureManager::FExportCommunication::ReceiveResponseHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 49 · prototype

```
TProtocolResult<FExportResponseHeader> UE::CaptureManager::FExportCommunication::ReceiveResponseHeader()
```

[Разбор связанной реализации](symbols-0858.md#sym-857205)

<a id="sym-857632"></a>

## UE::CaptureManager::FExportCommunication::ReceiveResponseData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 50 · prototype

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FExportCommunication::ReceiveResponseData(const uint64 InSize)
```

[Разбор связанной реализации](symbols-0858.md#sym-857206)

<a id="sym-857633"></a>

## UE::CaptureManager::FExportCommunication::ReceiveFileHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportCommunication.h, строка 51 · prototype

```
TProtocolResult<TStaticArray<uint8,16>> UE::CaptureManager::FExportCommunication::ReceiveFileHash()
```

[Разбор связанной реализации](symbols-0858.md#sym-857207)

<a id="sym-857634"></a>

## UE::CaptureManager::FExportHeader::FExportHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 21 · prototype

```
UE::CaptureManager::FExportHeader::FExportHeader()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857635"></a>

## UE::CaptureManager::FExportHeader::FExportHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 22 · prototype

```
UE::CaptureManager::FExportHeader::FExportHeader(uint16 InVersion,uint32 InTransactionId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857210)

<a id="sym-857636"></a>

## UE::CaptureManager::FExportHeader::FExportHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 24 · prototype

```
UE::CaptureManager::FExportHeader::FExportHeader(const FExportHeader & InOther)
```

Явное объявление · строки 24–24

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857637"></a>

## UE::CaptureManager::FExportHeader::FExportHeader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 25 · prototype

```
UE::CaptureManager::FExportHeader::FExportHeader(FExportHeader && InOther)
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857638"></a>

## UE::CaptureManager::FExportHeader::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 27 · prototype

```
FExportHeader & UE::CaptureManager::FExportHeader::operator =(const FExportHeader & InOther)
```

Явное объявление · строки 27–27

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857639"></a>

## UE::CaptureManager::FExportHeader::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 28 · prototype

```
FExportHeader & UE::CaptureManager::FExportHeader::operator =(FExportHeader && InOther)
```

Явное объявление · строки 28–28

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857640"></a>

## UE::CaptureManager::FExportHeader::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 30 · prototype

```
TProtocolResult<FExportHeader> UE::CaptureManager::FExportHeader::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0858.md#sym-857211)

<a id="sym-857641"></a>

## UE::CaptureManager::FExportHeader::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 31 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportHeader::Serialize(const FExportHeader & InHeader,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0858.md#sym-857212)

<a id="sym-857642"></a>

## UE::CaptureManager::FExportHeader::GetVersion

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 33 · prototype

```
uint16 UE::CaptureManager::FExportHeader::GetVersion() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857213)

<a id="sym-857643"></a>

## UE::CaptureManager::FExportHeader::GetTransactionId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Communication/ExportHeader.h, строка 34 · prototype

```
uint32 UE::CaptureManager::FExportHeader::GetTransactionId() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857214)

<a id="sym-857644"></a>

## UE::CaptureManager::FExportTaskStopToken::FExportTaskStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 19 · prototype

```
UE::CaptureManager::FExportTaskStopToken::FExportTaskStopToken()
```

[Разбор связанной реализации](symbols-0858.md#sym-857215)

<a id="sym-857645"></a>

## UE::CaptureManager::FExportTaskStopToken::Cancel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 21 · prototype

```
void UE::CaptureManager::FExportTaskStopToken::Cancel()
```

[Разбор связанной реализации](symbols-0858.md#sym-857216)

<a id="sym-857646"></a>

## UE::CaptureManager::FExportTaskStopToken::IsCanceled

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 22 · prototype

```
bool UE::CaptureManager::FExportTaskStopToken::IsCanceled()
```

[Разбор связанной реализации](symbols-0858.md#sym-857217)

<a id="sym-857647"></a>

## UE::CaptureManager::FExportClient::FExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 39 · prototype

```
UE_API UE::CaptureManager::FExportClient::FExportClient(FString InServerIp,const uint16 InExportPort)
```

[Разбор связанной реализации](symbols-0858.md#sym-857218)

<a id="sym-857648"></a>

## UE::CaptureManager::FExportClient::~FExportClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 40 · prototype

```
UE_API UE::CaptureManager::FExportClient::~FExportClient()
```

[Разбор связанной реализации](symbols-0858.md#sym-857219)

<a id="sym-857649"></a>

## UE::CaptureManager::FExportClient::ExportTakeFiles

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 42 · prototype

```
UE_API FTaskId UE::CaptureManager::FExportClient::ExportTakeFiles(FString InTakeName,FTakeFileArray InTakeFileArray,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0858.md#sym-857220)

<a id="sym-857650"></a>

## UE::CaptureManager::FExportClient::ExportFiles

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 43 · prototype

```
UE_API FTaskId UE::CaptureManager::FExportClient::ExportFiles(TMap<FString,FTakeFileArray> InTakesFilesMap,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0858.md#sym-857221)

<a id="sym-857651"></a>

## UE::CaptureManager::FExportClient::AbortExport

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 45 · prototype

```
UE_API void UE::CaptureManager::FExportClient::AbortExport(const FTaskId InTaskId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857222)

<a id="sym-857652"></a>

## UE::CaptureManager::FExportClient::AbortAllExports

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 46 · prototype

```
UE_API void UE::CaptureManager::FExportClient::AbortAllExports()
```

[Разбор связанной реализации](symbols-0858.md#sym-857223)

<a id="sym-857653"></a>

## UE::CaptureManager::FExportClient::StartExport

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 50 · prototype

```
UE_API FTaskId UE::CaptureManager::FExportClient::StartExport(FExportTakeTask::FExportContexts InContexts,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0858.md#sym-857224)

<a id="sym-857654"></a>

## UE::CaptureManager::FExportClient::OnTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 52 · prototype

```
UE_API void UE::CaptureManager::FExportClient::OnTask(TUniquePtr<FExportTakeTask> InTask)
```

[Разбор связанной реализации](symbols-0858.md#sym-857227)

<a id="sym-857655"></a>

## UE::CaptureManager::FExportClient::OnExportTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 53 · prototype

```
UE_API bool UE::CaptureManager::FExportClient::OnExportTask(TUniquePtr<FExportTakeTask> InTask)
```

[Разбор связанной реализации](symbols-0858.md#sym-857228)

<a id="sym-857656"></a>

## UE::CaptureManager::FExportClient::SendRequests

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 55 · prototype

```
UE_API TProtocolResult<TMap<uint32,TPair<FString,FTakeFile>>> UE::CaptureManager::FExportClient::SendRequests(FExportTakeTask::FExportContexts InContexts)
```

[Разбор связанной реализации](symbols-0858.md#sym-857229)

<a id="sym-857657"></a>

## UE::CaptureManager::FExportClient::ReceiveResponses

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 56 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FExportClient::ReceiveResponses(TMap<uint32,TPair<FString,FTakeFile>> InResponseMap,FBaseStream & InBaseStream)
```

[Разбор связанной реализации](symbols-0858.md#sym-857230)

<a id="sym-857658"></a>

## UE::CaptureManager::FExportClient::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 59 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FExportClient::Start()
```

[Разбор связанной реализации](symbols-0858.md#sym-857225)

<a id="sym-857659"></a>

## UE::CaptureManager::FExportClient::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportClient.h, строка 60 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FExportClient::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857226)

<a id="sym-857660"></a>

## UE::CaptureManager::FExportTakeTask::FExportTakeTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 32 · prototype

```
UE::CaptureManager::FExportTakeTask::FExportTakeTask(FExportContexts InExportContexts,TUniquePtr<FBaseStream> InStream)
```

[Разбор связанной реализации](symbols-0858.md#sym-857231)

<a id="sym-857661"></a>

## UE::CaptureManager::FExportTaskExecutor::~FExportTaskExecutor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 42 · prototype

```
UE::CaptureManager::FExportTaskExecutor::~FExportTaskExecutor()
```

Явное объявление · строки 42–42

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857662"></a>

## UE::CaptureManager::FExportTaskExecutor::OnTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 44 · prototype

```
void UE::CaptureManager::FExportTaskExecutor::OnTask(TUniquePtr<FExportTakeTask> InTask)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857663"></a>

## UE::CaptureManager::FExportQueue::FExportQueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 52 · prototype

```
UE::CaptureManager::FExportQueue::FExportQueue()
```

[Разбор связанной реализации](symbols-0858.md#sym-857232)

<a id="sym-857664"></a>

## UE::CaptureManager::FExportQueue::~FExportQueue

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 53 · prototype

```
UE::CaptureManager::FExportQueue::~FExportQueue()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857665"></a>

## UE::CaptureManager::FExportQueue::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 55 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportQueue::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

[Разбор связанной реализации](symbols-0858.md#sym-857233)

<a id="sym-857666"></a>

## UE::CaptureManager::FExportQueue::Pop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 56 · prototype

```
TUniquePtr<FExportTakeTask> UE::CaptureManager::FExportQueue::Pop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857234)

<a id="sym-857667"></a>

## UE::CaptureManager::FExportQueue::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 58 · prototype

```
TProtocolResult<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportQueue::Remove(uint32 InTaskId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857235)

<a id="sym-857668"></a>

## UE::CaptureManager::FExportQueue::IsEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 60 · prototype

```
bool UE::CaptureManager::FExportQueue::IsEmpty() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857236)

<a id="sym-857669"></a>

## UE::CaptureManager::FExportQueue::GetAndEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 62 · prototype

```
TArray<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportQueue::GetAndEmpty()
```

[Разбор связанной реализации](symbols-0858.md#sym-857237)

<a id="sym-857670"></a>

## UE::CaptureManager::FExportWorker::FExportWorker

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 75 · prototype

```
UE::CaptureManager::FExportWorker::FExportWorker(FExportTaskExecutor & InClient)
```

[Разбор связанной реализации](symbols-0858.md#sym-857238)

<a id="sym-857671"></a>

## UE::CaptureManager::FExportWorker::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 78 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportWorker::Add(const uint32 InTaskId,TUniquePtr<FExportTakeTask> InElement)
```

[Разбор связанной реализации](symbols-0858.md#sym-857240)

<a id="sym-857672"></a>

## UE::CaptureManager::FExportWorker::Remove

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 79 · prototype

```
TProtocolResult<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportWorker::Remove(uint32 InTaskId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857241)

<a id="sym-857673"></a>

## UE::CaptureManager::FExportWorker::IsEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 81 · prototype

```
bool UE::CaptureManager::FExportWorker::IsEmpty() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857242)

<a id="sym-857674"></a>

## UE::CaptureManager::FExportWorker::GetAndEmpty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 83 · prototype

```
TArray<TUniquePtr<FExportTakeTask>> UE::CaptureManager::FExportWorker::GetAndEmpty()
```

[Разбор связанной реализации](symbols-0858.md#sym-857243)

<a id="sym-857675"></a>

## UE::CaptureManager::FExportWorker::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 87 · prototype

```
uint32 UE::CaptureManager::FExportWorker::Run()
```

[Разбор связанной реализации](symbols-0858.md#sym-857244)

<a id="sym-857676"></a>

## UE::CaptureManager::FExportWorker::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 88 · prototype

```
void UE::CaptureManager::FExportWorker::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857245)

<a id="sym-857677"></a>

## UE::CaptureManager::FBaseStream::FBaseStream

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 103 · prototype

```
UE::CaptureManager::FBaseStream::FBaseStream()
```

Явное объявление · строки 103–103

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857678"></a>

## UE::CaptureManager::FBaseStream::~FBaseStream

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 104 · prototype

```
UE::CaptureManager::FBaseStream::~FBaseStream()
```

Явное объявление · строки 104–104

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857679"></a>

## UE::CaptureManager::FBaseStream::StartFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 106 · prototype

```
TProtocolResult<void> UE::CaptureManager::FBaseStream::StartFile(const FString & InTakeName,const FString & InFileName)
```

Явное объявление · строки 106–106

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857680"></a>

## UE::CaptureManager::FBaseStream::ProcessData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 107 · prototype

```
TProtocolResult<void> UE::CaptureManager::FBaseStream::ProcessData(const FString & InTakeName,const FString & InFileName,const TConstArrayView<uint8> & InData)
```

Явное объявление · строки 107–107

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857681"></a>

## UE::CaptureManager::FBaseStream::FinishFile

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 108 · prototype

```
TProtocolResult<void> UE::CaptureManager::FBaseStream::FinishFile(const FString & InTakeName,const FString & InFileName,const TStaticArray<uint8,16> & InHash)
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857682"></a>

## UE::CaptureManager::FBaseStream::Finalize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/ExportWorker.h, строка 110 · prototype

```
void UE::CaptureManager::FBaseStream::Finalize(TProtocolResult<void> InResult)
```

Явное объявление · строки 110–110

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857683"></a>

## UE::CaptureManager::FExportRequest::FExportRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 14 · prototype

```
UE::CaptureManager::FExportRequest::FExportRequest()
```

Явное объявление · строки 14–14

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857684"></a>

## UE::CaptureManager::FExportRequest::FExportRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 15 · prototype

```
UE::CaptureManager::FExportRequest::FExportRequest(FString InTakeName,FString InFileName,uint64 InOffset)
```

[Разбор связанной реализации](symbols-0858.md#sym-857246)

<a id="sym-857685"></a>

## UE::CaptureManager::FExportRequest::FExportRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 17 · prototype

```
UE::CaptureManager::FExportRequest::FExportRequest(const FExportRequest & InOther)
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857686"></a>

## UE::CaptureManager::FExportRequest::FExportRequest

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 18 · prototype

```
UE::CaptureManager::FExportRequest::FExportRequest(FExportRequest && InOther)
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857687"></a>

## UE::CaptureManager::FExportRequest::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 20 · prototype

```
FExportRequest & UE::CaptureManager::FExportRequest::operator =(const FExportRequest & InOther)
```

Явное объявление · строки 20–20

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857688"></a>

## UE::CaptureManager::FExportRequest::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 21 · prototype

```
FExportRequest & UE::CaptureManager::FExportRequest::operator =(FExportRequest && InOther)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857689"></a>

## UE::CaptureManager::FExportRequest::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 23 · prototype

```
TProtocolResult<FExportRequest> UE::CaptureManager::FExportRequest::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0858.md#sym-857247)

<a id="sym-857690"></a>

## UE::CaptureManager::FExportRequest::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 24 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportRequest::Serialize(const FExportRequest & InRequest,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0858.md#sym-857248)

<a id="sym-857691"></a>

## UE::CaptureManager::FExportRequest::GetTakeName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 26 · prototype

```
const FString & UE::CaptureManager::FExportRequest::GetTakeName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857249)

<a id="sym-857692"></a>

## UE::CaptureManager::FExportRequest::GetFileName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 27 · prototype

```
const FString & UE::CaptureManager::FExportRequest::GetFileName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857250)

<a id="sym-857693"></a>

## UE::CaptureManager::FExportRequest::GetOffset

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportRequest.h, строка 28 · prototype

```
uint64 UE::CaptureManager::FExportRequest::GetOffset() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857251)

<a id="sym-857694"></a>

## UE::CaptureManager::FExportResponse::FExportResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 26 · prototype

```
UE::CaptureManager::FExportResponse::FExportResponse(EStatus InStatus,uint64 InLength)
```

[Разбор связанной реализации](symbols-0858.md#sym-857252)

<a id="sym-857695"></a>

## UE::CaptureManager::FExportResponse::FExportResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 28 · prototype

```
UE::CaptureManager::FExportResponse::FExportResponse(const FExportResponse & InOther)
```

Явное объявление · строки 28–28

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857696"></a>

## UE::CaptureManager::FExportResponse::FExportResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 29 · prototype

```
UE::CaptureManager::FExportResponse::FExportResponse(FExportResponse && InOther)
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857697"></a>

## UE::CaptureManager::FExportResponse::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 31 · prototype

```
FExportResponse & UE::CaptureManager::FExportResponse::operator =(const FExportResponse & InOther)
```

Явное объявление · строки 31–31

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857698"></a>

## UE::CaptureManager::FExportResponse::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 32 · prototype

```
FExportResponse & UE::CaptureManager::FExportResponse::operator =(FExportResponse && InOther)
```

Явное объявление · строки 32–32

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857699"></a>

## UE::CaptureManager::FExportResponse::Deserialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 34 · prototype

```
TProtocolResult<FExportResponse> UE::CaptureManager::FExportResponse::Deserialize(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0858.md#sym-857253)

<a id="sym-857700"></a>

## UE::CaptureManager::FExportResponse::DeserializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 35 · prototype

```
TProtocolResult<TStaticArray<uint8,16>> UE::CaptureManager::FExportResponse::DeserializeHash(ITcpSocketReader & InReader)
```

[Разбор связанной реализации](symbols-0858.md#sym-857254)

<a id="sym-857701"></a>

## UE::CaptureManager::FExportResponse::Serialize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 37 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportResponse::Serialize(const FExportResponse & InResponse,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0858.md#sym-857255)

<a id="sym-857702"></a>

## UE::CaptureManager::FExportResponse::SerializeHash

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 38 · prototype

```
TProtocolResult<void> UE::CaptureManager::FExportResponse::SerializeHash(const TStaticArray<uint8,16> & InHash,ITcpSocketWriter & InWriter)
```

[Разбор связанной реализации](symbols-0858.md#sym-857256)

<a id="sym-857703"></a>

## UE::CaptureManager::FExportResponse::GetStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 40 · prototype

```
EStatus UE::CaptureManager::FExportResponse::GetStatus() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857257)

<a id="sym-857704"></a>

## UE::CaptureManager::FExportResponse::GetLength

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 41 · prototype

```
uint64 UE::CaptureManager::FExportResponse::GetLength() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857258)

<a id="sym-857705"></a>

## UE::CaptureManager::FExportResponse::FExportResponse

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 45 · prototype

```
UE::CaptureManager::FExportResponse::FExportResponse()
```

Явное объявление · строки 45–45

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857706"></a>

## UE::CaptureManager::FExportResponse::ToStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 47 · prototype

```
EStatus UE::CaptureManager::FExportResponse::ToStatus(uint8 InStatus)
```

[Разбор связанной реализации](symbols-0858.md#sym-857259)

<a id="sym-857707"></a>

## UE::CaptureManager::FExportResponse::FromStatus

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/ExportClient/Messages/ExportResponse.h, строка 48 · prototype

```
uint8 UE::CaptureManager::FExportResponse::FromStatus(EStatus InStatus)
```

[Разбор связанной реализации](symbols-0858.md#sym-857260)

<a id="sym-857708"></a>

## UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Utility/Definitions.h, строка 12 · prototype

```
UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN(LogCPSControlMessenger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-857709"></a>

## UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Utility/Definitions.h, строка 13 · prototype

```
UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN(LogCPSControlCommunication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-857710"></a>

## UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Utility/Definitions.h, строка 14 · prototype

```
UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN(LogCPSDiscoveryMessenger,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-857711"></a>

## UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Utility/Definitions.h, строка 15 · prototype

```
UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN(LogCPSDiscoveryCommunication,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-857712"></a>

## UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureProtocolStack/Public/Utility/Definitions.h, строка 16 · prototype

```
UE::CaptureManager::DECLARE_LOG_CATEGORY_EXTERN(LogCPSExportHandler,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

<a id="sym-857713"></a>

## UE::CaptureManager::FProcessRunner::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Internal/ProcessRunner/ProcessRunner.h, строка 28 · prototype

```
FProcessRunnerResult UE::CaptureManager::FProcessRunner::Run(const FString & InProcessPath,const FString & InProcessArguments,const FStopToken * InStopToken=nullptr,const TOptional<int32> InTimeoutSeconds=TOptional<int32> ())
```

[Разбор связанной реализации](symbols-0858.md#sym-857844)

<a id="sym-857714"></a>

## UE::CaptureManager::FProcessRunner::ReadPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Internal/ProcessRunner/ProcessRunner.h, строка 35 · prototype

```
TArray<uint8> UE::CaptureManager::FProcessRunner::ReadPipe(void * InPipe)
```

[Разбор связанной реализации](symbols-0858.md#sym-857845)

<a id="sym-857715"></a>

## UE::CaptureManager::FProcessRunner::DrainPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Internal/ProcessRunner/ProcessRunner.h, строка 36 · prototype

```
TArray<uint8> UE::CaptureManager::FProcessRunner::DrainPipe(void * InPipe)
```

[Разбор связанной реализации](symbols-0858.md#sym-857846)

<a id="sym-857716"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Asset/CaptureAssetSanitization.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureUtilsAssetValidation,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-857717"></a>

## UE::CaptureManager::Private::Sanitize

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Asset/CaptureAssetSanitization.cpp, строка 15 · function

```
void UE::CaptureManager::Private::Sanitize(FString & OutPath,const FString & InInvalidChars,const FString::ElementType InReplaceWith)
```

AST · строки 15–31

```
18 Объявляет — FText OutError;
19 Если (FName::IsValidXName(OutPath, InInvalidChars, &OutError))
21   Завершает вызов без значения
23 Вызывает UE_LOGF(LogCaptureUtilsAssetValidation, Display, "%ls", *OutError.ToString())
25 Перебор — for (const FString::ElementType& InvalidChar : InInvalidChars)
27   Вызывает OutPath.ReplaceCharInline(InvalidChar, InReplaceWith, ESearchCase::CaseSensitive)
30 Вызывает UE_LOGF(LogCaptureUtilsAssetValidation, Display, "Sanitized path: %ls", *OutPath)
```

<a id="sym-857718"></a>

## UE::CaptureManager::SanitizePackagePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Asset/CaptureAssetSanitization.cpp, строка 38 · function

```
void UE::CaptureManager::SanitizePackagePath(FString & OutPath,const FString::ElementType InReplaceWith)
```

AST с фрагментами · строки 38–42

```
40 Вызывает FPaths::RemoveDuplicateSlashes(OutPath)
41 Возвращает Private::Sanitize(OutPath, INVALID_OBJECTPATH_CHARACTERS INVALID_LONGPACKAGE_CHARACTERS, InReplaceWith)
```

<a id="sym-857719"></a>

## UE::CaptureManager::SanitizeAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Asset/CaptureAssetSanitization.cpp, строка 44 · function

```
void UE::CaptureManager::SanitizeAssetName(FString & OutPath,const FString::ElementType InReplaceWith)
```

Возвращает результат Private::Sanitize с аргументами OutPath, INVALID_OBJECTNAME_CHARACTERS, InReplaceWith. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 44–47

```
46 Возвращает Private::Sanitize(OutPath, INVALID_OBJECTNAME_CHARACTERS, InReplaceWith)
```

<a id="sym-857720"></a>

## UE::CaptureManager::FCallbackSynchronizer::FCallbackSynchronizer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CallbackSynchronizer.cpp, строка 8 · prototype

```
UE::CaptureManager::FCallbackSynchronizer::FCallbackSynchronizer()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857721"></a>

## UE::CaptureManager::FCallbackSynchronizer::~FCallbackSynchronizer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CallbackSynchronizer.cpp, строка 10 · function

```
UE::CaptureManager::FCallbackSynchronizer::~FCallbackSynchronizer()
```

Передаёт управление check с аргументами Counter == 0. Сам вызов записан как отдельная инструкция.

AST · строки 10–13

```
12 Вызывает check(Counter == 0)
```

<a id="sym-857722"></a>

## UE::CaptureManager::FCallbackSynchronizer::AfterAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CallbackSynchronizer.cpp, строка 15 · function

```
void UE::CaptureManager::FCallbackSynchronizer::AfterAll(FAfterAllDelegate InAfterAllDelegate,bool bExecuteIfCounterZero)
```

AST · строки 15–23

```
17 Записывает в AfterAllDelegate значение MoveTemp(InAfterAllDelegate)
19 Если (Counter == 0 && bExecuteIfCounterZero)
21   Вызывает AfterAllDelegate.ExecuteIfBound()
```

<a id="sym-857723"></a>

## UE::CaptureManager::FCallbackSynchronizer::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CallbackSynchronizer.cpp, строка 25 · function

```
TSharedPtr<FCallbackSynchronizer> UE::CaptureManager::FCallbackSynchronizer::Create()
```

AST · строки 25–28

```
27 Возвращает MakeShared<FCallbackSynchronizer>()
```

<a id="sym-857724"></a>

## UE::CaptureManager::FCallbackSynchronizer::Decrease

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CallbackSynchronizer.cpp, строка 30 · function

```
void UE::CaptureManager::FCallbackSynchronizer::Decrease()
```

AST · строки 30–36

```
32 Если (--Counter == 0)
34   Вызывает AfterAllDelegate.ExecuteIfBound()
```

<a id="sym-857725"></a>

## UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 8 · function

```
UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager()
```

AST · строки 8–11

```
9 Инициализирует — : FCaptureTimerManager(IdealTimeResolution)
10 Пустое тело функции.
```

<a id="sym-857726"></a>

## UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 13 · function

```
UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager(const float Resolution)
```

AST · строки 13–17

```
15 Записывает в Runnable значение MakeUnique<FTimerManagerRunnable>(this, Resolution)
16 Вызывает Thread.Reset(FRunnableThread::Create(Runnable.Get(), TEXT("Timer Manager"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-857727"></a>

## UE::CaptureManager::FCaptureTimerManager::~FCaptureTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 19 · function

```
UE::CaptureManager::FCaptureTimerManager::~FCaptureTimerManager()
```

AST · строки 19–25

```
21 Вызывает Thread->Kill(true)
23 Записывает в Thread значение nullptr
24 Записывает в Runnable значение nullptr
```

<a id="sym-857728"></a>

## UE::CaptureManager::FCaptureTimerManager::AddTimer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 27 · function

```
FCaptureTimerManager::FTimerHandle UE::CaptureManager::FCaptureTimerManager::AddTimer(FTimerDelegate InDelegate,float InRate,bool InbLoop,float InFirstDelay)
```

AST · строки 27–39

```
29 Объявляет — FCaptureTimerManager::FTimerHandle Handle = Ticker.AddTicker(TEXT("Timer"), InRate, [InbLoop, Delegate = MoveTemp(InDelegate)](float InDelay) { Delegate.Execute(); return InbLoop; });
36 Обновляет Handle.Pin()->FireTime операцией -= с InRate - InFirstDelay
38 Возвращает Handle
```

<a id="sym-857729"></a>

## UE::CaptureManager::FCaptureTimerManager::AddTimer::__anon811fd4c40102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 30 · function

```
UE::CaptureManager::FCaptureTimerManager::AddTimer::__anon811fd4c40102(float InDelay)
```

Лямбда AST · строки 30–34

```
29 Захват лямбды — [InbLoop, Delegate = MoveTemp(InDelegate)]
31 Вызывает Delegate.Execute()
33 Возвращает InbLoop
```

<a id="sym-857730"></a>

## UE::CaptureManager::FCaptureTimerManager::RemoveTimer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 41 · function

```
void UE::CaptureManager::FCaptureTimerManager::RemoveTimer(FTimerHandle Handle)
```

AST · строки 41–44

```
43 Вызывает Ticker.RemoveTicker(MoveTemp(Handle))
```

<a id="sym-857731"></a>

## UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::FTimerManagerRunnable

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 46 · function

```
UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::FTimerManagerRunnable(FCaptureTimerManager * InOwner,const float InResolution)
```

Границы Ctags · строки 46–50

```
49 Пустое тело функции.
```

<a id="sym-857732"></a>

## UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 52 · function

```
uint32 UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Run()
```

Границы Ctags · строки 52–71

```
54 Объявляет — double LastTime = FPlatformTime::Seconds();
56 Цикл с условием — while (bShouldRun.load())
58   Объявляет — const double CurrentTime = FPlatformTime::Seconds();
59   Объявляет — const double DeltaTime = CurrentTime - LastTime;
61   Вызывает Owner->Ticker.Tick(DeltaTime)
63   Вызывает FPlatformProcess::Sleep(FMath::Max<float>(0.0f, IdealTimeResolution - (FPlatformTime::Seconds() - LastTime)))
65   Записывает в LastTime значение CurrentTime
68 Вызывает Owner->Ticker.Reset()
70 Возвращает 0
```

<a id="sym-857733"></a>

## UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/CaptureTimerManager.cpp, строка 73 · function

```
void UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Stop()
```

Передаёт управление bShouldRun.store с аргументами false. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 73–76

```
75 Вызывает bShouldRun.store(false)
```

<a id="sym-857734"></a>

## UE::CaptureManager::FCaptureEvent::FCaptureEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Event.cpp, строка 9 · function

```
UE::CaptureManager::FCaptureEvent::FCaptureEvent(FString InName)
```

AST · строки 9–11

```
9 Инициализирует — : Name(MoveTemp(InName))
10 Пустое тело функции.
```

<a id="sym-857735"></a>

## UE::CaptureManager::FCaptureEvent::GetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Event.cpp, строка 13 · function

```
const FString & UE::CaptureManager::FCaptureEvent::GetName() const
```

Границы Ctags · строки 13–16

```
15 Возвращает Name
```

<a id="sym-857736"></a>

## UE::CaptureManager::FCaptureEvent::~FCaptureEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Event.cpp, строка 18 · prototype

```
UE::CaptureManager::FCaptureEvent::~FCaptureEvent()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857737"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::~FCaptureEventSourceBase

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.cpp, строка 8 · prototype

```
UE::CaptureManager::Private::FCaptureEventSourceBase::~FCaptureEventSourceBase()
```

Явное объявление · строки 8–8

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857738"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::GetAvailableEvents

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.cpp, строка 10 · function

```
TArray<FString> UE::CaptureManager::Private::FCaptureEventSourceBase::GetAvailableEvents() const
```

AST · строки 10–16

```
12 Объявляет — TArray<FString> Keys;
13 Объявляет — FRWScopeLock Guard(HandlersLock, FRWScopeLockType::SLT_ReadOnly);
14 Вызывает EventToHandlersMap.GetKeys(Keys)
15 Возвращает Keys
```

<a id="sym-857739"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::SubscribeToEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.cpp, строка 18 · function

```
void UE::CaptureManager::Private::FCaptureEventSourceBase::SubscribeToEvent(const FString & InEventName,FCaptureEventHandler InHandler)
```

AST · строки 18–24

```
20 Объявляет — FRWScopeLock Guard(HandlersLock, FRWScopeLockType::SLT_Write);
21 Объявляет — FHandlers* Handlers = EventToHandlersMap.Find(InEventName);
22 Вызывает check(Handlers != nullptr)
23 Вызывает Handlers->AddLambda(MoveTemp(InHandler))
```

<a id="sym-857740"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::UnsubscribeAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.cpp, строка 26 · function

```
void UE::CaptureManager::Private::FCaptureEventSourceBase::UnsubscribeAll()
```

AST · строки 26–33

```
28 Объявляет — FRWScopeLock Guard(HandlersLock, FRWScopeLockType::SLT_Write);
29 Перебор — for (TPair<FString, FHandlers>& EventHandlersPair : EventToHandlersMap)
31   Вызывает EventHandlersPair.Value.Clear()
```

<a id="sym-857741"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::RegisterEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.cpp, строка 35 · function

```
void UE::CaptureManager::Private::FCaptureEventSourceBase::RegisterEvent(const FString & InEventName)
```

AST · строки 35–40

```
37 Объявляет — FRWScopeLock Guard(HandlersLock, FRWScopeLockType::SLT_Write);
38 Вызывает check(EventToHandlersMap.Find(InEventName) == nullptr)
39 Вызывает EventToHandlersMap.Add({ InEventName, FHandlers{} })
```

<a id="sym-857742"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::PublishEventInternal

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.cpp, строка 42 · function

```
void UE::CaptureManager::Private::FCaptureEventSourceBase::PublishEventInternal(TSharedPtr<const FCaptureEvent> InEvent) const
```

AST · строки 42–48

```
44 Объявляет — FRWScopeLock Guard(HandlersLock, FRWScopeLockType::SLT_ReadOnly);
45 Объявляет — const FHandlers* Handlers = EventToHandlersMap.Find(InEvent->GetName());
46 Вызывает check(Handlers != nullptr)
47 Вызывает Handlers->Broadcast(InEvent)
```

<a id="sym-857743"></a>

## UE::CaptureManager::FTestCaptureEvent::FTestCaptureEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 19 · function

```
UE::CaptureManager::FTestCaptureEvent::FTestCaptureEvent(const FString & InName,int InValue)
```

AST · строки 19–21

```
19 Инициализирует — : FCaptureEvent(InName), Value(InValue)
20 Пустое тело функции.
```

<a id="sym-857744"></a>

## UE::CaptureManager::FTestCaptureEventSource::FTestCaptureEventSource

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 28 · function

```
UE::CaptureManager::FTestCaptureEventSource::FTestCaptureEventSource(const TArray<FString> & InEventsToRegister)
```

AST · строки 28–34

```
30 Перебор — for (const FString& EventName : InEventsToRegister)
32   Вызывает RegisterEvent(EventName)
```

<a id="sym-857745"></a>

## UE::CaptureManager::FTestCaptureEventSource::DoPublish

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 36 · function

```
void UE::CaptureManager::FTestCaptureEventSource::DoPublish(const FString & InName,int InValue)
```

AST · строки 36–39

```
38 Вызывает PublishEvent<FTestCaptureEvent>(InName, InValue)
```

<a id="sym-857746"></a>

## UE::CaptureManager::END_DEFINE_SPEC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 42 · function

```
UE::CaptureManager::END_DEFINE_SPEC(FCaptureEventSourceTest)
```

Границы Ctags · строки 42–141

```
46 Вызывает Describe("GetAvailableEvents()", [this]() { It("should return the list of registered events", [this]() { TArray<FString> EventsToRegister = { "TestEvent1", "TestEvent2", "TestEvent3" }; FTestCaptureEventSource EventSource{ EventsToRegister }; TArray<FString> AvailableEvents = EventSource.GetAvailableEvents(); AvailableEvents.Sort(); UTEST_EQUAL("List of available events matches the expected list of event names", AvailableEvents, EventsToRegister); return true; }); })
60 Вызывает Describe("PublishEvent()", [this]() { It("should publish event to handlers registered to the event and not publish to others", [this]() { constexpr int ExpectedEventValue = 5; TArray<FString> EventsToRegister = { "TestEvent1", "TestEvent2" }; FTestCaptureEventSource EventSource{ EventsToRegister }; bool IsExpectedCalled = false; bool DidChecksPass = false; FCaptureEventHandler ExpectedHandler([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsExpectedCalled = true; // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread); bool IsUnexpectedCalled = false; FCaptureEventHandler UnexpectedHandler([&](TSharedPtr<const FCaptureEvent> InEvent) { IsUnexpectedCalled = true; }, EDelegateExecutionThread::InternalThread); EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(ExpectedHandler)); EventSource.SubscribeToEvent(EventsToRegister[1], MoveTemp(UnexpectedHandler)); EventSource.DoPublish(EventsToRegister[0], ExpectedEventValue); UTEST_TRUE("Registered handler was invoked", IsExpectedCalled); UTEST_TRUE("Received event should be the published one and should have the expected value", DidChecksPass); UTEST_FALSE("Handler registered to other event was not invoked", IsUnexpectedCalled); return true; }); It("should publish event to all registered handlers with all handlers sharing the same event instance", [this]() { constexpr int ExpectedEventValue = 6; TArray<FString> EventsToRegister = { "TestEvent1" }; FTestCaptureEventSource EventSource{ EventsToRegister }; bool IsHandler1Called = false; bool DidChecksPass1 = false; const FCaptureEvent* EventPtr1 = nullptr; FCaptureEventHandler Handler1([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass1 = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsHandler1Called = true; EventPtr1 = InEvent.Get(); // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread); bool IsHandler2Called = false; bool DidChecksPass2 = false; const FCaptureEvent* EventPtr2 = nullptr; FCaptureEventHandler Handler2([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass2 = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsHandler2Called = true; EventPtr2 = InEvent.Get(); // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread); EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(Handler1)); EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(Handler2)); EventSource.DoPublish(EventsToRegister[0], ExpectedEventValue); UTEST_TRUE("Registered handlers were invoked", IsHandler1Called && (IsHandler1Called == IsHandler2Called)); UTEST_TRUE("Received event should be the published one and should have the expected value", DidChecksPass1 && (DidChecksPass1 == DidChecksPass2)); UTEST_TRUE("The published event was shared amongst handlers", EventPtr1 && (EventPtr1 == EventPtr2)); return true; }); })
```

<a id="sym-857747"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 47 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10102()
```

Лямбда AST · строки 47–58

```
46 Захват лямбды — [this]
48 Вызывает It("should return the list of registered events", [this]() { TArray<FString> EventsToRegister = { "TestEvent1", "TestEvent2", "TestEvent3" }; FTestCaptureEventSource EventSource{ EventsToRegister }; TArray<FString> AvailableEvents = EventSource.GetAvailableEvents(); AvailableEvents.Sort(); UTEST_EQUAL("List of available events matches the expected list of event names", AvailableEvents, EventsToRegister); return true; })
```

<a id="sym-857748"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10102::__anon977f30f10202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 49 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10102::__anon977f30f10202()
```

Лямбда AST · строки 49–57

```
48 Захват лямбды — [this]
50 Объявляет — TArray<FString> EventsToRegister = { "TestEvent1", "TestEvent2", "TestEvent3" };
51 Объявляет — FTestCaptureEventSource EventSource{ EventsToRegister };
52 Объявляет — TArray<FString> AvailableEvents = EventSource.GetAvailableEvents();
53 Вызывает AvailableEvents.Sort()
54 Вызывает UTEST_EQUAL("List of available events matches the expected list of event names", AvailableEvents, EventsToRegister)
56 Возвращает true
```

<a id="sym-857749"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 61 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302()
```

Лямбда AST · строки 61–140

```
60 Захват лямбды — [this]
62 Вызывает It("should publish event to handlers registered to the event and not publish to others", [this]() { constexpr int ExpectedEventValue = 5; TArray<FString> EventsToRegister = { "TestEvent1", "TestEvent2" }; FTestCaptureEventSource EventSource{ EventsToRegister }; bool IsExpectedCalled = false; bool DidChecksPass = false; FCaptureEventHandler ExpectedHandler([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsExpectedCalled = true; // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread); bool IsUnexpectedCalled = false; FCaptureEventHandler UnexpectedHandler([&](TSharedPtr<const FCaptureEvent> InEvent) { IsUnexpectedCalled = true; }, EDelegateExecutionThread::InternalThread); EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(ExpectedHandler)); EventSource.SubscribeToEvent(EventsToRegister[1], MoveTemp(UnexpectedHandler)); EventSource.DoPublish(EventsToRegister[0], ExpectedEventValue); UTEST_TRUE("Registered handler was invoked", IsExpectedCalled); UTEST_TRUE("Received event should be the published one and should have the expected value", DidChecksPass); UTEST_FALSE("Handler registered to other event was not invoked", IsUnexpectedCalled); return true; })
97 Вызывает It("should publish event to all registered handlers with all handlers sharing the same event instance", [this]() { constexpr int ExpectedEventValue = 6; TArray<FString> EventsToRegister = { "TestEvent1" }; FTestCaptureEventSource EventSource{ EventsToRegister }; bool IsHandler1Called = false; bool DidChecksPass1 = false; const FCaptureEvent* EventPtr1 = nullptr; FCaptureEventHandler Handler1([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass1 = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsHandler1Called = true; EventPtr1 = InEvent.Get(); // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread); bool IsHandler2Called = false; bool DidChecksPass2 = false; const FCaptureEvent* EventPtr2 = nullptr; FCaptureEventHandler Handler2([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass2 = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsHandler2Called = true; EventPtr2 = InEvent.Get(); // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread); EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(Handler1)); EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(Handler2)); EventSource.DoPublish(EventsToRegister[0], ExpectedEventValue); UTEST_TRUE("Registered handlers were invoked", IsHandler1Called && (IsHandler1Called == IsHandler2Called)); UTEST_TRUE("Received event should be the published one and should have the expected value", DidChecksPass1 && (DidChecksPass1 == DidChecksPass2)); UTEST_TRUE("The published event was shared amongst handlers", EventPtr1 && (EventPtr1 == EventPtr2)); return true; })
```

<a id="sym-857750"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10402

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 63 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10402()
```

Лямбда AST · строки 63–95

```
62 Захват лямбды — [this]
64 Объявляет — constexpr int ExpectedEventValue = 5;
65 Объявляет — TArray<FString> EventsToRegister = { "TestEvent1", "TestEvent2" };
66 Объявляет — FTestCaptureEventSource EventSource{ EventsToRegister };
68 Объявляет — bool IsExpectedCalled = false;
69 Объявляет — bool DidChecksPass = false;
70 Объявляет — FCaptureEventHandler ExpectedHandler([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsExpectedCalled = true; // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread);
79 Объявляет — bool IsUnexpectedCalled = false;
80 Объявляет — FCaptureEventHandler UnexpectedHandler([&](TSharedPtr<const FCaptureEvent> InEvent) { IsUnexpectedCalled = true; }, EDelegateExecutionThread::InternalThread);
85 Вызывает EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(ExpectedHandler))
86 Вызывает EventSource.SubscribeToEvent(EventsToRegister[1], MoveTemp(UnexpectedHandler))
88 Вызывает EventSource.DoPublish(EventsToRegister[0], ExpectedEventValue)
90 Вызывает UTEST_TRUE("Registered handler was invoked", IsExpectedCalled)
91 Вызывает UTEST_TRUE("Received event should be the published one and should have the expected value", DidChecksPass)
92 Вызывает UTEST_FALSE("Handler registered to other event was not invoked", IsUnexpectedCalled)
94 Возвращает true
```

<a id="sym-857751"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10402::__anon977f30f10502

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 71 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10402::__anon977f30f10502(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 71–77

```
70 Захват лямбды — [&]
72 Записывает в DidChecksPass значение (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue)
74 Записывает в IsExpectedCalled значение true
```

<a id="sym-857752"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10402::__anon977f30f10602

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 81 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10402::__anon977f30f10602(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 81–83

```
80 Захват лямбды — [&]
82 Записывает в IsUnexpectedCalled значение true
```

<a id="sym-857753"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10702

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 98 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10702()
```

Лямбда AST · строки 98–139

```
97 Захват лямбды — [this]
99 Объявляет — constexpr int ExpectedEventValue = 6;
100 Объявляет — TArray<FString> EventsToRegister = { "TestEvent1" };
101 Объявляет — FTestCaptureEventSource EventSource{ EventsToRegister };
103 Объявляет — bool IsHandler1Called = false;
104 Объявляет — bool DidChecksPass1 = false;
105 Объявляет — const FCaptureEvent* EventPtr1 = nullptr;
106 Объявляет — FCaptureEventHandler Handler1([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass1 = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsHandler1Called = true; EventPtr1 = InEvent.Get(); // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread);
116 Объявляет — bool IsHandler2Called = false;
117 Объявляет — bool DidChecksPass2 = false;
118 Объявляет — const FCaptureEvent* EventPtr2 = nullptr;
119 Объявляет — FCaptureEventHandler Handler2([&](TSharedPtr<const FCaptureEvent> InEvent) { DidChecksPass2 = (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue); IsHandler2Called = true; EventPtr2 = InEvent.Get(); // This needs to run on `InternalThread` because the tests are being run on the game thread so posting // to it and blocking it will just deadlock it. }, EDelegateExecutionThread::InternalThread);
129 Вызывает EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(Handler1))
130 Вызывает EventSource.SubscribeToEvent(EventsToRegister[0], MoveTemp(Handler2))
132 Вызывает EventSource.DoPublish(EventsToRegister[0], ExpectedEventValue)
134 Вызывает UTEST_TRUE("Registered handlers were invoked", IsHandler1Called && (IsHandler1Called == IsHandler2Called))
135 Вызывает UTEST_TRUE("Received event should be the published one and should have the expected value", DidChecksPass1 && (DidChecksPass1 == DidChecksPass2))
136 Вызывает UTEST_TRUE("The published event was shared amongst handlers", EventPtr1 && (EventPtr1 == EventPtr2))
138 Возвращает true
```

<a id="sym-857754"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10702::__anon977f30f10802

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 107 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10702::__anon977f30f10802(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 107–114

```
106 Захват лямбды — [&]
108 Записывает в DidChecksPass1 значение (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue)
110 Записывает в IsHandler1Called значение true
111 Записывает в EventPtr1 значение InEvent.Get()
```

<a id="sym-857755"></a>

## UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10702::__anon977f30f10902

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/EventSourceUtils.spec.cpp, строка 120 · function

```
UE::CaptureManager::END_DEFINE_SPEC::__anon977f30f10302::__anon977f30f10702::__anon977f30f10902(TSharedPtr<const FCaptureEvent> InEvent)
```

Лямбда AST · строки 120–127

```
119 Захват лямбды — [&]
121 Записывает в DidChecksPass2 значение (InEvent->GetName() == EventsToRegister[0]) && (static_cast<const FTestCaptureEvent*>(InEvent.Get())->Value == ExpectedEventValue)
123 Записывает в IsHandler2Called значение true
124 Записывает в EventPtr2 значение InEvent.Get()
```

<a id="sym-857756"></a>

## UE::CaptureManager::CallOnGameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/HelperFunctions.cpp, строка 13 · function

```
void UE::CaptureManager::CallOnGameThread(TFunction<void ()> InFunction)
```

AST · строки 13–31

```
15 Если (IsInGameThread())
17   Вызывает InFunction()
18   Завершает вызов без значения
21 Объявляет — TPromise<void> Promise;
22 Объявляет — TFuture<void> Future = Promise.GetFuture();
24 Вызывает AsyncTask(ENamedThreads::GameThread, [&Promise, &InFunction] { InFunction(); Promise.SetValue(); })
30 Вызывает Future.Wait()
```

<a id="sym-857757"></a>

## UE::CaptureManager::CallOnGameThread::__anonecfc3c6d0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/HelperFunctions.cpp, строка 25 · function

```
UE::CaptureManager::CallOnGameThread::__anonecfc3c6d0102
```

Лямбда AST · строки 25–28

```
24 Захват лямбды — [&Promise, &InFunction]
26 Вызывает InFunction()
27 Вызывает Promise.SetValue()
```

<a id="sym-857758"></a>

## UE::CaptureManager::FStopToken::FStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/StopToken.cpp, строка 13 · function

```
UE::CaptureManager::FStopToken::FStopToken(TWeakPtr<const FSharedState> InSharedState)
```

AST · строки 13–16

```
14 Инициализирует — : SharedStateWeak(MoveTemp(InSharedState))
15 Пустое тело функции.
```

<a id="sym-857759"></a>

## UE::CaptureManager::FStopToken::IsStopRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/StopToken.cpp, строка 18 · function

```
bool UE::CaptureManager::FStopToken::IsStopRequested() const
```

AST · строки 18–26

```
20 Если (TSharedPtr<const FSharedState> SharedState = SharedStateWeak.Pin())
22   Возвращает SharedState->State
25 Возвращает true
```

<a id="sym-857760"></a>

## UE::CaptureManager::FStopRequester::FStopRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/StopToken.cpp, строка 28 · function

```
UE::CaptureManager::FStopRequester::FStopRequester()
```

AST · строки 28–31

```
28 Инициализирует — : SharedState(MakeShared<FSharedState>())
30 Пустое тело функции.
```

<a id="sym-857761"></a>

## UE::CaptureManager::FStopRequester::RequestStop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/StopToken.cpp, строка 33 · function

```
void UE::CaptureManager::FStopRequester::RequestStop()
```

AST · строки 33–37

```
35 Вызывает check(SharedState.IsValid())
36 Записывает в SharedState->State значение true
```

<a id="sym-857762"></a>

## UE::CaptureManager::FStopRequester::IsStopRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/StopToken.cpp, строка 39 · function

```
bool UE::CaptureManager::FStopRequester::IsStopRequested() const
```

AST · строки 39–43

```
41 Вызывает check(SharedState.IsValid())
42 Возвращает SharedState->State
```

<a id="sym-857763"></a>

## UE::CaptureManager::FStopRequester::CreateToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/StopToken.cpp, строка 45 · function

```
FStopToken UE::CaptureManager::FStopRequester::CreateToken() const
```

AST · строки 45–50

```
47 Вызывает check(SharedState.IsValid())
48 Записывает в SharedState->State значение false
49 Возвращает FStopToken(SharedState)
```

<a id="sym-857764"></a>

## UE::CaptureManager::FCancelableAsyncTask::FAsyncTaskInternal::FAsyncTaskInternal

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 15 · function

```
UE::CaptureManager::FCancelableAsyncTask::FAsyncTaskInternal::FAsyncTaskInternal(FStopToken InStopToken,FTaskFunction && InTaskFunction)
```

AST · строки 15–19

```
15 Инициализирует — : StopToken(MoveTemp(InStopToken)), TaskFunction(MoveTemp(InTaskFunction))
18 Вызывает check(TaskFunction != nullptr)
```

<a id="sym-857765"></a>

## UE::CaptureManager::FCancelableAsyncTask::FAsyncTaskInternal::DoWork

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 21 · function

```
void UE::CaptureManager::FCancelableAsyncTask::FAsyncTaskInternal::DoWork()
```

Передаёт управление TaskFunction с аргументами StopToken. Сам вызов записан как отдельная инструкция.

AST · строки 21–24

```
23 Вызывает TaskFunction(StopToken)
```

<a id="sym-857766"></a>

## UE::CaptureManager::FCancelableAsyncTask::FAsyncTaskInternal::GetStatId

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 26 · function

```
TStatId UE::CaptureManager::FCancelableAsyncTask::FAsyncTaskInternal::GetStatId() const
```

Передаёт управление RETURN_QUICK_DECLARE_CYCLE_STAT с аргументами FCancelableAsyncTask_FAsyncTaskInternal, STATGROUP_ThreadPoolAsyncTasks. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает RETURN_QUICK_DECLARE_CYCLE_STAT(FCancelableAsyncTask_FAsyncTaskInternal, STATGROUP_ThreadPoolAsyncTasks)
```

<a id="sym-857767"></a>

## UE::CaptureManager::FCancelableAsyncTask::FCancelableAsyncTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 36 · function

```
UE::CaptureManager::FCancelableAsyncTask::FCancelableAsyncTask(FTaskFunction InTaskFunction)
```

AST · строки 36–39

```
36 Инициализирует — : AsyncTask(MakeUnique<FAsyncTask<FAsyncTaskInternal>>(StopRequester.CreateToken(), MoveTemp(InTaskFunction)))
38 Пустое тело функции.
```

<a id="sym-857768"></a>

## UE::CaptureManager::FCancelableAsyncTask::~FCancelableAsyncTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 41 · function

```
UE::CaptureManager::FCancelableAsyncTask::~FCancelableAsyncTask()
```

AST · строки 41–45

```
43 Вызывает Cancel()
44 Вызывает AsyncTask->EnsureCompletion()
```

<a id="sym-857769"></a>

## UE::CaptureManager::FCancelableAsyncTask::IsDone

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 47 · function

```
bool UE::CaptureManager::FCancelableAsyncTask::IsDone()
```

Возвращает результат AsyncTask->IsDone без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 47–50

```
49 Возвращает AsyncTask->IsDone()
```

<a id="sym-857770"></a>

## UE::CaptureManager::FCancelableAsyncTask::StartSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 52 · function

```
void UE::CaptureManager::FCancelableAsyncTask::StartSync()
```

Передаёт управление AsyncTask->StartSynchronousTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 52–55

```
54 Вызывает AsyncTask->StartSynchronousTask()
```

<a id="sym-857771"></a>

## UE::CaptureManager::FCancelableAsyncTask::StartAsync

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 57 · function

```
void UE::CaptureManager::FCancelableAsyncTask::StartAsync()
```

Передаёт управление AsyncTask->StartBackgroundTask без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–60

```
59 Вызывает AsyncTask->StartBackgroundTask()
```

<a id="sym-857772"></a>

## UE::CaptureManager::FCancelableAsyncTask::Cancel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/Task.cpp, строка 62 · function

```
void UE::CaptureManager::FCancelableAsyncTask::Cancel()
```

Передаёт управление StopRequester.RequestStop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 62–65

```
64 Вызывает StopRequester.RequestStop()
```

<a id="sym-857773"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 10 · function

```
UE::CaptureManager::FTaskProgress::FTask::FTask()
```

Границы Ctags · строки 10–13

```
12 Пустое тело функции.
```

<a id="sym-857774"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 15 · function

```
UE::CaptureManager::FTaskProgress::FTask::FTask(FTask && InTask)
```

Границы Ctags · строки 15–18

```
17 Записывает в *this значение MoveTemp(InTask)
```

<a id="sym-857775"></a>

## UE::CaptureManager::FTaskProgress::FTask::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 20 · function

```
FTaskProgress::FTask & UE::CaptureManager::FTaskProgress::FTask::operator =(FTask && InTask)
```

Границы Ctags · строки 20–34

```
22 Если (this == &InTask)
24   Возвращает *this
27 Записывает в TaskProgress значение MoveTemp(InTask.TaskProgress)
28 Записывает в Id значение InTask.Id
30 Записывает в InTask.TaskProgress значение nullptr
31 Записывает в InTask.Id значение INDEX_NONE
33 Возвращает *this
```

<a id="sym-857776"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 36 · function

```
UE::CaptureManager::FTaskProgress::FTask::FTask(const FTask & InTask)
```

Границы Ctags · строки 36–39

```
38 Записывает в *this значение InTask
```

<a id="sym-857777"></a>

## UE::CaptureManager::FTaskProgress::FTask::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 41 · function

```
FTaskProgress::FTask & UE::CaptureManager::FTaskProgress::FTask::operator =(const FTask & InTask)
```

Границы Ctags · строки 41–52

```
43 Если (this == &InTask)
45   Возвращает *this
48 Записывает в TaskProgress значение InTask.TaskProgress
49 Записывает в Id значение InTask.Id
51 Возвращает *this
```

<a id="sym-857778"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 54 · function

```
UE::CaptureManager::FTaskProgress::FTask::FTask(TWeakPtr<FTaskProgress> InTaskProgress,int32 InId)
```

Границы Ctags · строки 54–58

```
57 Пустое тело функции.
```

<a id="sym-857779"></a>

## UE::CaptureManager::FTaskProgress::FTask::Update

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 60 · function

```
void UE::CaptureManager::FTaskProgress::FTask::Update(double InProgress)
```

Границы Ctags · строки 60–67

```
62 Если (TSharedPtr<FTaskProgress> TaskProgressShared = TaskProgress.Pin())
64   Вызывает TaskProgressShared->Update(Id, InProgress)
65   Вызывает TaskProgressShared->Report()
```

<a id="sym-857780"></a>

## UE::CaptureManager::FTaskProgress::FTaskProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 69 · function

```
UE::CaptureManager::FTaskProgress::FTaskProgress(uint32 InAmountOfWork,FProgressReporter InReporter)
```

AST · строки 69–75

```
70 Инициализирует — : Reporter(MoveTemp(InReporter)) , CurrentTask(-1)
73 Вызывает checkf(InAmountOfWork != 0, TEXT("Number of tasks must NOT be 0"))
74 Вызывает CurrentProgressValues.Lock()->AddZeroed(InAmountOfWork)
```

<a id="sym-857781"></a>

## UE::CaptureManager::FTaskProgress::SetReportThreshold

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 77 · function

```
void UE::CaptureManager::FTaskProgress::SetReportThreshold(double InReportThresholdPercent)
```

AST · строки 77–80

```
79 Записывает в ReportThreshold значение InReportThresholdPercent / 100.0
```

<a id="sym-857782"></a>

## UE::CaptureManager::FTaskProgress::StartTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 82 · function

```
FTaskProgress::FTask UE::CaptureManager::FTaskProgress::StartTask()
```

AST · строки 82–88

```
84 Объявляет — int32 NewTask = ++CurrentTask;
85 Вызывает checkf(CurrentProgressValues.Lock()->IsValidIndex(NewTask), TEXT("Unexpected start task"))
87 Возвращает FTaskProgress::FTask(AsWeak(), NewTask)
```

<a id="sym-857783"></a>

## UE::CaptureManager::FTaskProgress::GetTotalProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 90 · function

```
double UE::CaptureManager::FTaskProgress::GetTotalProgress() const
```

AST · строки 90–102

```
92 Объявляет — TMonitor<TArray<double>>::FHelper ProgressValues = CurrentProgressValues.Lock();
94 Объявляет — double TotalProgress = 0.0;
96 Перебор — for (double TaskProgress : *ProgressValues)
98   Обновляет TotalProgress операцией += с TaskProgress
101 Возвращает TotalProgress / ProgressValues->Num()
```

<a id="sym-857784"></a>

## UE::CaptureManager::FTaskProgress::Update

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 104 · function

```
void UE::CaptureManager::FTaskProgress::Update(int32 InTaskToUpdate,double InProgress)
```

AST · строки 104–113

```
106 Объявляет — TMonitor<TArray<double>>::FHelper ProgressValues = CurrentProgressValues.Lock();
108 Вызывает checkf(InTaskToUpdate < ProgressValues->Num(), TEXT("Current task exceeds the number of expected tasks"))
110 Записывает в InProgress значение FMath::Clamp(InProgress, 0.0f, 1.0f)
112 Записывает в (*ProgressValues)[InTaskToUpdate] значение InProgress
```

<a id="sym-857785"></a>

## UE::CaptureManager::FTaskProgress::Report

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskProgress.cpp, строка 115 · function

```
void UE::CaptureManager::FTaskProgress::Report()
```

AST · строки 115–142

```
117 Объявляет — float TotalProgress = GetTotalProgress();
118 Объявляет — bool bShouldReport = false;
120 Если (!FMath::IsNearlyZero(ReportThreshold))
122   Если (FMath::IsNearlyEqual(TotalProgress, 1.0))
124     Записывает в bShouldReport значение true
126   Иначе
126     Если (TotalProgress > LastReportedValue && (TotalProgress - LastReportedValue) > ReportThreshold)
129       Записывает в bShouldReport значение true
132 Иначе
134   Записывает в bShouldReport значение true
137 Если (bShouldReport)
139   Вызывает Reporter.ExecuteIfBound(TotalProgress)
140   Записывает в LastReportedValue значение TotalProgress
```

<a id="sym-857786"></a>

## UE::CaptureManager::FTaskWaiter::FTaskWaiter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskWaiter.cpp, строка 10 · function

```
UE::CaptureManager::FTaskWaiter::FTaskWaiter()
```

AST · строки 10–13

```
10 Инициализирует — : TaskCounter(0)
11 Пустое тело функции.
```

<a id="sym-857787"></a>

## UE::CaptureManager::FTaskWaiter::~FTaskWaiter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskWaiter.cpp, строка 15 · function

```
UE::CaptureManager::FTaskWaiter::~FTaskWaiter()
```

AST · строки 15–18

```
17 Вызывает check(TaskCounter.load() <= CanCreateTaskFlag)
```

<a id="sym-857788"></a>

## UE::CaptureManager::FTaskWaiter::CreateTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskWaiter.cpp, строка 20 · function

```
bool UE::CaptureManager::FTaskWaiter::CreateTask()
```

AST · строки 20–31

```
22 Объявляет — uint32 OldCounter = TaskCounter.fetch_add(1);
24 Если ((OldCounter & CanCreateTaskFlag) > 0)
26   Вызывает TaskCounter.fetch_sub(1)
27   Возвращает false
30 Возвращает true
```

<a id="sym-857789"></a>

## UE::CaptureManager::FTaskWaiter::FinishTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskWaiter.cpp, строка 33 · function

```
void UE::CaptureManager::FTaskWaiter::FinishTask()
```

Передаёт управление TaskCounter.fetch_sub с аргументами 1. Сам вызов записан как отдельная инструкция.

AST · строки 33–36

```
35 Вызывает TaskCounter.fetch_sub(1)
```

<a id="sym-857790"></a>

## UE::CaptureManager::FTaskWaiter::WaitForAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Async/TaskWaiter.cpp, строка 38 · function

```
void UE::CaptureManager::FTaskWaiter::WaitForAll()
```

AST · строки 38–46

```
40 Вызывает TaskCounter.fetch_add(CanCreateTaskFlag)
42 Цикл с условием — while (TaskCounter > CanCreateTaskFlag)
44   Вызывает FPlatformProcess::Sleep(0.1f)
```

<a id="sym-857791"></a>

## FCaptureUtilsModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/CaptureUtilsModule.cpp, строка 5 · function

```
void FCaptureUtilsModule::StartupModule()
```

AST · строки 5–8

```
7 Записывает в TimerManager значение MakeShared<UE::CaptureManager::FCaptureTimerManager>()
```

<a id="sym-857792"></a>

## FCaptureUtilsModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/CaptureUtilsModule.cpp, строка 10 · function

```
void FCaptureUtilsModule::ShutdownModule()
```

Выполняет присваивание TimerManager из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 10–13

```
12 Записывает в TimerManager значение nullptr
```

<a id="sym-857793"></a>

## FCaptureUtilsModule::GetTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/CaptureUtilsModule.cpp, строка 15 · function

```
TSharedRef<UE::CaptureManager::FCaptureTimerManager> FCaptureUtilsModule::GetTimerManager()
```

Возвращает результат TimerManager.ToSharedRef без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 15–18

```
17 Возвращает TimerManager.ToSharedRef()
```

<a id="sym-857794"></a>

## UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/Error.cpp, строка 8 · function

```
UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError()
```

AST · строки 8–12

```
9 Инициализирует — : Message("") , Code(0)
11 Пустое тело функции.
```

<a id="sym-857795"></a>

## UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/Error.cpp, строка 14 · function

```
UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError(FString InMessage,int32 InCode)
```

AST · строки 14–18

```
15 Инициализирует — : Message(MoveTemp(InMessage)) , Code(InCode)
17 Пустое тело функции.
```

<a id="sym-857796"></a>

## UE::CaptureManager::FCaptureProtocolError::GetMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/Error.cpp, строка 20 · function

```
const FString & UE::CaptureManager::FCaptureProtocolError::GetMessage() const
```

Границы Ctags · строки 20–23

```
22 Возвращает Message
```

<a id="sym-857797"></a>

## UE::CaptureManager::FCaptureProtocolError::GetCode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/Error.cpp, строка 25 · function

```
int32 UE::CaptureManager::FCaptureProtocolError::GetCode() const
```

AST · строки 25–28

```
27 Возвращает Code
```

<a id="sym-857798"></a>

## UE::CaptureManager::GetLocalIpAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/NetworkMisc.cpp, строка 10 · function

```
TOptional<FString> UE::CaptureManager::GetLocalIpAddress()
```

AST · строки 10–27

```
12 Объявляет — TOptional<FString> LocalHostIPAddress;
14 Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM))
16   Объявляет — bool bCanBindAll;
17   Объявляет — TSharedPtr<FInternetAddr> LocalHostAddr = SocketSubsystem->GetLocalHostAddr(*GLog, bCanBindAll);
19   Если (LocalHostAddr->IsValid())
21     Объявляет — constexpr bool bAppendPort = false;
22     Записывает в LocalHostIPAddress значение LocalHostAddr->ToString(bAppendPort)
26 Возвращает LocalHostIPAddress
```

<a id="sym-857799"></a>

## UE::CaptureManager::GetLocalHostName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/NetworkMisc.cpp, строка 29 · function

```
TOptional<FString> UE::CaptureManager::GetLocalHostName()
```

AST · строки 29–43

```
31 Если (ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM))
33   Объявляет — FString HostName;
34   Объявляет — bool bSuccess = SocketSubsystem->GetHostName(HostName);
36   Если (bSuccess)
38     Возвращает HostName
42 Возвращает {}
```

<a id="sym-857800"></a>

## UE::CaptureManager::GetLocalHostNameChecked

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/NetworkMisc.cpp, строка 45 · function

```
FString UE::CaptureManager::GetLocalHostNameChecked()
```

AST · строки 45–56

```
47 Объявляет — TOptional<FString> LocalHostNameOpt = GetLocalHostName();
49 Если (LocalHostNameOpt.IsSet())
51   Возвращает *LocalHostNameOpt
54 Вызывает check(false)
55 Возвращает TEXT("Unknown host")
```

<a id="sym-857801"></a>

## UE::CaptureManager::FTcpClient::FTcpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 8 · function

```
UE::CaptureManager::FTcpClient::FTcpClient()
```

AST · строки 8–11

```
9 Инициализирует — : bRunning(false)
10 Пустое тело функции.
```

<a id="sym-857802"></a>

## UE::CaptureManager::FTcpClient::~FTcpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 13 · function

```
UE::CaptureManager::FTcpClient::~FTcpClient()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 13–16

```
15 Вызывает Stop()
```

<a id="sym-857803"></a>

## UE::CaptureManager::FTcpClient::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 18 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpClient::Init()
```

AST · строки 18–42

```
20 Если (bRunning)
22   Возвращает FCaptureProtocolError(TEXT("Can't initialize the client while running."))
26 Объявляет — FSocket* RawSocket = FTcpSocketBuilder(TEXT("CPS TCP Socket")) .AsNonBlocking() .AsReusable() .WithReceiveBufferSize(BufferSize) .WithSendBufferSize(BufferSize) .Build();
33 Если (!RawSocket)
35   Возвращает FCaptureProtocolError(TEXT("Failed to create a client socket"))
39 Записывает в TcpSocket значение FSocketPtr(RawSocket, FSocketDeleter(ISocketSubsystem::Get()))
41 Возвращает ResultOk
```

<a id="sym-857804"></a>

## UE::CaptureManager::FTcpClient::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 45 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpClient::Start(const FString & InServerAddress)
```

AST · строки 45–76

```
47 Если (bRunning)
49   Возвращает FCaptureProtocolError(TEXT("The client is already started"))
52 Объявляет — FIPv4Endpoint Endpoint;
53 Вызывает FIPv4Endpoint::FromHostAndPort(InServerAddress, Endpoint)
55 Объявляет — bool IsConnected = TcpSocket->Connect(*Endpoint.ToInternetAddr());
58 Объявляет — FDateTime Time = FDateTime::UtcNow();
59 Цикл с условием — while (IsConnected && TcpSocket->GetConnectionState() != SCS_Connected)
61   Вызывает FPlatformProcess::Sleep(0.20f)
62   Если ((FDateTime::UtcNow() - Time).GetTotalMilliseconds() > 1000)
64     Записывает в IsConnected значение false
68 Если (!IsConnected)
70   Возвращает FCaptureProtocolError(TEXT("Failed to connect the client"))
73 Записывает в bRunning значение true
75 Возвращает ResultOk
```

<a id="sym-857805"></a>

## UE::CaptureManager::FTcpClient::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 78 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpClient::Stop()
```

AST · строки 78–94

```
80 Если (!bRunning)
82   Возвращает FCaptureProtocolError(TEXT("The client is already stopped"))
85 Если (TcpSocket.IsValid())
87   Вызывает TcpSocket->Shutdown(ESocketShutdownMode::ReadWrite)
88   Вызывает TcpSocket->Close()
91 Записывает в bRunning значение false
93 Возвращает ResultOk
```

<a id="sym-857806"></a>

## UE::CaptureManager::FTcpClient::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 96 · function

```
bool UE::CaptureManager::FTcpClient::IsRunning() const
```

AST · строки 96–99

```
98 Возвращает bRunning
```

<a id="sym-857807"></a>

## UE::CaptureManager::FTcpClient::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 101 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpClient::SendMessage(const TArray<uint8> & InPayload)
```

AST · строки 101–132

```
103 Если (!TcpSocket)
105   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
108 Объявляет — int32 TotalSent = 0;
109 Цикл с условием — while (TotalSent != InPayload.Num())
111   Объявляет — int32 Sent = 0;
112   Объявляет — bool Result = TcpSocket->Send(InPayload.GetData() + TotalSent, InPayload.Num() - TotalSent, Sent);
113   Если (!Result)
115     Объявляет — ESocketErrors Error = ISocketSubsystem::Get()->GetLastErrorCode();
117     Объявляет — FString SocketError = ISocketSubsystem::Get()->GetSocketError(Error);
119     Если (Error == ESocketErrors::SE_EWOULDBLOCK || Error == ESocketErrors::SE_TRY_AGAIN)
122       Переходит к следующей итерации — continue;
125     Возвращает FCaptureProtocolError(FString::Printf(TEXT("Failed to send the data: %s"), *SocketError), static_cast<int32>(Error))
128   Обновляет TotalSent операцией += с Sent
131 Возвращает ResultOk
```

<a id="sym-857808"></a>

## UE::CaptureManager::FTcpClient::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 134 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpClient::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

AST · строки 134–178

```
136 Если (!TcpSocket)
138   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
141 Объявляет — TArray<uint8> ReadData;
142 Вызывает ReadData.AddUninitialized(InSize)
144 Объявляет — uint32 LeftToRead = InSize;
146 Цикл с условием — while (LeftToRead != 0)
148   Объявляет — uint32 PendingSize = 0;
150   Если (!TcpSocket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromMilliseconds(InWaitTimeoutMs)))
152     Возвращает FCaptureProtocolError(TEXT("Timeout has expired"), TimeoutError)
155   Если (!TcpSocket->HasPendingData(PendingSize))
157     Возвращает FCaptureProtocolError(TEXT("No pending data on socket"), NoPendingDataError)
160   Объявляет — int32 SizeToRead = FMath::Min(LeftToRead, PendingSize);
162   Объявляет — const uint32 Offset = InSize - LeftToRead;
163   Объявляет — int32 ReadSize = 0;
164   Если (!TcpSocket->Recv(ReadData.GetData() + Offset, SizeToRead, ReadSize))
166     Возвращает FCaptureProtocolError(TEXT("Failed to read the data from the TCP socket"), ReadError)
169   Если (PendingSize == 0 && ReadSize == 0)
171     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
174   Обновляет LeftToRead операцией -= с ReadSize
177 Возвращает ReadData
```

<a id="sym-857809"></a>

## UE::CaptureManager::FTcpClientReader::FTcpClientReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 180 · function

```
UE::CaptureManager::FTcpClientReader::FTcpClientReader(FTcpClient & InClient)
```

AST · строки 180–183

```
181 Инициализирует — : Client(InClient)
182 Пустое тело функции.
```

<a id="sym-857810"></a>

## UE::CaptureManager::FTcpClientReader::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 185 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpClientReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

Возвращает результат Client.ReceiveMessage с аргументами InSize, InWaitTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 185–188

```
187 Возвращает Client.ReceiveMessage(InSize, InWaitTimeoutMs)
```

<a id="sym-857811"></a>

## UE::CaptureManager::FTcpClientWriter::FTcpClientWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 191 · function

```
UE::CaptureManager::FTcpClientWriter::FTcpClientWriter(FTcpClient & InClient)
```

AST · строки 191–194

```
192 Инициализирует — : Client(InClient)
193 Пустое тело функции.
```

<a id="sym-857812"></a>

## UE::CaptureManager::FTcpClientWriter::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpClient.cpp, строка 196 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpClientWriter::SendMessage(const TArray<uint8> & InPayload)
```

Возвращает результат Client.SendMessage с аргументами InPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 196–199

```
198 Возвращает Client.SendMessage(InPayload)
```

<a id="sym-857813"></a>

## UE::CaptureManager::FTcpClientHandler::FTcpClientHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 8 · function

```
UE::CaptureManager::FTcpClientHandler::FTcpClientHandler(FSocketPtr InSocket,FString InEndpoint)
```

AST · строки 8–12

```
9 Инициализирует — : Socket(MoveTemp(InSocket)) , Endpoint(MoveTemp(InEndpoint))
11 Пустое тело функции.
```

<a id="sym-857814"></a>

## UE::CaptureManager::FTcpClientHandler::~FTcpClientHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 14 · function

```
UE::CaptureManager::FTcpClientHandler::~FTcpClientHandler()
```

AST · строки 14–22

```
16 Если (Socket)
18   Вызывает Socket->Shutdown(ESocketShutdownMode::ReadWrite)
19   Вызывает Socket->Close()
20   Записывает в Socket значение nullptr
```

<a id="sym-857815"></a>

## UE::CaptureManager::FTcpClientHandler::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 24 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpClientHandler::SendMessage(const TArray<uint8> & InData)
```

AST · строки 24–45

```
26 Если (!Socket)
28   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
31 Объявляет — int32 TotalSent = 0;
32 Цикл с условием — while (TotalSent != InData.Num())
34   Объявляет — int32 Sent = 0;
35   Объявляет — bool Result = Socket->Send(InData.GetData() + TotalSent, InData.Num() - TotalSent, Sent);
36   Если (!Result)
38     Возвращает FCaptureProtocolError(TEXT("Failed to send the data"))
41   Обновляет TotalSent операцией += с Sent
44 Возвращает ResultOk
```

<a id="sym-857816"></a>

## UE::CaptureManager::FTcpClientHandler::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 47 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpClientHandler::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

AST · строки 47–91

```
49 Если (!Socket)
51   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
54 Объявляет — TArray<uint8> ReadData;
55 Вызывает ReadData.AddUninitialized(InSize)
57 Объявляет — uint32 LeftToRead = InSize;
59 Цикл с условием — while (LeftToRead != 0)
61   Объявляет — uint32 PendingSize = 0;
62   Объявляет — int32 ReadSize = 0;
64   Если (!Socket->Wait(ESocketWaitConditions::WaitForRead, FTimespan::FromMilliseconds(InWaitTimeoutMs)))
66     Возвращает FCaptureProtocolError(TEXT("Timeout has expired"), TimeoutError)
69   Если (!Socket->HasPendingData(PendingSize))
71     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
74   Объявляет — int32 Size = FMath::Min(LeftToRead, PendingSize);
76   Объявляет — const uint32 Offset = InSize - LeftToRead;
77   Если (!Socket->Recv(ReadData.GetData() + Offset, Size, ReadSize))
79     Возвращает FCaptureProtocolError(TEXT("Failed to read the data from the TCP socket"))
82   Если (PendingSize == 0 && ReadSize == 0)
84     Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
87   Обновляет LeftToRead операцией -= с ReadSize
90 Возвращает ReadData
```

<a id="sym-857817"></a>

## UE::CaptureManager::FTcpClientHandler::HasPendingData

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 93 · function

```
TProtocolResult<uint32> UE::CaptureManager::FTcpClientHandler::HasPendingData() const
```

AST · строки 93–107

```
95 Если (!Socket)
97   Возвращает FCaptureProtocolError(TEXT("Invalid TCP socket"))
100 Объявляет — uint32 PendingSize = 0;
101 Если (!Socket->HasPendingData(PendingSize))
103   Возвращает FCaptureProtocolError(TEXT("Host has been disconnected"), DisconnectedError)
106 Возвращает PendingSize
```

<a id="sym-857818"></a>

## UE::CaptureManager::FTcpClientHandler::GetEndpoint

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 109 · function

```
const FString & UE::CaptureManager::FTcpClientHandler::GetEndpoint() const
```

Границы Ctags · строки 109–112

```
111 Возвращает Endpoint
```

<a id="sym-857819"></a>

## UE::CaptureManager::FTcpClientHandler::operator ==

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 114 · function

```
bool UE::CaptureManager::FTcpClientHandler::operator ==(const FTcpClientHandler & InOther)
```

Результат определяет оператор == для левого операнда InOther.Endpoint и правого операнда Endpoint.

AST · строки 114–117

```
116 Возвращает InOther.Endpoint == Endpoint
```

<a id="sym-857820"></a>

## UE::CaptureManager::FTcpServer::FTcpServer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 120 · function

```
UE::CaptureManager::FTcpServer::FTcpServer(const uint32 InMaxNumberOfClients)
```

AST · строки 120–126

```
121 Инициализирует — : Listener(nullptr) , MaxNumberOfClients(InMaxNumberOfClients) , bRunning(false)
125 Вызывает Clients.Reserve(MaxNumberOfClients)
```

<a id="sym-857821"></a>

## UE::CaptureManager::FTcpServer::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 128 · function

```
TProtocolResult<uint16> UE::CaptureManager::FTcpServer::Start(const uint16 InListeningPort)
```

AST · строки 128–184

```
130 Если (bRunning)
132   Возвращает FCaptureProtocolError(TEXT("The server is already started"))
135 Объявляет — FIPv4Endpoint ListenEndpoint(FIPv4Address::Any, InListeningPort);
137 Объявляет — FSocket* RawPointer = FTcpSocketBuilder(TEXT("FTcpListener server")) .AsReusable(true) .BoundToEndpoint(ListenEndpoint) .Listening(8) // Max number of connections in queue before refusing them .WithSendBufferSize(2 * 1024 * 1024).Build();
143 Если (!RawPointer)
145   Возвращает FCaptureProtocolError(TEXT("Failed to create a server socket"))
149 Записывает в Socket значение FSocketPtr(RawPointer, FSocketDeleter(ISocketSubsystem::Get()))
151 Вызывает Listener.Reset(new FTcpListener(*Socket.Get(), FTimespan::FromMilliseconds(ThreadWaitTime)))
153 Если (!Listener)
155   Возвращает FCaptureProtocolError(TEXT("The server is failed to create a listener"))
158 Вызывает Listener->OnConnectionAccepted().BindLambda([this](FSocket* InSocket, const FIPv4Endpoint& InEndpoint) mutable { if (Clients.Num() >= (int32) MaxNumberOfClients) { return false; } FSocketPtr ClientSocket(InSocket, FSocketDeleter(ISocketSubsystem::Get())); int32 NewSize = 0; ClientSocket->SetReceiveBufferSize(FTcpClientHandler::MaxBufferSize, NewSize); TSharedPtr<FTcpClientHandler> NewClient = MakeShared<FTcpClientHandler>(MoveTemp(ClientSocket), InEndpoint.ToString()); TWeakPtr<FTcpClientHandler> ClientObserver(NewClient); OnConnectionHandler.ExecuteIfBound(MoveTemp(ClientObserver), true); FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write); Clients.Add(InEndpoint.ToString(), MoveTemp(NewClient)); return true; })
181 Записывает в bRunning значение true
183 Возвращает GetPort()
```

<a id="sym-857822"></a>

## UE::CaptureManager::FTcpServer::Start::__anonfa4b2dde0102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 159 · function

```
UE::CaptureManager::FTcpServer::Start::__anonfa4b2dde0102(FSocket* InSocket, const FIPv4Endpoint& InEndpoint)
```

Лямбда AST · строки 159–179

```
158 Захват лямбды — [this]
160 Если (Clients.Num() >= (int32) MaxNumberOfClients)
162   Возвращает false
165 Объявляет — FSocketPtr ClientSocket(InSocket, FSocketDeleter(ISocketSubsystem::Get()));
167 Объявляет — int32 NewSize = 0;
168 Вызывает ClientSocket->SetReceiveBufferSize(FTcpClientHandler::MaxBufferSize, NewSize)
170 Объявляет — TSharedPtr<FTcpClientHandler> NewClient = MakeShared<FTcpClientHandler>(MoveTemp(ClientSocket), InEndpoint.ToString());
172 Объявляет — TWeakPtr<FTcpClientHandler> ClientObserver(NewClient);
173 Вызывает OnConnectionHandler.ExecuteIfBound(MoveTemp(ClientObserver), true)
175 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write);
176 Вызывает Clients.Add(InEndpoint.ToString(), MoveTemp(NewClient))
178 Возвращает true
```

<a id="sym-857823"></a>

## UE::CaptureManager::FTcpServer::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 186 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpServer::Stop()
```

AST · строки 186–206

```
188 Если (!bRunning)
190   Возвращает FCaptureProtocolError(TEXT("The server is already stopped"))
193 Вызывает Listener->Stop()
194 Записывает в Listener значение nullptr
196 Вызывает Socket->Close()
197 Записывает в Socket значение nullptr
199 Записывает в bRunning значение false
201 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write);
203 Вызывает Clients.Empty()
205 Возвращает ResultOk
```

<a id="sym-857824"></a>

## UE::CaptureManager::FTcpServer::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 208 · function

```
bool UE::CaptureManager::FTcpServer::IsRunning() const
```

AST · строки 208–211

```
210 Возвращает bRunning
```

<a id="sym-857825"></a>

## UE::CaptureManager::FTcpServer::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 213 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpServer::SendMessage(const TArray<uint8> & InMessage,const FString & InEndpoint)
```

AST · строки 213–223

```
215 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_ReadOnly);
217 Объявляет — TSharedPtr<FTcpClientHandler>* Iterator = Clients.Find(InEndpoint);
218 Вызывает verifyf(Iterator != nullptr, TEXT("Client doesn't exist"))
220 Объявляет — const TSharedPtr<FTcpClientHandler>& Client = *Iterator;
222 Возвращает Client->SendMessage(InMessage)
```

<a id="sym-857826"></a>

## UE::CaptureManager::FTcpServer::DisconnectClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 225 · function

```
void UE::CaptureManager::FTcpServer::DisconnectClient(const FString & InEndpoint)
```

AST · строки 225–236

```
227 Объявляет — FRWScopeLock Lock(Mutex, FRWScopeLockType::SLT_Write);
229 Объявляет — TSharedPtr<FTcpClientHandler>* Iterator = Clients.Find(InEndpoint);
231 Если (Iterator)
233   Вызывает OnConnectionHandler.ExecuteIfBound(*Iterator, false)
234   Вызывает Clients.Remove(InEndpoint)
```

<a id="sym-857827"></a>

## UE::CaptureManager::FTcpServer::SetConnectionHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 238 · function

```
void UE::CaptureManager::FTcpServer::SetConnectionHandler(FConnectionHandler InOnConnectionHandler)
```

AST · строки 238–241

```
240 Записывает в OnConnectionHandler значение MoveTemp(InOnConnectionHandler)
```

<a id="sym-857828"></a>

## UE::CaptureManager::FTcpServer::GetPort

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 243 · function

```
int32 UE::CaptureManager::FTcpServer::GetPort() const
```

Возвращает результат Socket->GetPortNo без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 243–246

```
245 Возвращает Socket->GetPortNo()
```

<a id="sym-857829"></a>

## UE::CaptureManager::FTcpConnectionReader::FTcpConnectionReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 248 · function

```
UE::CaptureManager::FTcpConnectionReader::FTcpConnectionReader(FTcpClientHandler & InClient)
```

AST · строки 248–251

```
249 Инициализирует — : Client(InClient)
250 Пустое тело функции.
```

<a id="sym-857830"></a>

## UE::CaptureManager::FTcpConnectionReader::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 253 · function

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpConnectionReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs)
```

Возвращает результат Client.ReceiveMessage с аргументами InSize, InWaitTimeoutMs. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 253–256

```
255 Возвращает Client.ReceiveMessage(InSize, InWaitTimeoutMs)
```

<a id="sym-857831"></a>

## UE::CaptureManager::FTcpConnectionWriter::FTcpConnectionWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 259 · function

```
UE::CaptureManager::FTcpConnectionWriter::FTcpConnectionWriter(FTcpClientHandler & InClient)
```

AST · строки 259–262

```
260 Инициализирует — : Client(InClient)
261 Пустое тело функции.
```

<a id="sym-857832"></a>

## UE::CaptureManager::FTcpConnectionWriter::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/TcpServer.cpp, строка 264 · function

```
TProtocolResult<void> UE::CaptureManager::FTcpConnectionWriter::SendMessage(const TArray<uint8> & InPayload)
```

Возвращает результат Client.SendMessage с аргументами InPayload. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 264–267

```
266 Возвращает Client.SendMessage(InPayload)
```

<a id="sym-857833"></a>

## UE::CaptureManager::EnumerateInterfaces

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 10 · function

```
TArray<TSharedRef<FInternetAddr>> UE::CaptureManager::EnumerateInterfaces()
```

AST · строки 10–63

```
12 Объявляет — TArray<TSharedRef<FInternetAddr>> Result;
14 Объявляет — ISocketSubsystem* SocketSubsystem = ISocketSubsystem::Get(PLATFORM_SOCKETSUBSYSTEM);
15 Если (SocketSubsystem == nullptr)
17   Возвращает Result
20 Объявляет — TArray<TSharedPtr<FInternetAddr>> AdapterAddresses;
21 Если (!SocketSubsystem->GetLocalAdapterAddresses(AdapterAddresses))
23   Возвращает Result
26 Объявляет — TSet<uint32> SeenIPs;
28 Объявляет — constexpr uint32 LoopbackHostOrder = 0x7F000001;
29 Перебор — for (const TSharedPtr<FInternetAddr>& Addr : AdapterAddresses)
31   Если (!Addr.IsValid())
33     Переходит к следующей итерации — continue;
38   Если (Addr->GetProtocolType() != FNetworkProtocolTypes::IPv4)
40     Переходит к следующей итерации — continue;
43   Объявляет — uint32 HostOrderIp = 0;
44   Вызывает Addr->GetIp(HostOrderIp)
47   Если (HostOrderIp == LoopbackHostOrder)
49     Переходит к следующей итерации — continue;
52   Объявляет — bool bAlreadySeen = false;
53   Вызывает SeenIPs.Add(HostOrderIp, &bAlreadySeen)
54   Если (bAlreadySeen)
56     Переходит к следующей итерации — continue;
59   Вызывает Result.Add(Addr.ToSharedRef())
62 Возвращает Result
```

<a id="sym-857834"></a>

## UE::CaptureManager::ShouldAllowMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 65 · function

```
bool UE::CaptureManager::ShouldAllowMessage(const TArray<TSharedRef<FInternetAddr>> & InNetworkInterfaces,const FString & InMulticastIp,const uint16 InPort,const FIPv4Endpoint & InEndpoint)
```

AST · строки 65–82

```
71 Объявляет — bool bDontAllowMessage = InNetworkInterfaces.ContainsByPredicate([InEndpoint, InPort](const TSharedRef<FInternetAddr>& InElem) { InElem->SetPort(InPort); // Checking for own messages return InElem->CompareEndpoints(*InEndpoint.ToInternetAddr()); });
79 Записывает в bDontAllowMessage значение bDontAllowMessage || (InEndpoint.Address.ToString() == InMulticastIp && InEndpoint.Port == InPort)
81 Возвращает !bDontAllowMessage
```

<a id="sym-857835"></a>

## UE::CaptureManager::ShouldAllowMessage::__anon138fb3a80102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 72 · function

```
UE::CaptureManager::ShouldAllowMessage::__anon138fb3a80102(const TSharedRef<FInternetAddr>& InElem)
```

Лямбда AST · строки 72–76

```
71 Захват лямбды — [InEndpoint, InPort]
73 Вызывает InElem->SetPort(InPort)
75 Возвращает InElem->CompareEndpoints(*InEndpoint.ToInternetAddr())
```

<a id="sym-857836"></a>

## UE::CaptureManager::FUdpClient::FUdpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 84 · function

```
UE::CaptureManager::FUdpClient::FUdpClient()
```

AST · строки 84–87

```
85 Инициализирует — : bRunning(false)
86 Пустое тело функции.
```

<a id="sym-857837"></a>

## UE::CaptureManager::FUdpClient::~FUdpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 89 · function

```
UE::CaptureManager::FUdpClient::~FUdpClient()
```

Передаёт управление Stop без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 89–92

```
91 Вызывает Stop()
```

<a id="sym-857838"></a>

## UE::CaptureManager::FUdpClient::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 94 · function

```
TProtocolResult<void> UE::CaptureManager::FUdpClient::Init(FUdpClientConfigure InConfig,FOnSocketDataReceived InReceiveHandler)
```

AST · строки 94–167

```
96 Если (bRunning)
98   Возвращает FCaptureProtocolError(TEXT("Can't initialize the client while running."))
101 Объявляет — FIPv4Endpoint Endpoint(FIPv4Address::Any, InConfig.ListenPort);
104 Вызывает UdpSocket.Reset(FUdpSocketBuilder(TEXT("CPS UDP Socket")) .AsNonBlocking() .AsReusable() .BoundToEndpoint(Endpoint) .WithReceiveBufferSize(BufferSize) .WithSendBufferSize(BufferSize) .Build())
112 Если (!UdpSocket)
114   Возвращает FCaptureProtocolError(TEXT("Failed to create a client socket"))
117 Объявляет — TArray<TSharedRef<FInternetAddr>> Nics = EnumerateInterfaces();
119 Если (!InConfig.MulticastIpAddress.IsEmpty())
121   Объявляет — FIPv4Endpoint MulticastEndpoint;
122   Объявляет — FString MulticastHostAnDPort = FString::Format(TEXT("{0}:{1}"), { InConfig.MulticastIpAddress, InConfig.ListenPort });
124   Вызывает CHECK_BOOL(FIPv4Endpoint::FromHostAndPort(MulticastHostAnDPort, MulticastEndpoint))
126   Объявляет — int32 JoinedCount = 0;
128   Если (Nics.IsEmpty())
130     Возвращает FCaptureProtocolError(TEXT("No network interfaces detected"))
133   Объявляет — const TSharedRef<FInternetAddr> GroupAddr = MulticastEndpoint.ToInternetAddr();
135   Перебор — for (const TSharedRef<FInternetAddr>& Nic : Nics)
137     Если (UdpSocket->JoinMulticastGroup(*GroupAddr, *Nic))
139       Операция — ++JoinedCount
143   Если (JoinedCount == 0)
145     Возвращает FCaptureProtocolError(TEXT("Failed to join multicast group on any interface"))
148   Вызывает CHECK_BOOL(UdpSocket->SetMulticastLoopback(false))
152 Вызывает UdpReceiver.Reset(new FUdpSocketReceiver(UdpSocket.Get(), FTimespan::FromMilliseconds(ThreadWaitTime), TEXT("CPS RECEIVER-FUdpCommunication")))
154 Вызывает UdpReceiver->OnDataReceived() .BindLambda([ReceiveHandler = MoveTemp(InReceiveHandler), Nics = MoveTemp(Nics), Port = InConfig.ListenPort, MulticastAddress = InConfig.MulticastIpAddress](const FArrayReaderPtr& InData, const FIPv4Endpoint& InEndpoint) { if (ShouldAllowMessage(Nics, MulticastAddress, Port, InEndpoint)) { ReceiveHandler.ExecuteIfBound(InData, InEndpoint); } })
166 Возвращает ResultOk
```

<a id="sym-857839"></a>

## UE::CaptureManager::FUdpClient::Init::__anon138fb3a80202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 159 · function

```
UE::CaptureManager::FUdpClient::Init::__anon138fb3a80202(const FArrayReaderPtr& InData, const FIPv4Endpoint& InEndpoint)
```

Лямбда AST · строки 159–164

```
155 Захват лямбды — [ReceiveHandler = MoveTemp(InReceiveHandler), Nics = MoveTemp(Nics), Port = InConfig.ListenPort, MulticastAddress = InConfig.MulticastIpAddress]
160 Если (ShouldAllowMessage(Nics, MulticastAddress, Port, InEndpoint))
162   Вызывает ReceiveHandler.ExecuteIfBound(InData, InEndpoint)
```

<a id="sym-857840"></a>

## UE::CaptureManager::FUdpClient::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 169 · function

```
TProtocolResult<void> UE::CaptureManager::FUdpClient::Start()
```

AST · строки 169–181

```
171 Если (bRunning)
173   Возвращает FCaptureProtocolError(TEXT("The client is already started"))
176 Вызывает UdpReceiver->Start()
178 Записывает в bRunning значение true
180 Возвращает ResultOk
```

<a id="sym-857841"></a>

## UE::CaptureManager::FUdpClient::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 183 · function

```
TProtocolResult<void> UE::CaptureManager::FUdpClient::Stop()
```

AST · строки 183–199

```
185 Если (!bRunning)
187   Возвращает FCaptureProtocolError(TEXT("The client is already stopped"))
190 Вызывает UdpSocket->Close()
191 Вызывает UdpReceiver->Stop()
193 Записывает в UdpReceiver значение nullptr
194 Записывает в UdpSocket значение nullptr
196 Записывает в bRunning значение false
198 Возвращает ResultOk
```

<a id="sym-857842"></a>

## UE::CaptureManager::FUdpClient::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/Network/UdpClient.cpp, строка 201 · function

```
TProtocolResult<int32> UE::CaptureManager::FUdpClient::SendMessage(const TArray<uint8> & InPayload,const FString & InEndpoint)
```

AST · строки 201–256

```
203 Если (!UdpSocket)
205   Возвращает FCaptureProtocolError(TEXT("Udp socket not configured"))
208 Объявляет — FIPv4Endpoint Endpoint;
209 Вызывает FIPv4Endpoint::FromHostAndPort(InEndpoint, Endpoint)
212 Если (!Endpoint.Address.IsMulticastAddress())
214   Объявляет — TSharedRef<FInternetAddr> Address = Endpoint.ToInternetAddr();
215   Объявляет — int32 Sent = 0;
216   Если (!UdpSocket->SendTo(InPayload.GetData(), InPayload.Num(), Sent, *Address))
218     Возвращает FCaptureProtocolError(TEXT("Failed to send the data"))
220   Возвращает Sent
223 Объявляет — TSharedRef<FInternetAddr> GroupAddr = Endpoint.ToInternetAddr();
224 Объявляет — TArray<TSharedRef<FInternetAddr>> Nics = EnumerateInterfaces();
226 Если (Nics.IsEmpty())
229   Вызывает UE_LOGF(LogUdpClient, Warning, "No network interfaces detected")
230   Возвращает 0
233 Объявляет — int32 SentOnAny = 0;
234 Объявляет — int32 SuccessCount = 0;
235 Перебор — for (const TSharedRef<FInternetAddr>& Nic : Nics)
237   Если (!UdpSocket->SetMulticastInterface(*Nic))
239     Переходит к следующей итерации — continue;
242   Объявляет — int32 Sent = 0;
243   Если (UdpSocket->SendTo(InPayload.GetData(), InPayload.Num(), Sent, *GroupAddr))
245     Записывает в SentOnAny значение Sent
246     Операция — ++SuccessCount
250 Если (SuccessCount == 0)
252   Возвращает FCaptureProtocolError(TEXT("Failed to send multicast on any interface"))
255 Возвращает SentOnAny
```

<a id="sym-857843"></a>

## DEFINE_LOG_CATEGORY_STATIC

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/ProcessRunner/ProcessRunner.cpp, строка 10 · prototype

```
DEFINE_LOG_CATEGORY_STATIC(LogCaptureManagerProcessRunner,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-857844"></a>

## UE::CaptureManager::FProcessRunner::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/ProcessRunner/ProcessRunner.cpp, строка 15 · function

```
FProcessRunnerResult UE::CaptureManager::FProcessRunner::Run(const FString & InProcessPath,const FString & InProcessArguments,const FStopToken * InStopToken,const TOptional<int32> InTimeoutSeconds)
```

AST с фрагментами · строки 15–153

```
21 Вызывает UE_LOGF(LogCaptureManagerProcessRunner, Log, "Executing \"%ls\" with arguments \"%ls\"", *FPaths::GetCleanFilename(InProcessPath), *InProcessArguments)
23 Объявляет — void* StdOutReadPipe = nullptr;
24 Объявляет — void* StdOutWritePipe = nullptr;
26 Объявляет — void* StdErrReadPipe = nullptr;
27 Объявляет — void* StdErrWritePipe = nullptr;
29 Объявляет — void* StdInReadPipe = nullptr;
30 Объявляет — void* StdInWritePipe = nullptr;
32 Операция — ON_SCOPE_EXIT { FPlatformProcess::ClosePipe(StdOutReadPipe, StdOutWritePipe)
35 Вызывает FPlatformProcess::ClosePipe(StdErrReadPipe, StdErrWritePipe)
36 Вызывает FPlatformProcess::ClosePipe(StdInReadPipe, StdInWritePipe)
```

<a id="sym-857845"></a>

## UE::CaptureManager::FProcessRunner::ReadPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/ProcessRunner/ProcessRunner.cpp, строка 155 · function

```
TArray<uint8> UE::CaptureManager::FProcessRunner::ReadPipe(void * InPipe)
```

AST · строки 155–164

```
157 Объявляет — TArray<uint8> Output;
158 Объявляет — bool Read = FPlatformProcess::ReadPipeToArray(InPipe, Output);
159 Если (!Read)
161   Вызывает Output.Empty()
163 Возвращает Output
```

<a id="sym-857846"></a>

## UE::CaptureManager::FProcessRunner::DrainPipe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Private/ProcessRunner/ProcessRunner.cpp, строка 166 · function

```
TArray<uint8> UE::CaptureManager::FProcessRunner::DrainPipe(void * InPipe)
```

AST · строки 166–176

```
168 Объявляет — TArray<uint8> Drained;
169 Объявляет — TArray<uint8> Fragment;
170 Тело цикла — do
172   Записывает в Fragment значение ReadPipe(InPipe)
173   Вызывает Drained.Append(Fragment)
170 Условие продолжения — (!Fragment.IsEmpty())
175 Возвращает Drained
```

<a id="sym-857847"></a>

## UE::CaptureManager::SanitizePackagePath

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Asset/CaptureAssetSanitization.h, строка 10 · prototype

```
void UE::CaptureManager::SanitizePackagePath(FString & OutPath,FString::ElementType InReplaceWith=TEXT ('_'))
```

[Разбор связанной реализации](symbols-0858.md#sym-857718)

Комментарий исходника

```
Replaces any invalid package path characters
```

<a id="sym-857848"></a>

## UE::CaptureManager::SanitizeAssetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Asset/CaptureAssetSanitization.h, строка 13 · prototype

```
void UE::CaptureManager::SanitizeAssetName(FString & OutPath,FString::ElementType InReplaceWith=TEXT ('_'))
```

[Разбор связанной реализации](symbols-0858.md#sym-857719)

Комментарий исходника

```
Replaces any invalid object name characters
```

<a id="sym-857849"></a>

## UE::CaptureManager::FCallbackSynchronizer::DECLARE_DELEGATE

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 53 · prototype

```
UE::CaptureManager::FCallbackSynchronizer::DECLARE_DELEGATE(FAfterAllDelegate)
```

Явное объявление · строки 53–53

```
Объявляет одноадресный делегат. Аргументы объявления — (FAfterAllDelegate). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:20  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void())
```

<a id="sym-857850"></a>

## UE::CaptureManager::FCallbackSynchronizer::FCallbackSynchronizer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 55 · prototype

```
UE_API UE::CaptureManager::FCallbackSynchronizer::FCallbackSynchronizer()
```

[Разбор связанной реализации](symbols-0858.md#sym-857720)

<a id="sym-857851"></a>

## UE::CaptureManager::FCallbackSynchronizer::~FCallbackSynchronizer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 56 · prototype

```
UE_API UE::CaptureManager::FCallbackSynchronizer::~FCallbackSynchronizer()
```

[Разбор связанной реализации](symbols-0858.md#sym-857721)

<a id="sym-857852"></a>

## UE::CaptureManager::FCallbackSynchronizer::CreateCallback

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 59 · function

```
auto UE::CaptureManager::FCallbackSynchronizer::CreateCallback(FCallback && InCallback)
```

AST · строки 59–63

```
61 Операция — using FIdentityFnArgs = typename FFunctionTraits<FCallback>::FnArgs;
62 Возвращает FMakeCallbackInternal<FIdentityFnArgs>::Get(AsShared(), MoveTemp(InCallback))
```

<a id="sym-857853"></a>

## UE::CaptureManager::FCallbackSynchronizer::AfterAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 65 · prototype

```
UE_API void UE::CaptureManager::FCallbackSynchronizer::AfterAll(FAfterAllDelegate InAfterAllDelegate,bool bExecuteIfCounterZero=true)
```

[Разбор связанной реализации](symbols-0858.md#sym-857722)

<a id="sym-857854"></a>

## UE::CaptureManager::FCallbackSynchronizer::Create

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 67 · prototype

```
UE_API TSharedPtr<FCallbackSynchronizer> UE::CaptureManager::FCallbackSynchronizer::Create()
```

[Разбор связанной реализации](symbols-0858.md#sym-857723)

<a id="sym-857855"></a>

## UE::CaptureManager::FCallbackSynchronizer::FMakeCallbackInternal::Get

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 78 · function

```
auto UE::CaptureManager::FCallbackSynchronizer::FMakeCallbackInternal::Get(TSharedPtr<FCallbackSynchronizer> InCallbackSynchronizer,LT && InUserFn)
```

AST с фрагментами · строки 78–89

```
80 Операция — InCallbackSynchronizer->Counter++
82 Возвращает [CallbackSynchronizer = MoveTemp(InCallbackSynchronizer), UserFn(MoveTemp(InUserFn))](Args&& ... InArgs) mutable { UserFn(Forward<Args>(InArgs) ...); CallbackSynchronizer->Decrease(); }
```

<a id="sym-857856"></a>

## UE::CaptureManager::FCallbackSynchronizer::FMakeCallbackInternal::Get::__anona421b6d80102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 84 · function

```
UE::CaptureManager::FCallbackSynchronizer::FMakeCallbackInternal::Get::__anona421b6d80102(Args&& ... InArgs)
```

Лямбда AST · строки 84–88

```
82 Захват лямбды — [CallbackSynchronizer = MoveTemp(InCallbackSynchronizer), UserFn
85 Вызывает UserFn(Forward<Args>(InArgs) ...)
87 Вызывает CallbackSynchronizer->Decrease()
```

<a id="sym-857857"></a>

## UE::CaptureManager::FCallbackSynchronizer::Decrease

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CallbackSynchronizer.h, строка 92 · prototype

```
UE_API void UE::CaptureManager::FCallbackSynchronizer::Decrease()
```

[Разбор связанной реализации](symbols-0858.md#sym-857724)

<a id="sym-857858"></a>

## UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 22 · prototype

```
UE_API UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager()
```

[Разбор связанной реализации](symbols-0858.md#sym-857725)

<a id="sym-857859"></a>

## UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 23 · prototype

```
UE_API UE::CaptureManager::FCaptureTimerManager::FCaptureTimerManager(const float Resolution)
```

[Разбор связанной реализации](symbols-0858.md#sym-857726)

<a id="sym-857860"></a>

## UE::CaptureManager::FCaptureTimerManager::~FCaptureTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 25 · prototype

```
UE_API UE::CaptureManager::FCaptureTimerManager::~FCaptureTimerManager()
```

[Разбор связанной реализации](symbols-0858.md#sym-857727)

<a id="sym-857861"></a>

## UE::CaptureManager::FCaptureTimerManager::AddTimer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 27 · prototype

```
UE_API FTimerHandle UE::CaptureManager::FCaptureTimerManager::AddTimer(FTimerDelegate InDelegate,float InRate,bool InbLoop=false,float InFirstDelay=0.f)
```

[Разбор связанной реализации](symbols-0858.md#sym-857728)

<a id="sym-857862"></a>

## UE::CaptureManager::FCaptureTimerManager::RemoveTimer

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 28 · prototype

```
UE_API void UE::CaptureManager::FCaptureTimerManager::RemoveTimer(FTimerHandle Handle)
```

[Разбор связанной реализации](symbols-0858.md#sym-857730)

<a id="sym-857863"></a>

## UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::FTimerManagerRunnable

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 37 · prototype

```
UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::FTimerManagerRunnable(FCaptureTimerManager * InOwner,const float InResolution)
```

[Разбор связанной реализации](symbols-0858.md#sym-857731)

<a id="sym-857864"></a>

## UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 39 · prototype

```
uint32 UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Run()
```

[Разбор связанной реализации](symbols-0858.md#sym-857732)

<a id="sym-857865"></a>

## UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/CaptureTimerManager.h, строка 40 · prototype

```
void UE::CaptureManager::FCaptureTimerManager::FTimerManagerRunnable::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857733)

<a id="sym-857866"></a>

## UE::CaptureManager::FCaptureEvent::GetName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Event.h, строка 28 · prototype

```
UE_API const FString & UE::CaptureManager::FCaptureEvent::GetName() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857735)

<a id="sym-857867"></a>

## UE::CaptureManager::FCaptureEvent::~FCaptureEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Event.h, строка 29 · prototype

```
UE_API UE::CaptureManager::FCaptureEvent::~FCaptureEvent()
```

[Разбор связанной реализации](symbols-0858.md#sym-857736)

<a id="sym-857868"></a>

## UE::CaptureManager::FCaptureEvent::FCaptureEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Event.h, строка 32 · prototype

```
UE_API UE::CaptureManager::FCaptureEvent::FCaptureEvent(FString InName)
```

[Разбор связанной реализации](symbols-0858.md#sym-857734)

<a id="sym-857869"></a>

## UE::CaptureManager::ICaptureEventSource::GetAvailableEvents

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Event.h, строка 57 · prototype

```
TArray<FString> UE::CaptureManager::ICaptureEventSource::GetAvailableEvents() const
```

Явное объявление · строки 57–57

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857870"></a>

## UE::CaptureManager::ICaptureEventSource::SubscribeToEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Event.h, строка 58 · prototype

```
void UE::CaptureManager::ICaptureEventSource::SubscribeToEvent(const FString & InEventName,FCaptureEventHandler InHandler)
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857871"></a>

## UE::CaptureManager::ICaptureEventSource::UnsubscribeAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Event.h, строка 59 · prototype

```
void UE::CaptureManager::ICaptureEventSource::UnsubscribeAll()
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857872"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::~FCaptureEventSourceBase

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 16 · prototype

```
UE_API UE::CaptureManager::Private::FCaptureEventSourceBase::~FCaptureEventSourceBase()
```

[Разбор связанной реализации](symbols-0858.md#sym-857737)

<a id="sym-857873"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::GetAvailableEvents

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 19 · prototype

```
UE_API TArray<FString> UE::CaptureManager::Private::FCaptureEventSourceBase::GetAvailableEvents() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857738)

<a id="sym-857874"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::SubscribeToEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 21 · prototype

```
UE_API void UE::CaptureManager::Private::FCaptureEventSourceBase::SubscribeToEvent(const FString & InEventName,FCaptureEventHandler InHandler)
```

[Разбор связанной реализации](symbols-0858.md#sym-857739)

Комментарий исходника

```
NOTE: SubscribeToEvent() must not be called from an event handler that is being executed on the same thread
```

<a id="sym-857875"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::UnsubscribeAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 22 · prototype

```
UE_API void UE::CaptureManager::Private::FCaptureEventSourceBase::UnsubscribeAll()
```

[Разбор связанной реализации](symbols-0858.md#sym-857740)

<a id="sym-857876"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::RegisterEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 25 · prototype

```
UE_API void UE::CaptureManager::Private::FCaptureEventSourceBase::RegisterEvent(const FString & InEventName)
```

[Разбор связанной реализации](symbols-0858.md#sym-857741)

<a id="sym-857877"></a>

## UE::CaptureManager::Private::FCaptureEventSourceBase::PublishEventInternal

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 26 · prototype

```
UE_API void UE::CaptureManager::Private::FCaptureEventSourceBase::PublishEventInternal(TSharedPtr<const FCaptureEvent> InEvent) const
```

[Разбор связанной реализации](symbols-0858.md#sym-857742)

<a id="sym-857878"></a>

## UE::CaptureManager::FCaptureEventSource::PublishEvent

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 42 · function

```
void UE::CaptureManager::FCaptureEventSource::PublishEvent(Args &&...InArgs) const
```

AST · строки 42–45

```
44 Вызывает PublishEventInternal(MakeShared<const EventType>(Forward<Args>(InArgs)...))
```

<a id="sym-857879"></a>

## UE::CaptureManager::FCaptureEventSource::PublishEventPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 47 · function

```
void UE::CaptureManager::FCaptureEventSource::PublishEventPtr(TSharedPtr<const FCaptureEvent> InEvent) const
```

AST · строки 47–50

```
49 Вызывает PublishEventInternal(MoveTemp(InEvent))
```

<a id="sym-857880"></a>

## UE::CaptureManager::FCaptureEventSourceWithLimiter::FCaptureEventSourceWithLimiter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 60 · function

```
UE::CaptureManager::FCaptureEventSourceWithLimiter::FCaptureEventSourceWithLimiter(int32 InThresholdMillis)
```

AST · строки 60–62

```
60 Инициализирует — : ThresholdMillis(InThresholdMillis), LastPublish(0)
61 Пустое тело функции.
```

<a id="sym-857881"></a>

## UE::CaptureManager::FCaptureEventSourceWithLimiter::PublishIfThresholdReached

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 73 · function

```
bool UE::CaptureManager::FCaptureEventSourceWithLimiter::PublishIfThresholdReached(bool bInForcePublish,EventArgs &&...InEventArgs)
```

AST · строки 73–87

```
75 Объявляет — int64 LastPublishLocal = LastPublish.load();
76 Объявляет — int64 Now = FDateTime::Now().GetTicks();
78 Если (bInForcePublish || IsThresholdPassed(LastPublishLocal, Now))
82   Вызывает LastPublish.compare_exchange_strong(LastPublishLocal, Now)
83   Вызывает PublishEventInternal(MakeShared<const EventType>(Forward<EventArgs>(InEventArgs)...))
84   Возвращает true
86 Возвращает false
```

<a id="sym-857882"></a>

## UE::CaptureManager::FCaptureEventSourceWithLimiter::PublishEventIgnoreThresholdPtr

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 91 · function

```
void UE::CaptureManager::FCaptureEventSourceWithLimiter::PublishEventIgnoreThresholdPtr(TSharedPtr<const FCaptureEvent> InEvent)
```

AST · строки 91–94

```
93 Вызывает PublishEventInternal(MoveTemp(InEvent))
```

<a id="sym-857883"></a>

## UE::CaptureManager::FCaptureEventSourceWithLimiter::PublishEventIgnoreThreshold

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 97 · function

```
void UE::CaptureManager::FCaptureEventSourceWithLimiter::PublishEventIgnoreThreshold(EventArgs &&...InEventArgs)
```

AST · строки 97–100

```
99 Вызывает PublishEventPtr(MakeShared<const EventType>(Forward<EventArgs>(InEventArgs)...))
```

<a id="sym-857884"></a>

## UE::CaptureManager::FCaptureEventSourceWithLimiter::IsThresholdPassed

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/EventSourceUtils.h, строка 105 · function

```
bool UE::CaptureManager::FCaptureEventSourceWithLimiter::IsThresholdPassed(const FDateTime & InLastPublish,const FDateTime & InNow) const
```

AST · строки 105–109

```
107 Объявляет — FTimespan TimespanElapsed = InNow - InLastPublish;
108 Возвращает TimespanElapsed.GetTotalMilliseconds() >= ThresholdMillis
```

<a id="sym-857885"></a>

## UE::CaptureManager::CallOnGameThread

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/HelperFunctions.h, строка 11 · prototype

```
void UE::CaptureManager::CallOnGameThread(TFunction<void ()> InFunction)
```

[Разбор связанной реализации](symbols-0858.md#sym-857756)

Комментарий исходника

```
Sends InFunction to be called on the GameThread and waits for the result
```

<a id="sym-857886"></a>

## UE::CaptureManager::Private::GetThreadType

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 21 · function

```
ENamedThreads::Type UE::CaptureManager::Private::GetThreadType(EDelegateExecutionThread InThread)
```

AST · строки 21–33

```
23 Выбор ветви — switch (InThread)
25   Ветка EDelegateExecutionThread::GameThread
26     Возвращает ENamedThreads::GameThread
27   Ветка EDelegateExecutionThread::AnyThread
28     Возвращает ENamedThreads::AnyThread
29   Ветка EDelegateExecutionThread::InternalThread
30   Ветка default
31     Возвращает ENamedThreads::UnusedAnchor
```

<a id="sym-857887"></a>

## UE::CaptureManager::Private::ExecuteDelegate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 36 · function

```
void UE::CaptureManager::Private::ExecuteDelegate(TDelegate<void (Args...)> InDelegate,EDelegateExecutionThread InThread,Args &&...InArgs)
```

AST · строки 36–56

```
38 Объявляет — ENamedThreads::Type ThreadToExecuteOn = GetThreadType(InThread);
40 Если (ThreadToExecuteOn == ENamedThreads::UnusedAnchor || (ThreadToExecuteOn == ENamedThreads::GameThread && IsInGameThread()))
42   Вызывает InDelegate.Execute(Forward<Args>(InArgs)...)
44   Завершает вызов без значения
47 Объявляет — TDelegate<void()> Task = TDelegate<void()>::CreateLambda([InDelegate = (MoveTemp(InDelegate))](Args... InArgs) { InDelegate.Execute(Forward<Args>(InArgs)...); }, Forward<Args>(InArgs)...);
52 Вызывает AsyncTask(ThreadToExecuteOn, [InTask = MoveTemp(Task)]() { InTask.Execute(); })
```

<a id="sym-857888"></a>

## UE::CaptureManager::Private::ExecuteDelegate::__anon6e9a25e50102

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 48 · function

```
UE::CaptureManager::Private::ExecuteDelegate::__anon6e9a25e50102(Args... InArgs)
```

Лямбда AST · строки 48–50

```
47 Захват лямбды — [InDelegate = (MoveTemp(InDelegate))]
49 Вызывает InDelegate.Execute(Forward<Args>(InArgs)...)
```

<a id="sym-857889"></a>

## UE::CaptureManager::Private::ExecuteDelegate::__anon6e9a25e50202

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 53 · function

```
UE::CaptureManager::Private::ExecuteDelegate::__anon6e9a25e50202()
```

Лямбда AST · строки 53–55

```
52 Захват лямбды — [InTask = MoveTemp(Task)]
54 Вызывает InTask.Execute()
```

<a id="sym-857890"></a>

## UE::CaptureManager::TManagedDelegate::TManagedDelegate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 66 · prototype

```
UE::CaptureManager::TManagedDelegate::TManagedDelegate()
```

Явное объявление · строки 66–66

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857891"></a>

## UE::CaptureManager::TManagedDelegate::TManagedDelegate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 69 · function

```
UE::CaptureManager::TManagedDelegate::TManagedDelegate(Func InFunc,EDelegateExecutionThread InThread=EDelegateExecutionThread::GameThread)
```

AST · строки 69–72

```
70 Инициализирует — : TManagedDelegate(Type::CreateLambda(MoveTemp(InFunc)), InThread)
71 Пустое тело функции.
```

<a id="sym-857892"></a>

## UE::CaptureManager::TManagedDelegate::TManagedDelegate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 74 · function

```
UE::CaptureManager::TManagedDelegate::TManagedDelegate(Type InDelegate,EDelegateExecutionThread InThread=EDelegateExecutionThread::GameThread)
```

AST · строки 74–78

```
75 Инициализирует — : Delegate(MoveTemp(InDelegate)) , ExecutionThread(InThread)
77 Пустое тело функции.
```

<a id="sym-857893"></a>

## UE::CaptureManager::TManagedDelegate::operator ()

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 80 · function

```
void UE::CaptureManager::TManagedDelegate::operator ()(Args...InArgs)
```

AST · строки 80–86

```
82 Если (Delegate.IsBound())
84   Вызывает Private::ExecuteDelegate(Delegate, ExecutionThread, Forward<Args>(InArgs)...)
```

<a id="sym-857894"></a>

## UE::CaptureManager::TManagedDelegate::operator ()

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 88 · function

```
void UE::CaptureManager::TManagedDelegate::operator ()(Args...InArgs) const
```

AST · строки 88–94

```
90 Если (Delegate.IsBound())
92   Вызывает Private::ExecuteDelegate(Delegate, ExecutionThread, Forward<Args>(InArgs)...)
```

<a id="sym-857895"></a>

## UE::CaptureManager::TManagedMulticastDelegate::TManagedMulticastDelegate

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 108 · prototype

```
UE::CaptureManager::TManagedMulticastDelegate::TManagedMulticastDelegate()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857896"></a>

## UE::CaptureManager::TManagedMulticastDelegate::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 111 · function

```
void UE::CaptureManager::TManagedMulticastDelegate::Add(Func InFunc,EDelegateExecutionThread InThread=EDelegateExecutionThread::GameThread)
```

AST · строки 111–114

```
113 Вызывает Add(DelegateType::CreateLambda(MoveTemp(InFunc)), InThread)
```

<a id="sym-857897"></a>

## UE::CaptureManager::TManagedMulticastDelegate::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 116 · function

```
void UE::CaptureManager::TManagedMulticastDelegate::Add(DelegateType InDelegate,EDelegateExecutionThread InThread=EDelegateExecutionThread::GameThread)
```

AST · строки 116–122

```
118 Вызывает Delegate.AddLambda([InDelegate = MoveTemp(InDelegate), InThread](Args... InArgs) mutable { Private::ExecuteDelegate(InDelegate, InThread, Forward<Args>(InArgs)...); })
```

<a id="sym-857898"></a>

## UE::CaptureManager::TManagedMulticastDelegate::Add::__anon6e9a25e50302

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 119 · function

```
UE::CaptureManager::TManagedMulticastDelegate::Add::__anon6e9a25e50302(Args... InArgs)
```

Лямбда AST · строки 119–121

```
118 Захват лямбды — [InDelegate = MoveTemp(InDelegate), InThread]
120 Вызывает Private::ExecuteDelegate(InDelegate, InThread, Forward<Args>(InArgs)...)
```

<a id="sym-857899"></a>

## UE::CaptureManager::TManagedMulticastDelegate::operator ()

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 124 · function

```
void UE::CaptureManager::TManagedMulticastDelegate::operator ()(Args...InArgs)
```

AST · строки 124–127

```
126 Вызывает Delegate.Broadcast(Forward<Args>(InArgs)...)
```

<a id="sym-857900"></a>

## UE::CaptureManager::TManagedMulticastDelegate::operator ()

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/ManagedDelegate.h, строка 129 · function

```
void UE::CaptureManager::TManagedMulticastDelegate::operator ()(Args...InArgs) const
```

AST · строки 129–132

```
131 Вызывает Delegate.Broadcast(Forward<Args>(InArgs)...)
```

<a id="sym-857901"></a>

## UE::CaptureManager::TMonitor::TMonitor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 18 · function

```
TMonitor UE::CaptureManager::TMonitor::TMonitor(Args &&...InArgs)
```

AST · строки 18–21

```
19 Инициализирует — : Object(Forward<Args>(InArgs)...)
20 Пустое тело функции.
```

<a id="sym-857902"></a>

## UE::CaptureManager::TMonitor::TMonitor

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 23 · function

```
UE::CaptureManager::TMonitor::TMonitor(T InObject)
```

AST · строки 23–26

```
24 Инициализирует — : Object(MoveTemp(InObject))
25 Пустое тело функции.
```

<a id="sym-857903"></a>

## UE::CaptureManager::TMonitor::FHelper::FHelper

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 31 · function

```
UE::CaptureManager::TMonitor::FHelper::FHelper(TMonitor * InOwner)
```

AST · строки 31–35

```
32 Инициализирует — : Owner(InOwner) , ScopeLock(&InOwner->Mutex)
34 Пустое тело функции.
```

<a id="sym-857904"></a>

## UE::CaptureManager::TMonitor::FHelper::operator ->

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 37 · function

```
T * UE::CaptureManager::TMonitor::FHelper::operator ->()
```

Применяет унарный оператор & к Owner->Object и возвращает результат.

AST · строки 37–40

```
39 Возвращает &Owner->Object
```

<a id="sym-857905"></a>

## UE::CaptureManager::TMonitor::FHelper::operator *

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 42 · function

```
T & UE::CaptureManager::TMonitor::FHelper::operator *()
```

Границы Ctags · строки 42–45

```
44 Возвращает Owner->Object
```

<a id="sym-857906"></a>

## UE::CaptureManager::TMonitor::operator ->

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 53 · function

```
FHelper UE::CaptureManager::TMonitor::operator ->()
```

Возвращает результат FHelper с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 53–56

```
55 Возвращает FHelper(this)
```

<a id="sym-857907"></a>

## UE::CaptureManager::TMonitor::Lock

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 58 · function

```
FHelper UE::CaptureManager::TMonitor::Lock()
```

Возвращает результат FHelper с аргументами this. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 58–61

```
60 Возвращает FHelper(this)
```

<a id="sym-857908"></a>

## UE::CaptureManager::TMonitor::GetUnsafe

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 63 · function

```
T & UE::CaptureManager::TMonitor::GetUnsafe()
```

Границы Ctags · строки 63–66

```
65 Возвращает Object
```

<a id="sym-857909"></a>

## UE::CaptureManager::TMonitor::Claim

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Monitor.h, строка 68 · function

```
T UE::CaptureManager::TMonitor::Claim()
```

Возвращает результат MoveTemp с аргументами Object. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 68–71

```
70 Возвращает MoveTemp(Object)
```

<a id="sym-857910"></a>

## UE::CaptureManager::TQueueRunner::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 21 · function

```
UE::CaptureManager::TQueueRunner::DECLARE_DELEGATE_OneParam(FOnProcess,T InElem)
```

Границы Ctags · строки 21–28

```
27 Вызывает Thread.Reset(FRunnableThread::Create(this, TEXT("Queue Runner"), 128 * 1024, TPri_Normal, FPlatformAffinity::GetPoolThreadMask()))
```

<a id="sym-857911"></a>

## UE::CaptureManager::TQueueRunner::~TQueueRunner

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 30 · function

```
UE::CaptureManager::TQueueRunner::~TQueueRunner()
```

AST · строки 30–36

```
32 Если (Thread)
34   Вызывает Thread->Kill(true)
```

<a id="sym-857912"></a>

## UE::CaptureManager::TQueueRunner::Add

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 38 · function

```
void UE::CaptureManager::TQueueRunner::Add(T InElement)
```

AST · строки 38–46

```
41 Объявляет — FScopeLock lock(&Mutex);
42 Вызывает Queue.Enqueue(MoveTemp(InElement))
45 Вызывает Event->Trigger()
```

<a id="sym-857913"></a>

## UE::CaptureManager::TQueueRunner::Empty

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 48 · function

```
void UE::CaptureManager::TQueueRunner::Empty()
```

AST · строки 48–52

```
50 Объявляет — FScopeLock lock(&Mutex);
51 Вызывает Queue.Empty()
```

<a id="sym-857914"></a>

## UE::CaptureManager::TQueueRunner::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 54 · function

```
bool UE::CaptureManager::TQueueRunner::IsRunning() const
```

Возвращает результат bRunning.load без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 54–57

```
56 Возвращает bRunning.load()
```

<a id="sym-857915"></a>

## UE::CaptureManager::TQueueRunner::Run

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 61 · function

```
uint32 UE::CaptureManager::TQueueRunner::Run()
```

AST · строки 61–86

```
63 Записывает в bRunning значение true
65 Объявляет — T Elem;
67 Цикл с условием — while (bRunning.load())
69   Вызывает Event->Wait()
71   Цикл — for (;;)
74     Объявляет — FScopeLock Lock(&Mutex);
75     Если (!Queue.Dequeue(Elem))
77       Выходит из ближайшего цикла или switch — break;
81     Вызывает OnProcess.ExecuteIfBound(MoveTemp(Elem))
85 Возвращает 0
```

<a id="sym-857916"></a>

## UE::CaptureManager::TQueueRunner::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/QueueRunner.h, строка 88 · function

```
void UE::CaptureManager::TQueueRunner::Stop()
```

AST · строки 88–93

```
90 Вызывает bRunning.store(false)
92 Вызывает Event->Trigger()
```

<a id="sym-857917"></a>

## UE::CaptureManager::FStopToken::FStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 18 · prototype

```
UE::CaptureManager::FStopToken::FStopToken()
```

Явное объявление · строки 18–18

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857918"></a>

## UE::CaptureManager::FStopToken::FStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 19 · prototype

```
UE::CaptureManager::FStopToken::FStopToken(const FStopToken & InOther)
```

Явное объявление · строки 19–19

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857919"></a>

## UE::CaptureManager::FStopToken::FStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 20 · prototype

```
UE::CaptureManager::FStopToken::FStopToken(FStopToken && InOther)
```

Явное объявление · строки 20–20

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857920"></a>

## UE::CaptureManager::FStopToken::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 21 · prototype

```
FStopToken & UE::CaptureManager::FStopToken::operator =(const FStopToken & InOther)
```

Явное объявление · строки 21–21

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857921"></a>

## UE::CaptureManager::FStopToken::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 22 · prototype

```
FStopToken & UE::CaptureManager::FStopToken::operator =(FStopToken && InOther)
```

Явное объявление · строки 22–22

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857922"></a>

## UE::CaptureManager::FStopToken::IsStopRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 24 · prototype

```
UE_API bool UE::CaptureManager::FStopToken::IsStopRequested() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857759)

<a id="sym-857923"></a>

## UE::CaptureManager::FStopToken::FStopToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 30 · prototype

```
UE_API UE::CaptureManager::FStopToken::FStopToken(TWeakPtr<const FSharedState> InSharedState)
```

[Разбор связанной реализации](symbols-0858.md#sym-857758)

<a id="sym-857924"></a>

## UE::CaptureManager::FStopRequester::FStopRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 38 · prototype

```
UE_API UE::CaptureManager::FStopRequester::FStopRequester()
```

[Разбор связанной реализации](symbols-0858.md#sym-857760)

<a id="sym-857925"></a>

## UE::CaptureManager::FStopRequester::FStopRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 40 · prototype

```
UE::CaptureManager::FStopRequester::FStopRequester(const FStopRequester & InOther)
```

Явное объявление · строки 40–40

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857926"></a>

## UE::CaptureManager::FStopRequester::FStopRequester

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 41 · prototype

```
UE::CaptureManager::FStopRequester::FStopRequester(FStopRequester && InOther)
```

Явное объявление · строки 41–41

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857927"></a>

## UE::CaptureManager::FStopRequester::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 42 · prototype

```
FStopRequester & UE::CaptureManager::FStopRequester::operator =(const FStopRequester & InOther)
```

Явное объявление · строки 42–42

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857928"></a>

## UE::CaptureManager::FStopRequester::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 43 · prototype

```
FStopRequester & UE::CaptureManager::FStopRequester::operator =(FStopRequester && InOther)
```

Явное объявление · строки 43–43

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857929"></a>

## UE::CaptureManager::FStopRequester::RequestStop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 45 · prototype

```
UE_API void UE::CaptureManager::FStopRequester::RequestStop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857761)

<a id="sym-857930"></a>

## UE::CaptureManager::FStopRequester::IsStopRequested

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 46 · prototype

```
UE_API bool UE::CaptureManager::FStopRequester::IsStopRequested() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857762)

<a id="sym-857931"></a>

## UE::CaptureManager::FStopRequester::CreateToken

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/StopToken.h, строка 48 · prototype

```
UE_API FStopToken UE::CaptureManager::FStopRequester::CreateToken() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857763)

<a id="sym-857932"></a>

## UE::CaptureManager::FCancelableAsyncTask::FCancelableAsyncTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Task.h, строка 21 · prototype

```
UE_API UE::CaptureManager::FCancelableAsyncTask::FCancelableAsyncTask(FTaskFunction InTaskFunction)
```

[Разбор связанной реализации](symbols-0858.md#sym-857767)

<a id="sym-857933"></a>

## UE::CaptureManager::FCancelableAsyncTask::~FCancelableAsyncTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Task.h, строка 23 · prototype

```
UE_API UE::CaptureManager::FCancelableAsyncTask::~FCancelableAsyncTask()
```

[Разбор связанной реализации](symbols-0858.md#sym-857768)

<a id="sym-857934"></a>

## UE::CaptureManager::FCancelableAsyncTask::IsDone

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Task.h, строка 25 · prototype

```
UE_API bool UE::CaptureManager::FCancelableAsyncTask::IsDone()
```

[Разбор связанной реализации](symbols-0858.md#sym-857769)

<a id="sym-857935"></a>

## UE::CaptureManager::FCancelableAsyncTask::StartSync

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Task.h, строка 27 · prototype

```
UE_API void UE::CaptureManager::FCancelableAsyncTask::StartSync()
```

[Разбор связанной реализации](symbols-0858.md#sym-857770)

<a id="sym-857936"></a>

## UE::CaptureManager::FCancelableAsyncTask::StartAsync

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Task.h, строка 28 · prototype

```
UE_API void UE::CaptureManager::FCancelableAsyncTask::StartAsync()
```

[Разбор связанной реализации](symbols-0858.md#sym-857771)

<a id="sym-857937"></a>

## UE::CaptureManager::FCancelableAsyncTask::Cancel

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/Task.h, строка 30 · prototype

```
UE_API void UE::CaptureManager::FCancelableAsyncTask::Cancel()
```

[Разбор связанной реализации](symbols-0858.md#sym-857772)

<a id="sym-857938"></a>

## UE::CaptureManager::FTaskProgress::DECLARE_DELEGATE_OneParam

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 20 · prototype

```
UE::CaptureManager::FTaskProgress::DECLARE_DELEGATE_OneParam(FProgressReporter,double InProgress)
```

Явное объявление · строки 20–20

```
Объявляет одноадресный делегат. Аргументы объявления — (FProgressReporter,double InProgress). Вызов макроса создаёт тип; выполнение привязанных обработчиков происходит при обращении к экземпляру делегата.
Source/Runtime/Core/Public/Delegates/DelegateCombinations.h:48  UE_PRIVATE_DECLARE_DELEGATE(DelegateName, void(Param1Type))
```

<a id="sym-857939"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 26 · prototype

```
UE_API UE::CaptureManager::FTaskProgress::FTask::FTask()
```

[Разбор связанной реализации](symbols-0858.md#sym-857773)

<a id="sym-857940"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 28 · prototype

```
UE_API UE::CaptureManager::FTaskProgress::FTask::FTask(const FTask & InTask)
```

[Разбор связанной реализации](symbols-0858.md#sym-857776)

<a id="sym-857941"></a>

## UE::CaptureManager::FTaskProgress::FTask::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 29 · prototype

```
UE_API FTask & UE::CaptureManager::FTaskProgress::FTask::operator =(const FTask & InTask)
```

[Разбор связанной реализации](symbols-0858.md#sym-857777)

<a id="sym-857942"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 31 · prototype

```
UE_API UE::CaptureManager::FTaskProgress::FTask::FTask(FTask && InTask)
```

[Разбор связанной реализации](symbols-0858.md#sym-857774)

<a id="sym-857943"></a>

## UE::CaptureManager::FTaskProgress::FTask::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 32 · prototype

```
UE_API FTask & UE::CaptureManager::FTaskProgress::FTask::operator =(FTask && InTask)
```

[Разбор связанной реализации](symbols-0858.md#sym-857775)

<a id="sym-857944"></a>

## UE::CaptureManager::FTaskProgress::FTask::Update

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 34 · prototype

```
UE_API void UE::CaptureManager::FTaskProgress::FTask::Update(double InProgress)
```

[Разбор связанной реализации](symbols-0858.md#sym-857779)

<a id="sym-857945"></a>

## UE::CaptureManager::FTaskProgress::FTask::FTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 38 · prototype

```
UE_API UE::CaptureManager::FTaskProgress::FTask::FTask(TWeakPtr<FTaskProgress> InTaskProgress,int32 InId)
```

[Разбор связанной реализации](symbols-0858.md#sym-857778)

<a id="sym-857946"></a>

## UE::CaptureManager::FTaskProgress::FTaskProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 46 · prototype

```
UE_API UE::CaptureManager::FTaskProgress::FTaskProgress(uint32 InAmountOfWork,FProgressReporter InReport)
```

[Разбор связанной реализации](symbols-0858.md#sym-857780)

<a id="sym-857947"></a>

## UE::CaptureManager::FTaskProgress::SetReportThreshold

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 47 · prototype

```
UE_API void UE::CaptureManager::FTaskProgress::SetReportThreshold(double InReportThresholdPercent)
```

[Разбор связанной реализации](symbols-0858.md#sym-857781)

<a id="sym-857948"></a>

## UE::CaptureManager::FTaskProgress::StartTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 49 · prototype

```
UE_API FTask UE::CaptureManager::FTaskProgress::StartTask()
```

[Разбор связанной реализации](symbols-0858.md#sym-857782)

<a id="sym-857949"></a>

## UE::CaptureManager::FTaskProgress::GetTotalProgress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 51 · prototype

```
UE_API double UE::CaptureManager::FTaskProgress::GetTotalProgress() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857783)

<a id="sym-857950"></a>

## UE::CaptureManager::FTaskProgress::Update

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 55 · prototype

```
UE_API void UE::CaptureManager::FTaskProgress::Update(int32 InTaskToUpdate,double InProgress)
```

[Разбор связанной реализации](symbols-0858.md#sym-857784)

<a id="sym-857951"></a>

## UE::CaptureManager::FTaskProgress::Report

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskProgress.h, строка 56 · prototype

```
UE_API void UE::CaptureManager::FTaskProgress::Report()
```

[Разбор связанной реализации](symbols-0858.md#sym-857785)

<a id="sym-857952"></a>

## UE::CaptureManager::FTaskWaiter::FTaskWaiter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskWaiter.h, строка 15 · prototype

```
UE_API UE::CaptureManager::FTaskWaiter::FTaskWaiter()
```

[Разбор связанной реализации](symbols-0858.md#sym-857786)

<a id="sym-857953"></a>

## UE::CaptureManager::FTaskWaiter::~FTaskWaiter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskWaiter.h, строка 16 · prototype

```
UE_API UE::CaptureManager::FTaskWaiter::~FTaskWaiter()
```

[Разбор связанной реализации](symbols-0858.md#sym-857787)

<a id="sym-857954"></a>

## UE::CaptureManager::FTaskWaiter::CreateTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskWaiter.h, строка 18 · prototype

```
UE_API bool UE::CaptureManager::FTaskWaiter::CreateTask()
```

[Разбор связанной реализации](symbols-0858.md#sym-857788)

<a id="sym-857955"></a>

## UE::CaptureManager::FTaskWaiter::FinishTask

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskWaiter.h, строка 19 · prototype

```
UE_API void UE::CaptureManager::FTaskWaiter::FinishTask()
```

[Разбор связанной реализации](symbols-0858.md#sym-857789)

<a id="sym-857956"></a>

## UE::CaptureManager::FTaskWaiter::WaitForAll

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Async/TaskWaiter.h, строка 20 · prototype

```
UE_API void UE::CaptureManager::FTaskWaiter::WaitForAll()
```

[Разбор связанной реализации](symbols-0858.md#sym-857790)

<a id="sym-857957"></a>

## FCaptureUtilsModule::StartupModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/CaptureUtilsModule.h, строка 15 · prototype

```
UE_API void FCaptureUtilsModule::StartupModule()
```

[Разбор связанной реализации](symbols-0858.md#sym-857791)

<a id="sym-857958"></a>

## FCaptureUtilsModule::ShutdownModule

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/CaptureUtilsModule.h, строка 16 · prototype

```
UE_API void FCaptureUtilsModule::ShutdownModule()
```

[Разбор связанной реализации](symbols-0858.md#sym-857792)

<a id="sym-857959"></a>

## FCaptureUtilsModule::GetTimerManager

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/CaptureUtilsModule.h, строка 18 · prototype

```
UE_API TSharedRef<UE::CaptureManager::FCaptureTimerManager> FCaptureUtilsModule::GetTimerManager()
```

[Разбор связанной реализации](symbols-0858.md#sym-857793)

<a id="sym-857960"></a>

## UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 18 · prototype

```
UE_API UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError()
```

[Разбор связанной реализации](symbols-0858.md#sym-857794)

<a id="sym-857961"></a>

## UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 19 · prototype

```
UE_API UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError(FString InMessage,int32 InCode=0)
```

[Разбор связанной реализации](symbols-0858.md#sym-857795)

<a id="sym-857962"></a>

## UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 21 · prototype

```
UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError(const FCaptureProtocolError & InOther)
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857963"></a>

## UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 22 · prototype

```
UE::CaptureManager::FCaptureProtocolError::FCaptureProtocolError(FCaptureProtocolError && InOther)
```

Явное объявление · строки 22–22

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857964"></a>

## UE::CaptureManager::FCaptureProtocolError::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 24 · prototype

```
FCaptureProtocolError & UE::CaptureManager::FCaptureProtocolError::operator =(const FCaptureProtocolError & InOther)
```

Явное объявление · строки 24–24

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857965"></a>

## UE::CaptureManager::FCaptureProtocolError::operator =

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 25 · prototype

```
FCaptureProtocolError & UE::CaptureManager::FCaptureProtocolError::operator =(FCaptureProtocolError && InOther)
```

Явное объявление · строки 25–25

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-857966"></a>

## UE::CaptureManager::FCaptureProtocolError::GetMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 27 · prototype

```
UE_API const FString & UE::CaptureManager::FCaptureProtocolError::GetMessage() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857796)

<a id="sym-857967"></a>

## UE::CaptureManager::FCaptureProtocolError::GetCode

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 28 · prototype

```
UE_API int32 UE::CaptureManager::FCaptureProtocolError::GetCode() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857797)

<a id="sym-857968"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 45 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(ValueType && InValueType)
```

AST · строки 45–48

```
46 Инициализирует — : Base(MakeValue(MoveTemp(InValueType)))
47 Пустое тело функции.
```

<a id="sym-857969"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 50 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(const ValueType & InValueType)
```

AST · строки 50–53

```
51 Инициализирует — : Base(MakeValue(InValueType))
52 Пустое тело функции.
```

<a id="sym-857970"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 55 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(FCaptureProtocolError && InErrorType)
```

AST · строки 55–58

```
56 Инициализирует — : Base(MakeError(MoveTemp(InErrorType)))
57 Пустое тело функции.
```

<a id="sym-857971"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 60 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(const FCaptureProtocolError & InErrorType)
```

AST · строки 60–63

```
61 Инициализирует — : Base(MakeError(InErrorType))
62 Пустое тело функции.
```

<a id="sym-857972"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 66 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(TInPlaceType<ValueType> &&,ArgTypes &&...Args)
```

AST · строки 66–69

```
67 Инициализирует — : Base(MakeValue(Forward<ArgTypes>(Args)...))
68 Пустое тело функции.
```

<a id="sym-857973"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 72 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(TInPlaceType<FCaptureProtocolError> &&,ArgTypes &&...Args)
```

AST · строки 72–75

```
73 Инициализирует — : Base(MakeError(Forward<ArgTypes>(Args)...))
74 Пустое тело функции.
```

<a id="sym-857974"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 87 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(TInPlaceType<void>)
```

AST · строки 87–90

```
88 Инициализирует — : Base(MakeValue())
89 Пустое тело функции.
```

<a id="sym-857975"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 92 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(FCaptureProtocolError && InErrorType)
```

AST · строки 92–95

```
93 Инициализирует — : Base(MakeError(MoveTemp(InErrorType)))
94 Пустое тело функции.
```

<a id="sym-857976"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 97 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(const FCaptureProtocolError & InErrorType)
```

AST · строки 97–100

```
98 Инициализирует — : Base(MakeError(InErrorType))
99 Пустое тело функции.
```

<a id="sym-857977"></a>

## UE::CaptureManager::TProtocolResult::TProtocolResult

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/Error.h, строка 103 · function

```
UE::CaptureManager::TProtocolResult::TProtocolResult(ArgTypes &&...Args)
```

AST · строки 103–106

```
104 Инициализирует — : Base(MakeError(Forward<ArgTypes>(Args)...))
105 Пустое тело функции.
```

<a id="sym-857978"></a>

## UE::CaptureManager::GetLocalIpAddress

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/NetworkMisc.h, строка 11 · prototype

```
TOptional<FString> UE::CaptureManager::GetLocalIpAddress()
```

[Разбор связанной реализации](symbols-0858.md#sym-857798)

<a id="sym-857979"></a>

## UE::CaptureManager::GetLocalHostName

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/NetworkMisc.h, строка 12 · prototype

```
TOptional<FString> UE::CaptureManager::GetLocalHostName()
```

[Разбор связанной реализации](symbols-0858.md#sym-857799)

<a id="sym-857980"></a>

## UE::CaptureManager::GetLocalHostNameChecked

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/NetworkMisc.h, строка 13 · prototype

```
FString UE::CaptureManager::GetLocalHostNameChecked()
```

[Разбор связанной реализации](symbols-0858.md#sym-857800)

<a id="sym-857981"></a>

## UE::CaptureManager::FTcpClient::FTcpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 40 · prototype

```
UE_API UE::CaptureManager::FTcpClient::FTcpClient()
```

[Разбор связанной реализации](symbols-0858.md#sym-857801)

<a id="sym-857982"></a>

## UE::CaptureManager::FTcpClient::~FTcpClient

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 41 · prototype

```
UE_API UE::CaptureManager::FTcpClient::~FTcpClient()
```

[Разбор связанной реализации](symbols-0858.md#sym-857802)

<a id="sym-857983"></a>

## UE::CaptureManager::FTcpClient::Init

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 43 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpClient::Init()
```

[Разбор связанной реализации](symbols-0858.md#sym-857803)

<a id="sym-857984"></a>

## UE::CaptureManager::FTcpClient::Start

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 45 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpClient::Start(const FString & InServerAddress)
```

[Разбор связанной реализации](symbols-0858.md#sym-857804)

Комментарий исходника

```
Blocking function until connection is established
```

<a id="sym-857985"></a>

## UE::CaptureManager::FTcpClient::Stop

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 46 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpClient::Stop()
```

[Разбор связанной реализации](symbols-0858.md#sym-857805)

<a id="sym-857986"></a>

## UE::CaptureManager::FTcpClient::IsRunning

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 48 · prototype

```
UE_API bool UE::CaptureManager::FTcpClient::IsRunning() const
```

[Разбор связанной реализации](symbols-0858.md#sym-857806)

<a id="sym-857987"></a>

## UE::CaptureManager::FTcpClient::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 50 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpClient::SendMessage(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0858.md#sym-857807)

<a id="sym-857988"></a>

## UE::CaptureManager::FTcpClient::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 51 · prototype

```
UE_API TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpClient::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=ITcpSocketReader::DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0858.md#sym-857808)

<a id="sym-857989"></a>

## UE::CaptureManager::FTcpClientReader::FTcpClientReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 63 · prototype

```
UE_API UE::CaptureManager::FTcpClientReader::FTcpClientReader(FTcpClient & InClient)
```

[Разбор связанной реализации](symbols-0858.md#sym-857809)

<a id="sym-857990"></a>

## UE::CaptureManager::FTcpClientReader::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 65 · prototype

```
UE_API TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpClientReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0858.md#sym-857810)

<a id="sym-857991"></a>

## UE::CaptureManager::FTcpClientWriter::FTcpClientWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 74 · prototype

```
UE_API UE::CaptureManager::FTcpClientWriter::FTcpClientWriter(FTcpClient & InClient)
```

[Разбор связанной реализации](symbols-0858.md#sym-857811)

<a id="sym-857992"></a>

## UE::CaptureManager::FTcpClientWriter::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpClient.h, строка 76 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpClientWriter::SendMessage(const TArray<uint8> & InPayload)
```

[Разбор связанной реализации](symbols-0858.md#sym-857812)

<a id="sym-857993"></a>

## UE::CaptureManager::ITcpSocketReader::~ITcpSocketReader

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpReaderWriter.h, строка 17 · prototype

```
UE::CaptureManager::ITcpSocketReader::~ITcpSocketReader()
```

Явное объявление · строки 17–17

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857994"></a>

## UE::CaptureManager::ITcpSocketReader::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpReaderWriter.h, строка 19 · prototype

```
TProtocolResult<TArray<uint8>> UE::CaptureManager::ITcpSocketReader::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=DefaultWaitTimeoutMs)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857995"></a>

## UE::CaptureManager::ITcpSocketWriter::~ITcpSocketWriter

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpReaderWriter.h, строка 25 · prototype

```
UE::CaptureManager::ITcpSocketWriter::~ITcpSocketWriter()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-857996"></a>

## UE::CaptureManager::ITcpSocketWriter::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpReaderWriter.h, строка 27 · prototype

```
TProtocolResult<void> UE::CaptureManager::ITcpSocketWriter::SendMessage(const TArray<uint8> & InPayload)
```

Явное объявление · строки 27–27

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-857997"></a>

## UE::CaptureManager::FTcpClientHandler::FTcpClientHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 39 · prototype

```
UE_API UE::CaptureManager::FTcpClientHandler::FTcpClientHandler(FSocketPtr InSocket,FString InEndpoint)
```

[Разбор связанной реализации](symbols-0858.md#sym-857813)

<a id="sym-857998"></a>

## UE::CaptureManager::FTcpClientHandler::~FTcpClientHandler

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 40 · prototype

```
UE_API UE::CaptureManager::FTcpClientHandler::~FTcpClientHandler()
```

[Разбор связанной реализации](symbols-0858.md#sym-857814)

<a id="sym-857999"></a>

## UE::CaptureManager::FTcpClientHandler::SendMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 42 · prototype

```
UE_API TProtocolResult<void> UE::CaptureManager::FTcpClientHandler::SendMessage(const TArray<uint8> & InData)
```

[Разбор связанной реализации](symbols-0858.md#sym-857815)

<a id="sym-858000"></a>

## UE::CaptureManager::FTcpClientHandler::ReceiveMessage

Plugins/VirtualProduction/CaptureManager/CaptureManagerCore/Source/CaptureUtils/Public/Network/TcpServer.h, строка 43 · prototype

```
UE_API TProtocolResult<TArray<uint8>> UE::CaptureManager::FTcpClientHandler::ReceiveMessage(const uint64 InSize,const uint32 InWaitTimeoutMs=ITcpSocketReader::DefaultWaitTimeoutMs)
```

[Разбор связанной реализации](symbols-0858.md#sym-857816)

