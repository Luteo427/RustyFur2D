# Записи 2017001–2018000

[По модулям](README.md) · [Предыдущий том](symbols-2017.md) · [Следующий том](symbols-2019.md)

<a id="sym-2017001"></a>

## dcsctp::RRSendQueue::ThresholdWatcher::Increase

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 120 · function

```
void dcsctp::RRSendQueue::ThresholdWatcher::Increase(size_t bytes)
```

AST · строки 120–120

```
120 Обновляет value_ операцией += с bytes
```

<a id="sym-2017002"></a>

## dcsctp::RRSendQueue::ThresholdWatcher::Decrease

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 123 · prototype

```
void dcsctp::RRSendQueue::ThresholdWatcher::Decrease(size_t bytes)
```

Комментарий исходника

```
Decreases the value and triggers `on_threshold_reached` if it's at or
below `low_threshold()`.
```

<a id="sym-2017003"></a>

## dcsctp::RRSendQueue::ThresholdWatcher::value

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 125 · function

```
size_t dcsctp::RRSendQueue::ThresholdWatcher::value() const
```

AST · строки 125–125

```
125 Возвращает value_
```

<a id="sym-2017004"></a>

## dcsctp::RRSendQueue::ThresholdWatcher::low_threshold

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 126 · function

```
size_t dcsctp::RRSendQueue::ThresholdWatcher::low_threshold() const
```

AST · строки 126–126

```
126 Возвращает low_threshold_
```

<a id="sym-2017005"></a>

## dcsctp::RRSendQueue::ThresholdWatcher::SetLowThreshold

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 127 · prototype

```
void dcsctp::RRSendQueue::ThresholdWatcher::SetLowThreshold(size_t low_threshold)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017006"></a>

## dcsctp::RRSendQueue::OutgoingStream::OutgoingStream

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 138 · function

```
dcsctp::RRSendQueue::OutgoingStream::OutgoingStream(RRSendQueue * parent,StreamScheduler * scheduler,StreamID stream_id,StreamPriority priority,std::function<void ()> on_buffered_amount_low,const DcSctpSocketHandoverState::OutgoingStream * state=nullptr)
```

AST · строки 138–150

```
145 Инициализирует — : parent_(*parent), scheduler_stream_(scheduler->CreateStream(this, stream_id, priority)), next_unordered_mid_(MID(state ? state->next_unordered_mid : 0)), next_ordered_mid_(MID(state ? state->next_ordered_mid : 0)), next_ssn_(SSN(state ? state->next_ssn : 0)), buffered_amount_(std::move(on_buffered_amount_low))
150 Пустое тело функции.
```

<a id="sym-2017007"></a>

## dcsctp::RRSendQueue::OutgoingStream::stream_id

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 152 · function

```
StreamID dcsctp::RRSendQueue::OutgoingStream::stream_id() const
```

Возвращает результат scheduler_stream_->stream_id без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–152

```
152 Возвращает scheduler_stream_->stream_id()
```

<a id="sym-2017008"></a>

## dcsctp::RRSendQueue::OutgoingStream::Add

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 155 · prototype

```
void dcsctp::RRSendQueue::OutgoingStream::Add(DcSctpMessage message,MessageAttributes attributes)
```

Комментарий исходника

```
Enqueues a message to this stream.
```

<a id="sym-2017009"></a>

## dcsctp::RRSendQueue::OutgoingStream::Produce

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 158 · prototype

```
absl::optional<SendQueue::DataToSend> dcsctp::RRSendQueue::OutgoingStream::Produce(TimeMs now,size_t max_size)
```

Комментарий исходника

```
Implementing `StreamScheduler::StreamProducer`.
```

<a id="sym-2017010"></a>

## dcsctp::RRSendQueue::OutgoingStream::bytes_to_send_in_next_message

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 160 · prototype

```
size_t dcsctp::RRSendQueue::OutgoingStream::bytes_to_send_in_next_message() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017011"></a>

## dcsctp::RRSendQueue::OutgoingStream::buffered_amount

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 162 · function

```
const ThresholdWatcher & dcsctp::RRSendQueue::OutgoingStream::buffered_amount() const
```

Границы Ctags · строки 162–162

```
162 Возвращает buffered_amount_
```

<a id="sym-2017012"></a>

## dcsctp::RRSendQueue::OutgoingStream::buffered_amount

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 163 · function

```
ThresholdWatcher & dcsctp::RRSendQueue::OutgoingStream::buffered_amount()
```

Границы Ctags · строки 163–163

```
163 Возвращает buffered_amount_
```

<a id="sym-2017013"></a>

## dcsctp::RRSendQueue::OutgoingStream::Discard

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 166 · prototype

```
bool dcsctp::RRSendQueue::OutgoingStream::Discard(IsUnordered unordered,MID message_id)
```

Комментарий исходника

```
Discards a partially sent message, see `SendQueue::Discard`.
```

<a id="sym-2017014"></a>

## dcsctp::RRSendQueue::OutgoingStream::Pause

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 169 · prototype

```
void dcsctp::RRSendQueue::OutgoingStream::Pause()
```

Комментарий исходника

```
Pauses this stream, which is used before resetting it.
```

<a id="sym-2017015"></a>

## dcsctp::RRSendQueue::OutgoingStream::Resume

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 172 · prototype

```
void dcsctp::RRSendQueue::OutgoingStream::Resume()
```

Комментарий исходника

```
Resumes a paused stream.
```

<a id="sym-2017016"></a>

## dcsctp::RRSendQueue::OutgoingStream::IsReadyToBeReset

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 174 · function

```
bool dcsctp::RRSendQueue::OutgoingStream::IsReadyToBeReset() const
```

Результат определяет оператор == для левого операнда pause_state_ и правого операнда PauseState::kPaused.

AST · строки 174–176

```
175 Возвращает pause_state_ == PauseState::kPaused
```

<a id="sym-2017017"></a>

## dcsctp::RRSendQueue::OutgoingStream::IsResetting

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 178 · function

```
bool dcsctp::RRSendQueue::OutgoingStream::IsResetting() const
```

Результат определяет оператор == для левого операнда pause_state_ и правого операнда PauseState::kResetting.

AST · строки 178–178

```
178 Возвращает pause_state_ == PauseState::kResetting
```

<a id="sym-2017018"></a>

## dcsctp::RRSendQueue::OutgoingStream::SetAsResetting

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 180 · function

```
void dcsctp::RRSendQueue::OutgoingStream::SetAsResetting()
```

AST · строки 180–183

```
181 Вызывает RTC_DCHECK(pause_state_ == PauseState::kPaused)
182 Записывает в pause_state_ значение PauseState::kResetting
```

<a id="sym-2017019"></a>

## dcsctp::RRSendQueue::OutgoingStream::Reset

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 186 · prototype

```
void dcsctp::RRSendQueue::OutgoingStream::Reset()
```

Комментарий исходника

```
Resets this stream, meaning MIDs and SSNs are set to zero.
```

<a id="sym-2017020"></a>

## dcsctp::RRSendQueue::OutgoingStream::has_partially_sent_message

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 189 · prototype

```
bool dcsctp::RRSendQueue::OutgoingStream::has_partially_sent_message() const
```

Комментарий исходника

```
Indicates if this stream has a partially sent message in it.
```

<a id="sym-2017021"></a>

## dcsctp::RRSendQueue::OutgoingStream::priority

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 191 · function

```
StreamPriority dcsctp::RRSendQueue::OutgoingStream::priority() const
```

Возвращает результат scheduler_stream_->priority без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 191–191

```
191 Возвращает scheduler_stream_->priority()
```

<a id="sym-2017022"></a>

## dcsctp::RRSendQueue::OutgoingStream::SetPriority

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 192 · function

```
void dcsctp::RRSendQueue::OutgoingStream::SetPriority(StreamPriority priority)
```

Передаёт управление scheduler_stream_->SetPriority с аргументами priority. Сам вызов записан как отдельная инструкция.

AST · строки 192–194

```
193 Вызывает scheduler_stream_->SetPriority(priority)
```

<a id="sym-2017023"></a>

## dcsctp::RRSendQueue::OutgoingStream::AddHandoverState

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 196 · prototype

```
void dcsctp::RRSendQueue::OutgoingStream::AddHandoverState(DcSctpSocketHandoverState::OutgoingStream & state) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017024"></a>

## dcsctp::RRSendQueue::OutgoingStream::Item::Item

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 222 · function

```
dcsctp::RRSendQueue::OutgoingStream::Item::Item(DcSctpMessage msg,MessageAttributes attributes)
```

AST · строки 222–226

```
223 Инициализирует — : message(std::move(msg)), attributes(std::move(attributes)), remaining_offset(0), remaining_size(message.payload().size())
226 Пустое тело функции.
```

<a id="sym-2017025"></a>

## dcsctp::RRSendQueue::OutgoingStream::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 241 · prototype

```
bool dcsctp::RRSendQueue::OutgoingStream::IsConsistent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017026"></a>

## dcsctp::RRSendQueue::OutgoingStream::HandleMessageExpired

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 242 · prototype

```
void dcsctp::RRSendQueue::OutgoingStream::HandleMessageExpired(OutgoingStream::Item & item)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017027"></a>

## dcsctp::RRSendQueue::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 261 · prototype

```
bool dcsctp::RRSendQueue::IsConsistent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017028"></a>

## dcsctp::RRSendQueue::GetOrCreateStreamInfo

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 262 · prototype

```
OutgoingStream & dcsctp::RRSendQueue::GetOrCreateStreamInfo(StreamID stream_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017029"></a>

## dcsctp::RRSendQueue::Produce

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/rr_send_queue.h, строка 263 · prototype

```
absl::optional<DataToSend> dcsctp::RRSendQueue::Produce(std::map<StreamID,OutgoingStream>::iterator it,TimeMs now,size_t max_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017030"></a>

## dcsctp::SendQueue::DataToSend::DataToSend

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 30 · function

```
dcsctp::SendQueue::DataToSend::DataToSend(Data data)
```

AST · строки 30–30

```
30 Инициализирует — : data(std::move(data))
30 Пустое тело функции.
```

<a id="sym-2017031"></a>

## dcsctp::SendQueue::~SendQueue

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 43 · prototype

```
dcsctp::SendQueue::~SendQueue()
```

Явное объявление · строки 43–43

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017032"></a>

## dcsctp::SendQueue::Produce

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 54 · prototype

```
absl::optional<DataToSend> dcsctp::SendQueue::Produce(TimeMs now,size_t max_size)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017033"></a>

## dcsctp::SendQueue::Discard

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 70 · prototype

```
bool dcsctp::SendQueue::Discard(IsUnordered unordered,StreamID stream_id,MID message_id)
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017034"></a>

## dcsctp::SendQueue::PrepareResetStream

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 89 · prototype

```
void dcsctp::SendQueue::PrepareResetStream(StreamID stream_id)
```

Явное объявление · строки 89–89

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017035"></a>

## dcsctp::SendQueue::HasStreamsReadyToBeReset

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 92 · prototype

```
bool dcsctp::SendQueue::HasStreamsReadyToBeReset() const
```

Явное объявление · строки 92–92

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017036"></a>

## dcsctp::SendQueue::GetStreamsReadyToBeReset

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 98 · prototype

```
std::vector<StreamID> dcsctp::SendQueue::GetStreamsReadyToBeReset()
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017037"></a>

## dcsctp::SendQueue::CommitResetStreams

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 103 · prototype

```
void dcsctp::SendQueue::CommitResetStreams()
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017038"></a>

## dcsctp::SendQueue::RollbackResetStreams

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 111 · prototype

```
void dcsctp::SendQueue::RollbackResetStreams()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017039"></a>

## dcsctp::SendQueue::Reset

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 118 · prototype

```
void dcsctp::SendQueue::Reset()
```

Явное объявление · строки 118–118

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017040"></a>

## dcsctp::SendQueue::buffered_amount

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 122 · prototype

```
size_t dcsctp::SendQueue::buffered_amount(StreamID stream_id) const
```

Явное объявление · строки 122–122

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017041"></a>

## dcsctp::SendQueue::total_buffered_amount

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 125 · prototype

```
size_t dcsctp::SendQueue::total_buffered_amount() const
```

Явное объявление · строки 125–125

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017042"></a>

## dcsctp::SendQueue::buffered_amount_low_threshold

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 128 · prototype

```
size_t dcsctp::SendQueue::buffered_amount_low_threshold(StreamID stream_id) const
```

Явное объявление · строки 128–128

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017043"></a>

## dcsctp::SendQueue::SetBufferedAmountLowThreshold

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 131 · prototype

```
void dcsctp::SendQueue::SetBufferedAmountLowThreshold(StreamID stream_id,size_t bytes)
```

Явное объявление · строки 131–131

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017044"></a>

## dcsctp::SendQueue::EnableMessageInterleaving

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/send_queue.h, строка 138 · prototype

```
void dcsctp::SendQueue::EnableMessageInterleaving(bool enabled)
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017045"></a>

## dcsctp::StreamScheduler::VirtualTime::VirtualTime

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 67 · function

```
dcsctp::StreamScheduler::VirtualTime::VirtualTime(const UnderlyingType & v)
```

AST · строки 67–68

```
68 Инициализирует — : webrtc::StrongAlias<class VirtualTimeTag, double>(v)
68 Пустое тело функции.
```

<a id="sym-2017046"></a>

## dcsctp::StreamScheduler::VirtualTime::Zero

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 70 · function

```
VirtualTime dcsctp::StreamScheduler::VirtualTime::Zero()
```

Возвращает результат VirtualTime с аргументами 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 70–70

```
70 Возвращает VirtualTime(0)
```

<a id="sym-2017047"></a>

## dcsctp::StreamScheduler::InverseWeight::InverseWeight

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 75 · function

```
dcsctp::StreamScheduler::InverseWeight::InverseWeight(StreamPriority priority)
```

AST · строки 75–77

```
76 Инициализирует — : webrtc::StrongAlias<class InverseWeightTag, double>( 1.0 / std::max(static_cast<double>(*priority), 0.000001))
77 Пустое тело функции.
```

<a id="sym-2017048"></a>

## dcsctp::StreamScheduler::StreamProducer::~StreamProducer

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 83 · prototype

```
dcsctp::StreamScheduler::StreamProducer::~StreamProducer()
```

Явное объявление · строки 83–83

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017049"></a>

## dcsctp::StreamScheduler::StreamProducer::Produce

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 90 · prototype

```
absl::optional<SendQueue::DataToSend> dcsctp::StreamScheduler::StreamProducer::Produce(TimeMs now,size_t max_size)
```

Явное объявление · строки 90–90

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017050"></a>

## dcsctp::StreamScheduler::StreamProducer::bytes_to_send_in_next_message

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 96 · prototype

```
size_t dcsctp::StreamScheduler::StreamProducer::bytes_to_send_in_next_message() const
```

Явное объявление · строки 96–96

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017051"></a>

## dcsctp::StreamScheduler::Stream::stream_id

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 101 · function

```
StreamID dcsctp::StreamScheduler::Stream::stream_id() const
```

AST · строки 101–101

```
101 Возвращает stream_id_
```

<a id="sym-2017052"></a>

## dcsctp::StreamScheduler::Stream::priority

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 103 · function

```
StreamPriority dcsctp::StreamScheduler::Stream::priority() const
```

AST · строки 103–103

```
103 Возвращает priority_
```

<a id="sym-2017053"></a>

## dcsctp::StreamScheduler::Stream::SetPriority

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 104 · prototype

```
void dcsctp::StreamScheduler::Stream::SetPriority(StreamPriority priority)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017054"></a>

## dcsctp::StreamScheduler::Stream::MaybeMakeActive

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 109 · prototype

```
void dcsctp::StreamScheduler::Stream::MaybeMakeActive()
```

Комментарий исходника

```
Will activate the stream _if_ it has any data to send. That is, if the
callback to `bytes_to_send_in_next_message` returns non-zero. If the
callback returns zero, the stream will not be made active.
```

<a id="sym-2017055"></a>

## dcsctp::StreamScheduler::Stream::MakeInactive

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 113 · prototype

```
void dcsctp::StreamScheduler::Stream::MakeInactive()
```

Комментарий исходника

```
Will remove the stream from the list of active streams, and will not try
to produce data from it. To make it active again, call `MaybeMakeActive`.
```

<a id="sym-2017056"></a>

## dcsctp::StreamScheduler::Stream::ForceReschedule

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 118 · function

```
void dcsctp::StreamScheduler::Stream::ForceReschedule()
```

Передаёт управление parent_.ForceReschedule без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 118–118

```
118 Вызывает parent_.ForceReschedule()
```

<a id="sym-2017057"></a>

## dcsctp::StreamScheduler::Stream::Stream

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 123 · function

```
dcsctp::StreamScheduler::Stream::Stream(StreamScheduler * parent,StreamProducer * producer,StreamID stream_id,StreamPriority priority)
```

AST · строки 123–131

```
127 Инициализирует — : parent_(*parent), producer_(*producer), stream_id_(stream_id), priority_(priority), inverse_weight_(priority)
131 Пустое тело функции.
```

<a id="sym-2017058"></a>

## dcsctp::StreamScheduler::Stream::Produce

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 135 · prototype

```
absl::optional<SendQueue::DataToSend> dcsctp::StreamScheduler::Stream::Produce(TimeMs now,size_t max_size)
```

Комментарий исходника

```
Produces a message from this stream. This will only be called on streams
that have data.
```

<a id="sym-2017059"></a>

## dcsctp::StreamScheduler::Stream::MakeActive

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 137 · prototype

```
void dcsctp::StreamScheduler::Stream::MakeActive(size_t bytes_to_send_next)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017060"></a>

## dcsctp::StreamScheduler::Stream::ForceMarkInactive

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 138 · prototype

```
void dcsctp::StreamScheduler::Stream::ForceMarkInactive()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017061"></a>

## dcsctp::StreamScheduler::Stream::current_time

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 140 · function

```
VirtualTime dcsctp::StreamScheduler::Stream::current_time() const
```

AST · строки 140–140

```
140 Возвращает current_virtual_time_
```

<a id="sym-2017062"></a>

## dcsctp::StreamScheduler::Stream::next_finish_time

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 141 · function

```
VirtualTime dcsctp::StreamScheduler::Stream::next_finish_time() const
```

AST · строки 141–141

```
141 Возвращает next_finish_time_
```

<a id="sym-2017063"></a>

## dcsctp::StreamScheduler::Stream::bytes_to_send_in_next_message

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 142 · function

```
size_t dcsctp::StreamScheduler::Stream::bytes_to_send_in_next_message() const
```

Возвращает результат producer_.bytes_to_send_in_next_message без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 142–144

```
143 Возвращает producer_.bytes_to_send_in_next_message()
```

<a id="sym-2017064"></a>

## dcsctp::StreamScheduler::Stream::CalculateFinishTime

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 146 · prototype

```
VirtualTime dcsctp::StreamScheduler::Stream::CalculateFinishTime(size_t bytes_to_send_next) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017065"></a>

## dcsctp::StreamScheduler::StreamScheduler

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 160 · function

```
dcsctp::StreamScheduler::StreamScheduler(size_t mtu)
```

AST · строки 160–162

```
161 Инициализирует — : max_payload_bytes_(mtu - SctpPacket::kHeaderSize - IDataChunk::kHeaderSize)
162 Пустое тело функции.
```

<a id="sym-2017066"></a>

## dcsctp::StreamScheduler::CreateStream

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 164 · function

```
std::unique_ptr<Stream> dcsctp::StreamScheduler::CreateStream(StreamProducer * producer,StreamID stream_id,StreamPriority priority)
```

AST · строки 164–168

```
167 Возвращает absl::WrapUnique(new Stream(this, producer, stream_id, priority))
```

<a id="sym-2017067"></a>

## dcsctp::StreamScheduler::EnableMessageInterleaving

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 170 · function

```
void dcsctp::StreamScheduler::EnableMessageInterleaving(bool enabled)
```

Выполняет присваивание enable_message_interleaving_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 170–172

```
171 Записывает в enable_message_interleaving_ значение enabled
```

<a id="sym-2017068"></a>

## dcsctp::StreamScheduler::ForceReschedule

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 176 · function

```
void dcsctp::StreamScheduler::ForceReschedule()
```

Выполняет присваивание currently_sending_a_message_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 176–176

```
176 Записывает в currently_sending_a_message_ значение false
```

<a id="sym-2017069"></a>

## dcsctp::StreamScheduler::Produce

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 182 · prototype

```
absl::optional<SendQueue::DataToSend> dcsctp::StreamScheduler::Produce(TimeMs now,size_t max_size)
```

Комментарий исходника

```
Produces a fragment of data to send. The current wall time is specified as
`now` and will be used to skip chunks with expired limited lifetime. The
parameter `max_size` specifies the maximum amount of actual payload that
may be returned. If no data can be produced, `absl::nullopt` is returned.
```

<a id="sym-2017070"></a>

## dcsctp::StreamScheduler::ActiveStreamsForTesting

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 184 · prototype

```
std::set<StreamID> dcsctp::StreamScheduler::ActiveStreamsForTesting() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017071"></a>

## dcsctp::StreamScheduler::ActiveStreamComparator::operator ()

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 189 · function

```
bool dcsctp::StreamScheduler::ActiveStreamComparator::operator ()(Stream * a,Stream * b) const
```

AST · строки 189–196

```
190 Объявляет — VirtualTime a_vft = a->next_finish_time();
191 Объявляет — VirtualTime b_vft = b->next_finish_time();
192 Если (a_vft == b_vft)
193   Возвращает a->stream_id() < b->stream_id()
195 Возвращает a_vft < b_vft
```

<a id="sym-2017072"></a>

## dcsctp::StreamScheduler::IsConsistent

Source/ThirdParty/WebRTC/5414/Include/net/dcsctp/tx/stream_scheduler.h, строка 199 · prototype

```
bool dcsctp::StreamScheduler::IsConsistent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017073"></a>

## cricket::ActiveIceControllerFactoryInterface::~ActiveIceControllerFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_factory_interface.h, строка 32 · prototype

```
cricket::ActiveIceControllerFactoryInterface::~ActiveIceControllerFactoryInterface()
```

Явное объявление · строки 32–32

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017074"></a>

## cricket::ActiveIceControllerFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_factory_interface.h, строка 33 · prototype

```
std::unique_ptr<ActiveIceControllerInterface> cricket::ActiveIceControllerFactoryInterface::Create(const ActiveIceControllerFactoryArgs &)
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017075"></a>

## cricket::ActiveIceControllerInterface::~ActiveIceControllerInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 35 · prototype

```
cricket::ActiveIceControllerInterface::~ActiveIceControllerInterface()
```

Явное объявление · строки 35–35

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017076"></a>

## cricket::ActiveIceControllerInterface::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 38 · prototype

```
void cricket::ActiveIceControllerInterface::SetIceConfig(const IceConfig & config)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017077"></a>

## cricket::ActiveIceControllerInterface::OnConnectionAdded

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 41 · prototype

```
void cricket::ActiveIceControllerInterface::OnConnectionAdded(const Connection * connection)
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017078"></a>

## cricket::ActiveIceControllerInterface::OnConnectionSwitched

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 44 · prototype

```
void cricket::ActiveIceControllerInterface::OnConnectionSwitched(const Connection * connection)
```

Явное объявление · строки 44–44

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017079"></a>

## cricket::ActiveIceControllerInterface::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 47 · prototype

```
void cricket::ActiveIceControllerInterface::OnConnectionDestroyed(const Connection * connection)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017080"></a>

## cricket::ActiveIceControllerInterface::OnConnectionPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 51 · prototype

```
void cricket::ActiveIceControllerInterface::OnConnectionPinged(const Connection * connection)
```

Явное объявление · строки 51–51

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017081"></a>

## cricket::ActiveIceControllerInterface::OnConnectionUpdated

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 59 · prototype

```
void cricket::ActiveIceControllerInterface::OnConnectionUpdated(const Connection * connection)
```

Явное объявление · строки 59–59

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017082"></a>

## cricket::ActiveIceControllerInterface::GetUseCandidateAttribute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 62 · prototype

```
bool cricket::ActiveIceControllerInterface::GetUseCandidateAttribute(const Connection * connection,NominationMode mode,IceMode remote_ice_mode) const
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017083"></a>

## cricket::ActiveIceControllerInterface::OnSortAndSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 68 · prototype

```
void cricket::ActiveIceControllerInterface::OnSortAndSwitchRequest(IceSwitchReason reason)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017084"></a>

## cricket::ActiveIceControllerInterface::OnImmediateSortAndSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 71 · prototype

```
void cricket::ActiveIceControllerInterface::OnImmediateSortAndSwitchRequest(IceSwitchReason reason)
```

Явное объявление · строки 71–71

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017085"></a>

## cricket::ActiveIceControllerInterface::OnImmediateSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 75 · prototype

```
bool cricket::ActiveIceControllerInterface::OnImmediateSwitchRequest(IceSwitchReason reason,const Connection * selected)
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017086"></a>

## cricket::ActiveIceControllerInterface::FindNextPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/active_ice_controller_interface.h, строка 79 · prototype

```
const Connection * cricket::ActiveIceControllerInterface::FindNextPingableConnection()
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017087"></a>

## cricket::AsyncStunTCPSocket::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 28 · prototype

```
AsyncStunTCPSocket * cricket::AsyncStunTCPSocket::Create(rtc::Socket * socket,const rtc::SocketAddress & bind_address,const rtc::SocketAddress & remote_address)
```

Комментарий исходника

```
Binds and connects `socket` and creates AsyncTCPSocket for
it. Takes ownership of `socket`. Returns NULL if bind() or
connect() fail (`socket` is destroyed in that case).
```

<a id="sym-2017088"></a>

## cricket::AsyncStunTCPSocket::AsyncStunTCPSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 32 · prototype

```
cricket::AsyncStunTCPSocket::AsyncStunTCPSocket(rtc::Socket * socket)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017089"></a>

## cricket::AsyncStunTCPSocket::AsyncStunTCPSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 34 · prototype

```
cricket::AsyncStunTCPSocket::AsyncStunTCPSocket(const AsyncStunTCPSocket &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2017090"></a>

## cricket::AsyncStunTCPSocket::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 35 · prototype

```
AsyncStunTCPSocket & cricket::AsyncStunTCPSocket::operator =(const AsyncStunTCPSocket &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2017091"></a>

## cricket::AsyncStunTCPSocket::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 37 · prototype

```
int cricket::AsyncStunTCPSocket::Send(const void * pv,size_t cb,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017092"></a>

## cricket::AsyncStunTCPSocket::ProcessInput

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 40 · prototype

```
void cricket::AsyncStunTCPSocket::ProcessInput(char * data,size_t * len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017093"></a>

## cricket::AsyncStunTCPSocket::GetExpectedLength

Source/ThirdParty/WebRTC/5414/Include/p2p/base/async_stun_tcp_socket.h, строка 46 · prototype

```
size_t cricket::AsyncStunTCPSocket::GetExpectedLength(const void * data,size_t len,int * pad_bytes)
```

Комментарий исходника

```
This method returns the message hdr + length written in the header.
This method also returns the number of padding bytes needed/added to the
turn message. `pad_bytes` should be used only when `is_turn` is true.
```

<a id="sym-2017094"></a>

## webrtc::BasicAsyncResolverFactory::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_async_resolver_factory.h, строка 26 · prototype

```
rtc::AsyncResolverInterface * webrtc::BasicAsyncResolverFactory::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017095"></a>

## webrtc::WrappingAsyncDnsResolverFactory::WrappingAsyncDnsResolverFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_async_resolver_factory.h, строка 35 · function

```
webrtc::WrappingAsyncDnsResolverFactory::WrappingAsyncDnsResolverFactory(std::unique_ptr<AsyncResolverFactory> wrapped_factory)
```

AST · строки 35–38

```
37 Инициализирует — : owned_factory_(std::move(wrapped_factory)), wrapped_factory_(owned_factory_.get())
38 Пустое тело функции.
```

<a id="sym-2017096"></a>

## webrtc::WrappingAsyncDnsResolverFactory::WrappingAsyncDnsResolverFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_async_resolver_factory.h, строка 40 · function

```
webrtc::WrappingAsyncDnsResolverFactory::WrappingAsyncDnsResolverFactory(AsyncResolverFactory * non_owned_factory)
```

AST · строки 40–42

```
42 Инициализирует — : wrapped_factory_(non_owned_factory)
42 Пустое тело функции.
```

<a id="sym-2017097"></a>

## webrtc::WrappingAsyncDnsResolverFactory::CreateAndResolve

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_async_resolver_factory.h, строка 44 · prototype

```
std::unique_ptr<webrtc::AsyncDnsResolverInterface> webrtc::WrappingAsyncDnsResolverFactory::CreateAndResolve(const rtc::SocketAddress & addr,std::function<void ()> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017098"></a>

## webrtc::WrappingAsyncDnsResolverFactory::CreateAndResolve

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_async_resolver_factory.h, строка 48 · prototype

```
std::unique_ptr<webrtc::AsyncDnsResolverInterface> webrtc::WrappingAsyncDnsResolverFactory::CreateAndResolve(const rtc::SocketAddress & addr,int family,std::function<void ()> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017099"></a>

## webrtc::WrappingAsyncDnsResolverFactory::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_async_resolver_factory.h, строка 53 · prototype

```
std::unique_ptr<webrtc::AsyncDnsResolverInterface> webrtc::WrappingAsyncDnsResolverFactory::Create()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017100"></a>

## cricket::BasicIceController::BasicIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 28 · prototype

```
cricket::BasicIceController::BasicIceController(const IceControllerFactoryArgs & args)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017101"></a>

## cricket::BasicIceController::~BasicIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 29 · prototype

```
cricket::BasicIceController::~BasicIceController()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017102"></a>

## cricket::BasicIceController::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 31 · prototype

```
void cricket::BasicIceController::SetIceConfig(const IceConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017103"></a>

## cricket::BasicIceController::SetSelectedConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 32 · prototype

```
void cricket::BasicIceController::SetSelectedConnection(const Connection * selected_connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017104"></a>

## cricket::BasicIceController::AddConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 33 · prototype

```
void cricket::BasicIceController::AddConnection(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017105"></a>

## cricket::BasicIceController::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 34 · prototype

```
void cricket::BasicIceController::OnConnectionDestroyed(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017106"></a>

## cricket::BasicIceController::connections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 35 · function

```
rtc::ArrayView<const Connection * > cricket::BasicIceController::connections() const
```

AST · строки 35–39

```
36 Возвращает rtc::ArrayView<const Connection*>( const_cast<const Connection**>(connections_.data()), connections_.size())
```

<a id="sym-2017107"></a>

## cricket::BasicIceController::HasPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 41 · prototype

```
bool cricket::BasicIceController::HasPingableConnection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017108"></a>

## cricket::BasicIceController::SelectConnectionToPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 43 · prototype

```
PingResult cricket::BasicIceController::SelectConnectionToPing(int64_t last_ping_sent_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017109"></a>

## cricket::BasicIceController::GetUseCandidateAttr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 45 · prototype

```
bool cricket::BasicIceController::GetUseCandidateAttr(const Connection * conn,NominationMode mode,IceMode remote_ice_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017110"></a>

## cricket::BasicIceController::ShouldSwitchConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 49 · prototype

```
SwitchResult cricket::BasicIceController::ShouldSwitchConnection(IceSwitchReason reason,const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017111"></a>

## cricket::BasicIceController::SortAndSwitchConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 51 · prototype

```
SwitchResult cricket::BasicIceController::SortAndSwitchConnection(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017112"></a>

## cricket::BasicIceController::PruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 53 · prototype

```
std::vector<const Connection * > cricket::BasicIceController::PruneConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017113"></a>

## cricket::BasicIceController::FindNextPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 56 · prototype

```
const Connection * cricket::BasicIceController::FindNextPingableConnection()
```

Комментарий исходника

```
These methods are only for tests.
```

<a id="sym-2017114"></a>

## cricket::BasicIceController::MarkConnectionPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 57 · prototype

```
void cricket::BasicIceController::MarkConnectionPinged(const Connection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017115"></a>

## cricket::BasicIceController::weak

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 62 · function

```
bool cricket::BasicIceController::weak() const
```

AST · строки 62–64

```
63 Возвращает !selected_connection_ || selected_connection_->weak()
```

<a id="sym-2017116"></a>

## cricket::BasicIceController::weak_ping_interval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 66 · function

```
int cricket::BasicIceController::weak_ping_interval() const
```

AST · строки 66–69

```
67 Возвращает std::max(config_.ice_check_interval_weak_connectivity_or_default(), config_.ice_check_min_interval_or_default())
```

<a id="sym-2017117"></a>

## cricket::BasicIceController::strong_ping_interval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 71 · function

```
int cricket::BasicIceController::strong_ping_interval() const
```

AST · строки 71–74

```
72 Возвращает std::max(config_.ice_check_interval_strong_connectivity_or_default(), config_.ice_check_min_interval_or_default())
```

<a id="sym-2017118"></a>

## cricket::BasicIceController::check_receiving_interval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 76 · function

```
int cricket::BasicIceController::check_receiving_interval() const
```

AST · строки 76–79

```
77 Возвращает std::max(MIN_CHECK_RECEIVING_INTERVAL, config_.receiving_timeout_or_default() / 10)
```

<a id="sym-2017119"></a>

## cricket::BasicIceController::FindOldestConnectionNeedingTriggeredCheck

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 81 · prototype

```
const Connection * cricket::BasicIceController::FindOldestConnectionNeedingTriggeredCheck(int64_t now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017120"></a>

## cricket::BasicIceController::MorePingable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 84 · prototype

```
const Connection * cricket::BasicIceController::MorePingable(const Connection * conn1,const Connection * conn2)
```

Комментарий исходника

```
Between `conn1` and `conn2`, this function returns the one which should
be pinged first.
```

<a id="sym-2017121"></a>

## cricket::BasicIceController::MostLikelyToWork

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 88 · prototype

```
const Connection * cricket::BasicIceController::MostLikelyToWork(const Connection * conn1,const Connection * conn2)
```

Комментарий исходника

```
Select the connection which is Relay/Relay. If both of them are,
UDP relay protocol takes precedence.
```

<a id="sym-2017122"></a>

## cricket::BasicIceController::LeastRecentlyPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 91 · prototype

```
const Connection * cricket::BasicIceController::LeastRecentlyPinged(const Connection * conn1,const Connection * conn2)
```

Комментарий исходника

```
Compare the last_ping_sent time and return the one least recently pinged.
```

<a id="sym-2017123"></a>

## cricket::BasicIceController::IsPingable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 94 · prototype

```
bool cricket::BasicIceController::IsPingable(const Connection * conn,int64_t now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017124"></a>

## cricket::BasicIceController::IsBackupConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 95 · prototype

```
bool cricket::BasicIceController::IsBackupConnection(const Connection * conn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017125"></a>

## cricket::BasicIceController::WritableConnectionPastPingInterval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 98 · prototype

```
bool cricket::BasicIceController::WritableConnectionPastPingInterval(const Connection * conn,int64_t now) const
```

Комментарий исходника

```
Whether a writable connection is past its ping interval and needs to be
pinged again.
```

<a id="sym-2017126"></a>

## cricket::BasicIceController::CalculateActiveWritablePingInterval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 100 · prototype

```
int cricket::BasicIceController::CalculateActiveWritablePingInterval(const Connection * conn,int64_t now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017127"></a>

## cricket::BasicIceController::GetBestConnectionByNetwork

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 103 · prototype

```
std::map<const rtc::Network *,const Connection * > cricket::BasicIceController::GetBestConnectionByNetwork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017128"></a>

## cricket::BasicIceController::GetBestWritableConnectionPerNetwork

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 105 · prototype

```
std::vector<const Connection * > cricket::BasicIceController::GetBestWritableConnectionPerNetwork() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017129"></a>

## cricket::BasicIceController::ReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 107 · prototype

```
bool cricket::BasicIceController::ReadyToSend(const Connection * connection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017130"></a>

## cricket::BasicIceController::PresumedWritable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 108 · prototype

```
bool cricket::BasicIceController::PresumedWritable(const Connection * conn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017131"></a>

## cricket::BasicIceController::CompareCandidatePairNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 110 · prototype

```
int cricket::BasicIceController::CompareCandidatePairNetworks(const Connection * a,const Connection * b,absl::optional<rtc::AdapterType> network_preference) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017132"></a>

## cricket::BasicIceController::CompareConnectionStates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 122 · prototype

```
int cricket::BasicIceController::CompareConnectionStates(const Connection * a,const Connection * b,absl::optional<int64_t> receiving_unchanged_threshold,bool * missed_receiving_unchanged_threshold) const
```

Комментарий исходника

```
The methods below return a positive value if `a` is preferable to `b`,
a negative value if `b` is preferable, and 0 if they're equally preferable.
If `receiving_unchanged_threshold` is set, then when `b` is receiving and
`a` is not, returns a negative value only if `b` has been in receiving
state and `a` has been in not receiving state since
`receiving_unchanged_threshold` and sets
`missed_receiving_unchanged_threshold` to true otherwise.
```

<a id="sym-2017133"></a>

## cricket::BasicIceController::CompareConnectionCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 127 · prototype

```
int cricket::BasicIceController::CompareConnectionCandidates(const Connection * a,const Connection * b) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017134"></a>

## cricket::BasicIceController::CompareConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 134 · prototype

```
int cricket::BasicIceController::CompareConnections(const Connection * a,const Connection * b,absl::optional<int64_t> receiving_unchanged_threshold,bool * missed_receiving_unchanged_threshold) const
```

Комментарий исходника

```
Compares two connections based on the connection states
(writable/receiving/connected), nomination states, last data received time,
and static preferences. Does not include latency. Used by both sorting
and ShouldSwitchSelectedConnection().
Returns a positive value if `a` is better than `b`.
```

<a id="sym-2017135"></a>

## cricket::BasicIceController::HandleInitialSelectDampening

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_ice_controller.h, строка 139 · prototype

```
SwitchResult cricket::BasicIceController::HandleInitialSelectDampening(IceSwitchReason reason,const Connection * new_connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017136"></a>

## rtc::BasicPacketSocketFactory::BasicPacketSocketFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 33 · prototype

```
rtc::BasicPacketSocketFactory::BasicPacketSocketFactory(SocketFactory * socket_factory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017137"></a>

## rtc::BasicPacketSocketFactory::CreateUdpSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 36 · prototype

```
AsyncPacketSocket * rtc::BasicPacketSocketFactory::CreateUdpSocket(const SocketAddress & local_address,uint16_t min_port,uint16_t max_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017138"></a>

## rtc::BasicPacketSocketFactory::CreateServerTcpSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 39 · prototype

```
AsyncListenSocket * rtc::BasicPacketSocketFactory::CreateServerTcpSocket(const SocketAddress & local_address,uint16_t min_port,uint16_t max_port,int opts)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017139"></a>

## rtc::BasicPacketSocketFactory::CreateClientTcpSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 43 · prototype

```
AsyncPacketSocket * rtc::BasicPacketSocketFactory::CreateClientTcpSocket(const SocketAddress & local_address,const SocketAddress & remote_address,const ProxyInfo & proxy_info,const std::string & user_agent,const PacketSocketTcpOptions & tcp_options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017140"></a>

## rtc::BasicPacketSocketFactory::CreateAsyncResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 52 · prototype

```
rtc::BasicPacketSocketFactory::CreateAsyncResolver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017141"></a>

## rtc::BasicPacketSocketFactory::CreateAsyncDnsResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 54 · prototype

```
std::unique_ptr<webrtc::AsyncDnsResolverInterface> rtc::BasicPacketSocketFactory::CreateAsyncDnsResolver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017142"></a>

## rtc::BasicPacketSocketFactory::BindSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/basic_packet_socket_factory.h, строка 58 · prototype

```
int rtc::BasicPacketSocketFactory::BindSocket(Socket * socket,const SocketAddress & local_address,uint16_t min_port,uint16_t max_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017143"></a>

## cricket::CandidatePairInterface::~CandidatePairInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/candidate_pair_interface.h, строка 20 · function

```
cricket::CandidatePairInterface::~CandidatePairInterface()
```

AST · строки 20–20

```
20 Пустое тело функции.
```

<a id="sym-2017144"></a>

## cricket::CandidatePairInterface::local_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/candidate_pair_interface.h, строка 22 · prototype

```
const Candidate & cricket::CandidatePairInterface::local_candidate() const
```

Явное объявление · строки 22–22

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017145"></a>

## cricket::CandidatePairInterface::remote_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/candidate_pair_interface.h, строка 23 · prototype

```
const Candidate & cricket::CandidatePairInterface::remote_candidate() const
```

Явное объявление · строки 23–23

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017146"></a>

## cricket::CandidatePair::~CandidatePair

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 48 · prototype

```
cricket::CandidatePair::~CandidatePair()
```

Явное объявление · строки 48–48

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017147"></a>

## cricket::CandidatePair::local_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 50 · function

```
const Candidate & cricket::CandidatePair::local_candidate() const
```

Границы Ctags · строки 50–50

```
50 Возвращает local
```

<a id="sym-2017148"></a>

## cricket::CandidatePair::remote_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 51 · function

```
const Candidate & cricket::CandidatePair::remote_candidate() const
```

Границы Ctags · строки 51–51

```
51 Возвращает remote
```

<a id="sym-2017149"></a>

## cricket::Connection::SentPing::SentPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 62 · function

```
cricket::Connection::SentPing::SentPing(absl::string_view id,int64_t sent_time,uint32_t nomination)
```

AST · строки 62–63

```
63 Инициализирует — : id(id), sent_time(sent_time), nomination(nomination)
63 Пустое тело функции.
```

<a id="sym-2017150"></a>

## cricket::Connection::id

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 73 · function

```
uint32_t cricket::Connection::id() const
```

AST · строки 73–73

```
73 Возвращает id_
```

<a id="sym-2017151"></a>

## cricket::Connection::network_thread

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 75 · prototype

```
webrtc::TaskQueueBase * cricket::Connection::network_thread() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017152"></a>

## cricket::Connection::local_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 79 · prototype

```
const Candidate & cricket::Connection::local_candidate() const
```

Комментарий исходника

```
Implementation of virtual methods in CandidatePairInterface.
Returns the description of the local port
```

<a id="sym-2017153"></a>

## cricket::Connection::remote_candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 81 · prototype

```
const Candidate & cricket::Connection::remote_candidate() const
```

Комментарий исходника

```
Returns the description of the remote port to which we communicate.
```

<a id="sym-2017154"></a>

## cricket::Connection::network

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 84 · prototype

```
const rtc::Network * cricket::Connection::network() const
```

Комментарий исходника

```
Return local network for this connection.
```

<a id="sym-2017155"></a>

## cricket::Connection::generation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 86 · prototype

```
int cricket::Connection::generation() const
```

Комментарий исходника

```
Return generation for this connection.
```

<a id="sym-2017156"></a>

## cricket::Connection::priority

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 89 · prototype

```
uint64_t cricket::Connection::priority() const
```

Комментарий исходника

```
Returns the pair priority.
```

<a id="sym-2017157"></a>

## cricket::Connection::write_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 98 · prototype

```
WriteState cricket::Connection::write_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017158"></a>

## cricket::Connection::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 99 · prototype

```
bool cricket::Connection::writable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017159"></a>

## cricket::Connection::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 100 · prototype

```
bool cricket::Connection::receiving() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017160"></a>

## cricket::Connection::port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 102 · function

```
const Port * cricket::Connection::port() const
```

AST · строки 102–105

```
103 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
104 Возвращает port_.get()
```

<a id="sym-2017161"></a>

## cricket::Connection::connected

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 109 · prototype

```
bool cricket::Connection::connected() const
```

Комментарий исходника

```
Determines whether the connection has finished connecting.  This can only
be false for TCP connections.
```

<a id="sym-2017162"></a>

## cricket::Connection::weak

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 110 · prototype

```
bool cricket::Connection::weak() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017163"></a>

## cricket::Connection::active

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 111 · prototype

```
bool cricket::Connection::active() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017164"></a>

## cricket::Connection::dead

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 114 · prototype

```
bool cricket::Connection::dead(int64_t now) const
```

Комментарий исходника

```
A connection is dead if it can be safely deleted.
```

<a id="sym-2017165"></a>

## cricket::Connection::rtt

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 117 · prototype

```
int cricket::Connection::rtt() const
```

Комментарий исходника

```
Estimate of the round-trip time over this connection.
```

<a id="sym-2017166"></a>

## cricket::Connection::unwritable_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 119 · prototype

```
int cricket::Connection::unwritable_timeout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017167"></a>

## cricket::Connection::set_unwritable_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 120 · prototype

```
void cricket::Connection::set_unwritable_timeout(const absl::optional<int> & value_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017168"></a>

## cricket::Connection::unwritable_min_checks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 121 · prototype

```
int cricket::Connection::unwritable_min_checks() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017169"></a>

## cricket::Connection::set_unwritable_min_checks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 122 · prototype

```
void cricket::Connection::set_unwritable_min_checks(const absl::optional<int> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017170"></a>

## cricket::Connection::inactive_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 123 · prototype

```
int cricket::Connection::inactive_timeout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017171"></a>

## cricket::Connection::set_inactive_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 124 · prototype

```
void cricket::Connection::set_inactive_timeout(const absl::optional<int> & value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017172"></a>

## cricket::Connection::stats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 128 · prototype

```
ConnectionInfo cricket::Connection::stats()
```

Комментарий исходника

```
Gets the `ConnectionInfo` stats, where `best_connection` has not been
populated (default value false).
```

<a id="sym-2017173"></a>

## cricket::Connection::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 139 · prototype

```
int cricket::Connection::Send(const void * data,size_t size,const rtc::PacketOptions & options)
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017174"></a>

## cricket::Connection::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 144 · prototype

```
int cricket::Connection::GetError()
```

Явное объявление · строки 144–144

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017175"></a>

## cricket::Connection::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 151 · prototype

```
void cricket::Connection::OnReadPacket(const char * data,size_t size,int64_t packet_time_us)
```

Комментарий исходника

```
Called when a packet is received on this connection.
```

<a id="sym-2017176"></a>

## cricket::Connection::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 154 · prototype

```
void cricket::Connection::OnReadyToSend()
```

Комментарий исходника

```
Called when the socket is currently able to send.
```

<a id="sym-2017177"></a>

## cricket::Connection::pruned

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 160 · prototype

```
bool cricket::Connection::pruned() const
```

Комментарий исходника

```
Called when a connection is determined to be no longer useful to us.  We
still keep it around in case the other side wants to use it.  But we can
safely stop pinging on it and we can allow it to time out if the other
side stops using it as well.
```

<a id="sym-2017178"></a>

## cricket::Connection::Prune

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 161 · prototype

```
void cricket::Connection::Prune()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017179"></a>

## cricket::Connection::use_candidate_attr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 163 · prototype

```
bool cricket::Connection::use_candidate_attr() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017180"></a>

## cricket::Connection::set_use_candidate_attr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 164 · prototype

```
void cricket::Connection::set_use_candidate_attr(bool enable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017181"></a>

## cricket::Connection::set_nomination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 166 · prototype

```
void cricket::Connection::set_nomination(uint32_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017182"></a>

## cricket::Connection::remote_nomination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 168 · prototype

```
uint32_t cricket::Connection::remote_nomination() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017183"></a>

## cricket::Connection::nominated

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 176 · prototype

```
bool cricket::Connection::nominated() const
```

Комментарий исходника

```
One or several pairs may be nominated based on if Regular or Aggressive
Nomination is used. https://tools.ietf.org/html/rfc5245#section-8
`nominated` is defined both for the controlling or controlled agent based
on if a nomination has been pinged or acknowledged. The controlled agent
gets its `remote_nomination_` set when pinged by the controlling agent with
a nomination value. The controlling agent gets its `acked_nomination_` set
when receiving a response to a nominating ping.
```

<a id="sym-2017184"></a>

## cricket::Connection::receiving_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 178 · prototype

```
int cricket::Connection::receiving_timeout() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017185"></a>

## cricket::Connection::set_receiving_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 179 · prototype

```
void cricket::Connection::set_receiving_timeout(absl::optional<int> receiving_timeout_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017186"></a>

## cricket::Connection::Destroy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 184 · prototype

```
void cricket::Connection::Destroy()
```

Комментарий исходника

```
Deletes a `Connection` instance is by calling the `DestroyConnection`
method in `Port`.
Note: When the function returns, the object has been deleted.
```

<a id="sym-2017187"></a>

## cricket::Connection::Shutdown

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 191 · prototype

```
bool cricket::Connection::Shutdown()
```

Комментарий исходника

```
Signals object destruction, releases outstanding references and performs
final logging.
The function will return `true` when shutdown was performed, signals
emitted and outstanding references released. If the function returns
`false`, `Shutdown()` has previously been called.
```

<a id="sym-2017188"></a>

## cricket::Connection::FailAndPrune

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 195 · prototype

```
void cricket::Connection::FailAndPrune()
```

Комментарий исходника

```
Prunes the connection and sets its state to STATE_FAILED,
It will not be used or send pings although it can still receive packets.
```

<a id="sym-2017189"></a>

## cricket::Connection::UpdateState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 199 · prototype

```
void cricket::Connection::UpdateState(int64_t now)
```

Комментарий исходника

```
Checks that the state of this connection is up-to-date.  The argument is
the current time, which is compared against various timeouts.
```

<a id="sym-2017190"></a>

## cricket::Connection::UpdateLocalIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 201 · prototype

```
void cricket::Connection::UpdateLocalIceParameters(int component,absl::string_view username_fragment,absl::string_view password)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017191"></a>

## cricket::Connection::last_ping_sent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 206 · prototype

```
int64_t cricket::Connection::last_ping_sent() const
```

Комментарий исходника

```
Called when this connection should try checking writability again.
```

<a id="sym-2017192"></a>

## cricket::Connection::Ping

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 207 · prototype

```
void cricket::Connection::Ping(int64_t now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017193"></a>

## cricket::Connection::ReceivedPingResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 208 · prototype

```
void cricket::Connection::ReceivedPingResponse(int rtt,absl::string_view request_id,const absl::optional<uint32_t> & nomination=absl::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017194"></a>

## cricket::Connection::BuildPingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 212 · prototype

```
std::unique_ptr<IceMessage> cricket::Connection::BuildPingRequest()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 321](symbols-2018.md#sym-2017231)

<a id="sym-2017195"></a>

## cricket::Connection::last_ping_response_received

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 214 · prototype

```
int64_t cricket::Connection::last_ping_response_received() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017196"></a>

## cricket::Connection::last_ping_id_received

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 215 · prototype

```
const absl::optional<std::string> & cricket::Connection::last_ping_id_received() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017197"></a>

## cricket::Connection::rtt_samples

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 218 · prototype

```
int cricket::Connection::rtt_samples() const
```

Комментарий исходника

```
Used to check if any STUN ping response has been received.
```

<a id="sym-2017198"></a>

## cricket::Connection::last_ping_received

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 222 · prototype

```
int64_t cricket::Connection::last_ping_received() const
```

Комментарий исходника

```
Called whenever a valid ping is received on this connection.  This is
public because the connection intercepts the first ping for us.
```

<a id="sym-2017199"></a>

## cricket::Connection::ReceivedPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 224 · prototype

```
void cricket::Connection::ReceivedPing(const absl::optional<std::string> & request_id=absl::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017200"></a>

## cricket::Connection::HandleStunBindingOrGoogPingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 227 · prototype

```
void cricket::Connection::HandleStunBindingOrGoogPingRequest(IceMessage * msg)
```

Комментарий исходника

```
Handles the binding request; sends a response if this is a valid request.
```

<a id="sym-2017201"></a>

## cricket::Connection::HandlePiggybackCheckAcknowledgementIfAny

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 231 · prototype

```
void cricket::Connection::HandlePiggybackCheckAcknowledgementIfAny(StunMessage * msg)
```

Комментарий исходника

```
Handles the piggyback acknowledgement of the lastest connectivity check
that the remote peer has received, if it is indicated in the incoming
connectivity check from the peer.
```

<a id="sym-2017202"></a>

## cricket::Connection::last_send_data

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 233 · prototype

```
int64_t cricket::Connection::last_send_data() const
```

Комментарий исходника

```
Timestamp when data was last sent (or attempted to be sent).
```

<a id="sym-2017203"></a>

## cricket::Connection::last_data_received

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 234 · prototype

```
int64_t cricket::Connection::last_data_received() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017204"></a>

## cricket::Connection::ToDebugId

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 237 · prototype

```
std::string cricket::Connection::ToDebugId() const
```

Комментарий исходника

```
Debugging description of this connection
```

<a id="sym-2017205"></a>

## cricket::Connection::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 238 · prototype

```
std::string cricket::Connection::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017206"></a>

## cricket::Connection::ToSensitiveString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 239 · prototype

```
std::string cricket::Connection::ToSensitiveString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017207"></a>

## cricket::Connection::ToLogDescription

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 241 · prototype

```
const webrtc::IceCandidatePairDescription & cricket::Connection::ToLogDescription()
```

Комментарий исходника

```
Structured description of this candidate pair.
```

<a id="sym-2017208"></a>

## cricket::Connection::set_ice_event_log

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 242 · prototype

```
void cricket::Connection::set_ice_event_log(webrtc::IceEventLog * ice_event_log)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017209"></a>

## cricket::Connection::PrintPingsSinceLastResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 245 · prototype

```
void cricket::Connection::PrintPingsSinceLastResponse(std::string * pings,size_t max)
```

Комментарий исходника

```
Prints pings_since_last_response_ into a string.
```

<a id="sym-2017210"></a>

## cricket::Connection::selected

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 250 · prototype

```
bool cricket::Connection::selected() const
```

Комментарий исходника

```
`set_selected` is only used for logging in ToString above.  The flag is
set true by P2PTransportChannel for its selected candidate pair.
TODO(tommi): Remove `selected()` once not referenced downstream.
```

<a id="sym-2017211"></a>

## cricket::Connection::set_selected

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 251 · prototype

```
void cricket::Connection::set_selected(bool selected)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017212"></a>

## cricket::Connection::state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 257 · prototype

```
IceCandidatePairState cricket::Connection::state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017213"></a>

## cricket::Connection::num_pings_sent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 259 · prototype

```
int cricket::Connection::num_pings_sent() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017214"></a>

## cricket::Connection::ComputeNetworkCost

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 261 · prototype

```
uint32_t cricket::Connection::ComputeNetworkCost() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017215"></a>

## cricket::Connection::MaybeSetRemoteIceParametersAndGeneration

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 266 · prototype

```
void cricket::Connection::MaybeSetRemoteIceParametersAndGeneration(const IceParameters & params,int generation)
```

Комментарий исходника

```
Update the ICE password and/or generation of the remote candidate if the
ufrag in `params` matches the candidate's ufrag, and the
candidate's password and/or ufrag has not been set.
```

<a id="sym-2017216"></a>

## cricket::Connection::MaybeUpdatePeerReflexiveCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 272 · prototype

```
void cricket::Connection::MaybeUpdatePeerReflexiveCandidate(const Candidate & new_candidate)
```

Комментарий исходника

```
If `remote_candidate_` is peer reflexive and is equivalent to
`new_candidate` except the type, update `remote_candidate_` to
`new_candidate`.
```

<a id="sym-2017217"></a>

## cricket::Connection::last_received

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 276 · prototype

```
int64_t cricket::Connection::last_received() const
```

Комментарий исходника

```
Returns the last received time of any data, stun request, or stun
response in milliseconds
```

<a id="sym-2017218"></a>

## cricket::Connection::receiving_unchanged_since

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 278 · prototype

```
int64_t cricket::Connection::receiving_unchanged_since() const
```

Комментарий исходника

```
Returns the last time when the connection changed its receiving state.
```

<a id="sym-2017219"></a>

## cricket::Connection::prflx_priority

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 282 · prototype

```
uint32_t cricket::Connection::prflx_priority() const
```

Комментарий исходника

```
Constructs the prflx priority as described in
https://datatracker.ietf.org/doc/html/rfc5245#section-4.1.2.1
```

<a id="sym-2017220"></a>

## cricket::Connection::stable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 284 · prototype

```
bool cricket::Connection::stable(int64_t now) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017221"></a>

## cricket::Connection::TooManyOutstandingPings

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 287 · prototype

```
bool cricket::Connection::TooManyOutstandingPings(const absl::optional<int> & val) const
```

Комментарий исходника

```
Check if we sent `val` pings without receving a response.
```

<a id="sym-2017222"></a>

## cricket::Connection::SetLocalCandidateNetworkCost

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 290 · prototype

```
void cricket::Connection::SetLocalCandidateNetworkCost(uint16_t cost)
```

Комментарий исходника

```
Called by Port when the network cost changes.
```

<a id="sym-2017223"></a>

## cricket::Connection::SetIceFieldTrials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 292 · prototype

```
void cricket::Connection::SetIceFieldTrials(const IceFieldTrials * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017224"></a>

## cricket::Connection::GetRttEstimate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 293 · function

```
const rtc::EventBasedExponentialMovingAverage & cricket::Connection::GetRttEstimate() const
```

Границы Ctags · строки 293–295

```
294 Возвращает rtt_estimate_
```

<a id="sym-2017225"></a>

## cricket::Connection::ForgetLearnedState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 309 · prototype

```
void cricket::Connection::ForgetLearnedState()
```

Комментарий исходника

```
Reset the connection to a state of a newly connected.
- STATE_WRITE_INIT
- receving = false
- throw away all pending request
- reset RttEstimate

Keep the following unchanged:
- connected
- remote_candidate
- statistics

Does not trigger SignalStateChange
```

<a id="sym-2017226"></a>

## cricket::Connection::SendStunBindingResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 311 · prototype

```
void cricket::Connection::SendStunBindingResponse(const StunMessage * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017227"></a>

## cricket::Connection::SendGoogPingResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 312 · prototype

```
void cricket::Connection::SendGoogPingResponse(const StunMessage * message)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017228"></a>

## cricket::Connection::SendResponseMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 313 · prototype

```
void cricket::Connection::SendResponseMessage(const StunMessage & response)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017229"></a>

## cricket::Connection::PortForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 316 · function

```
Port * cricket::Connection::PortForTest()
```

Возвращает результат port_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 316–316

```
316 Возвращает port_.get()
```

<a id="sym-2017230"></a>

## cricket::Connection::PortForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 317 · function

```
const Port * cricket::Connection::PortForTest() const
```

Возвращает результат port_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 317–317

```
317 Возвращает port_.get()
```

<a id="sym-2017231"></a>

## cricket::Connection::BuildPingRequestForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 319 · function

```
std::unique_ptr<IceMessage> cricket::Connection::BuildPingRequestForTest()
```

AST · строки 319–322

```
320 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
321 Возвращает BuildPingRequest()
```

<a id="sym-2017232"></a>

## cricket::Connection::acked_nomination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 325 · prototype

```
uint32_t cricket::Connection::acked_nomination() const
```

Комментарий исходника

```
Public for unit tests.
```

<a id="sym-2017233"></a>

## cricket::Connection::set_remote_nomination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 326 · prototype

```
void cricket::Connection::set_remote_nomination(uint32_t remote_nomination)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017234"></a>

## cricket::Connection::remote_password_for_test

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 328 · function

```
const std::string & cricket::Connection::remote_password_for_test() const
```

Границы Ctags · строки 328–330

```
329 Возвращает remote_candidate().password()
```

<a id="sym-2017235"></a>

## cricket::Connection::set_remote_password_for_test

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 331 · function

```
void cricket::Connection::set_remote_password_for_test(absl::string_view pwd)
```

Передаёт управление remote_candidate_.set_password с аргументами pwd. Сам вызов записан как отдельная инструкция.

AST · строки 331–333

```
332 Вызывает remote_candidate_.set_password(pwd)
```

<a id="sym-2017236"></a>

## cricket::Connection::Connection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 340 · prototype

```
cricket::Connection::Connection(rtc::WeakPtr<Port> port,size_t index,const Candidate & candidate)
```

Комментарий исходника

```
Constructs a new connection to the given remote port.
```

<a id="sym-2017237"></a>

## cricket::Connection::OnSendStunPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 343 · prototype

```
void cricket::Connection::OnSendStunPacket(const void * data,size_t size,StunRequest * req)
```

Комментарий исходника

```
Called back when StunRequestManager has a stun packet to send
```

<a id="sym-2017238"></a>

## cricket::Connection::OnConnectionRequestResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 346 · prototype

```
void cricket::Connection::OnConnectionRequestResponse(StunRequest * req,StunMessage * response)
```

Комментарий исходника

```
Callbacks from ConnectionRequest
```

<a id="sym-2017239"></a>

## cricket::Connection::OnConnectionRequestErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 348 · prototype

```
void cricket::Connection::OnConnectionRequestErrorResponse(ConnectionRequest * req,StunMessage * response)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017240"></a>

## cricket::Connection::OnConnectionRequestTimeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 351 · prototype

```
void cricket::Connection::OnConnectionRequestTimeout(ConnectionRequest * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017241"></a>

## cricket::Connection::OnConnectionRequestSent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 353 · prototype

```
void cricket::Connection::OnConnectionRequestSent(ConnectionRequest * req)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017242"></a>

## cricket::Connection::rtt_converged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 356 · prototype

```
bool cricket::Connection::rtt_converged() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017243"></a>

## cricket::Connection::missing_responses

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 360 · prototype

```
bool cricket::Connection::missing_responses(int64_t now) const
```

Комментарий исходника

```
If the response is not received within 2 * RTT, the response is assumed to
be missing.
```

<a id="sym-2017244"></a>

## cricket::Connection::set_write_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 363 · prototype

```
void cricket::Connection::set_write_state(WriteState value)
```

Комментарий исходника

```
Changes the state and signals if necessary.
```

<a id="sym-2017245"></a>

## cricket::Connection::UpdateReceiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 364 · prototype

```
void cricket::Connection::UpdateReceiving(int64_t now)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017246"></a>

## cricket::Connection::set_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 365 · prototype

```
void cricket::Connection::set_state(IceCandidatePairState state)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017247"></a>

## cricket::Connection::set_connected

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 366 · prototype

```
void cricket::Connection::set_connected(bool value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017248"></a>

## cricket::Connection::port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 369 · function

```
Port * cricket::Connection::port()
```

Возвращает результат port_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 369–369

```
369 Возвращает port_.get()
```

<a id="sym-2017249"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 379 · prototype

```
Candidate local_candidate_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017250"></a>

## cricket::Connection::MaybeUpdateLocalCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 390 · prototype

```
void cricket::Connection::MaybeUpdateLocalCandidate(StunRequest * request,StunMessage * response)
```

Комментарий исходника

```
Update the local candidate based on the mapped address attribute.
If the local candidate changed, fires SignalStateChange.
```

<a id="sym-2017251"></a>

## cricket::Connection::LogCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 393 · prototype

```
void cricket::Connection::LogCandidatePairConfig(webrtc::IceCandidatePairConfigType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017252"></a>

## cricket::Connection::LogCandidatePairEvent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 395 · prototype

```
void cricket::Connection::LogCandidatePairEvent(webrtc::IceCandidatePairEventType type,uint32_t transaction_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017253"></a>

## cricket::Connection::ShouldSendGoogPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 401 · prototype

```
bool cricket::Connection::ShouldSendGoogPing(const StunMessage * message)
```

Комментарий исходника

```
Check if this IceMessage is identical
to last message ack:ed STUN_BINDING_REQUEST.
```

<a id="sym-2017254"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 404 · prototype

```
WriteState write_state_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017255"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 405 · prototype

```
bool receiving_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017256"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 406 · prototype

```
bool connected_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017257"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 407 · prototype

```
bool pruned_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017258"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 408 · prototype

```
bool selected_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017259"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 413 · prototype

```
bool use_candidate_attr_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
By default `use_candidate_attr_` flag will be true,
as we will be using aggressive nomination.
But when peer is ice-lite, this flag "must" be initialized to false and
turn on when connection becomes "best connection".
```

<a id="sym-2017260"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 419 · prototype

```
uint32_t nomination_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 419–419

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017261"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 421 · prototype

```
uint32_t acked_nomination_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 421–421

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017262"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 425 · prototype

```
uint32_t remote_nomination_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 425–425

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017263"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 427 · prototype

```
StunRequestManager requests_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017264"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 428 · prototype

```
int rtt_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017265"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 429 · prototype

```
int rtt_samples_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 429–429

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017266"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 431 · prototype

```
uint64_t total_round_trip_time_ms_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 431–431

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017267"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 434 · prototype

```
absl::optional<uint32_t> current_round_trip_time_ms_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017268"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 435 · prototype

```
int64_t last_ping_sent_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017269"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 438 · prototype

```
int64_t last_ping_received_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017270"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 440 · prototype

```
int64_t last_data_received_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
other side
```

<a id="sym-2017271"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 441 · prototype

```
int64_t last_ping_response_received_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017272"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 442 · prototype

```
int64_t receiving_unchanged_since_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 442–442

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017273"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 444 · prototype

```
std::vector<SentPing> pings_since_last_response_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017274"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 448 · prototype

```
absl::optional<std::string> last_ping_id_received_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017275"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 450 · prototype

```
absl::optional<int> unwritable_timeout_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017276"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 451 · prototype

```
absl::optional<int> unwritable_min_checks_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017277"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 452 · prototype

```
absl::optional<int> inactive_timeout_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017278"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 454 · prototype

```
IceCandidatePairState state_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017279"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 456 · prototype

```
absl::optional<int> receiving_timeout_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
Time duration to switch from receiving to not receiving.
```

<a id="sym-2017280"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 457 · prototype

```
const int64_t time_created_ms_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017281"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 458 · prototype

```
const int64_t delta_internal_unix_epoch_ms_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017282"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 459 · prototype

```
int num_pings_sent_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 459–459

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017283"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 462 · prototype

```
absl::optional<webrtc::IceCandidatePairDescription> log_description_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017284"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 463 · prototype

```
webrtc::IceEventLog * ice_event_log_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017285"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 470 · prototype

```
absl::optional<bool> remote_support_goog_ping_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017286"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 472 · prototype

```
std::unique_ptr<StunMessage> cached_stun_binding_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017287"></a>

## cricket::Connection::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 476 · prototype

```
rtc::EventBasedExponentialMovingAverage rtt_estimate_ cricket::Connection::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017288"></a>

## cricket::ProxyConnection::ProxyConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 482 · prototype

```
cricket::ProxyConnection::ProxyConnection(rtc::WeakPtr<Port> port,size_t index,const Candidate & remote_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017289"></a>

## cricket::ProxyConnection::Send

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 486 · prototype

```
int cricket::ProxyConnection::Send(const void * data,size_t size,const rtc::PacketOptions & options)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017290"></a>

## cricket::ProxyConnection::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection.h, строка 489 · prototype

```
int cricket::ProxyConnection::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017291"></a>

## cricket::ConnectionInfo::ConnectionInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection_info.h, строка 35 · prototype

```
cricket::ConnectionInfo::ConnectionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017292"></a>

## cricket::ConnectionInfo::ConnectionInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection_info.h, строка 36 · prototype

```
cricket::ConnectionInfo::ConnectionInfo(const ConnectionInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017293"></a>

## cricket::ConnectionInfo::~ConnectionInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/connection_info.h, строка 37 · prototype

```
cricket::ConnectionInfo::~ConnectionInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017294"></a>

## webrtc::DefaultIceTransport::DefaultIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 29 · prototype

```
webrtc::DefaultIceTransport::DefaultIceTransport(std::unique_ptr<cricket::P2PTransportChannel> internal)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017295"></a>

## webrtc::DefaultIceTransport::~DefaultIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 31 · prototype

```
webrtc::DefaultIceTransport::~DefaultIceTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017296"></a>

## webrtc::DefaultIceTransport::internal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 33 · function

```
cricket::IceTransportInternal * webrtc::DefaultIceTransport::internal()
```

AST · строки 33–36

```
34 Вызывает RTC_DCHECK_RUN_ON(&thread_checker_)
35 Возвращает internal_.get()
```

<a id="sym-2017297"></a>

## webrtc::DefaultIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 41 · prototype

```
std::unique_ptr<cricket::P2PTransportChannel> internal_ webrtc::DefaultIceTransport::RTC_GUARDED_BY(thread_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017298"></a>

## webrtc::DefaultIceTransportFactory::DefaultIceTransportFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 46 · prototype

```
webrtc::DefaultIceTransportFactory::DefaultIceTransportFactory()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017299"></a>

## webrtc::DefaultIceTransportFactory::~DefaultIceTransportFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 47 · prototype

```
webrtc::DefaultIceTransportFactory::~DefaultIceTransportFactory()
```

Явное объявление · строки 47–47

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017300"></a>

## webrtc::DefaultIceTransportFactory::CreateIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/default_ice_transport_factory.h, строка 50 · prototype

```
rtc::scoped_refptr<IceTransportInterface> webrtc::DefaultIceTransportFactory::CreateIceTransport(const std::string & transport_name,int component,IceTransportInit init)
```

Комментарий исходника

```
Must be called on the network thread and returns a DefaultIceTransport.
```

<a id="sym-2017301"></a>

## cricket::StreamInterfaceChannel::StreamInterfaceChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 41 · prototype

```
cricket::StreamInterfaceChannel::StreamInterfaceChannel(IceTransportInternal * ice_transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017302"></a>

## cricket::StreamInterfaceChannel::StreamInterfaceChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 43 · prototype

```
cricket::StreamInterfaceChannel::StreamInterfaceChannel(const StreamInterfaceChannel &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2017303"></a>

## cricket::StreamInterfaceChannel::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 44 · prototype

```
StreamInterfaceChannel & cricket::StreamInterfaceChannel::operator =(const StreamInterfaceChannel &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2017304"></a>

## cricket::StreamInterfaceChannel::OnPacketReceived

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 47 · prototype

```
bool cricket::StreamInterfaceChannel::OnPacketReceived(const char * data,size_t size)
```

Комментарий исходника

```
Push in a packet; this gets pulled out from Read().
```

<a id="sym-2017305"></a>

## cricket::StreamInterfaceChannel::GetState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 50 · prototype

```
rtc::StreamState cricket::StreamInterfaceChannel::GetState() const
```

Комментарий исходника

```
Implementations of StreamInterface
```

<a id="sym-2017306"></a>

## cricket::StreamInterfaceChannel::Close

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 51 · prototype

```
void cricket::StreamInterfaceChannel::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017307"></a>

## cricket::StreamInterfaceChannel::Read

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 52 · prototype

```
rtc::StreamResult cricket::StreamInterfaceChannel::Read(void * buffer,size_t buffer_len,size_t * read,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017308"></a>

## cricket::StreamInterfaceChannel::Write

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 56 · prototype

```
rtc::StreamResult cricket::StreamInterfaceChannel::Write(const void * data,size_t data_len,size_t * written,int * error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017309"></a>

## cricket::StreamInterfaceChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 64 · prototype

```
rtc::StreamState state_ cricket::StreamInterfaceChannel::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017310"></a>

## cricket::StreamInterfaceChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 65 · prototype

```
rtc::BufferQueue packets_ cricket::StreamInterfaceChannel::RTC_GUARDED_BY(sequence_checker_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017311"></a>

## cricket::DtlsTransport::DtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 106 · prototype

```
cricket::DtlsTransport::DtlsTransport(IceTransportInternal * ice_transport,const webrtc::CryptoOptions & crypto_options,webrtc::RtcEventLog * event_log,rtc::SSLProtocolVersion max_version=rtc::SSL_PROTOCOL_DTLS_12)
```

Комментарий исходника

```
`ice_transport` is the ICE transport this DTLS transport is wrapping.  It
must outlive this DTLS transport.

`crypto_options` are the options used for the DTLS handshake. This affects
whether GCM crypto suites are negotiated.

`event_log` is an optional RtcEventLog for logging state changes. It should
outlive the DtlsTransport.
```

<a id="sym-2017312"></a>

## cricket::DtlsTransport::DtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 114 · prototype

```
cricket::DtlsTransport::DtlsTransport(const DtlsTransport &)
```

Явное объявление · строки 114–114

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2017313"></a>

## cricket::DtlsTransport::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 115 · prototype

```
DtlsTransport & cricket::DtlsTransport::operator =(const DtlsTransport &)
```

Явное объявление · строки 115–115

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2017314"></a>

## cricket::DtlsTransport::dtls_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 117 · prototype

```
webrtc::DtlsTransportState cricket::DtlsTransport::dtls_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017315"></a>

## cricket::DtlsTransport::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 118 · prototype

```
const std::string & cricket::DtlsTransport::transport_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017316"></a>

## cricket::DtlsTransport::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 119 · prototype

```
int cricket::DtlsTransport::component() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017317"></a>

## cricket::DtlsTransport::IsDtlsActive

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 125 · prototype

```
bool cricket::DtlsTransport::IsDtlsActive() const
```

Комментарий исходника

```
DTLS is active if a local certificate was set. Otherwise this acts in a
"passthrough" mode, sending packets directly through the underlying ICE
transport.
TODO(deadbeef): Remove this weirdness, and handle it in the upper layers.
```

<a id="sym-2017318"></a>

## cricket::DtlsTransport::SetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 132 · prototype

```
bool cricket::DtlsTransport::SetLocalCertificate(const rtc::scoped_refptr<rtc::RTCCertificate> & certificate)
```

Комментарий исходника

```
SetLocalCertificate is what makes DTLS active. It must be called before
SetRemoteFinterprint.
TODO(deadbeef): Once DtlsTransport no longer has the concept of being
"active" or not (acting as a passthrough if not active), just require this
certificate on construction or "Start".
```

<a id="sym-2017319"></a>

## cricket::DtlsTransport::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 134 · prototype

```
rtc::scoped_refptr<rtc::RTCCertificate> cricket::DtlsTransport::GetLocalCertificate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017320"></a>

## cricket::DtlsTransport::SetRemoteFingerprint

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 139 · prototype

```
bool cricket::DtlsTransport::SetRemoteFingerprint(absl::string_view digest_alg,const uint8_t * digest,size_t digest_len)
```

Комментарий исходника

```
SetRemoteFingerprint must be called after SetLocalCertificate, and any
other methods like SetDtlsRole. It's what triggers the actual DTLS setup.
TODO(deadbeef): Rename to "Start" like in ORTC?
```

<a id="sym-2017321"></a>

## cricket::DtlsTransport::SetRemoteParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 144 · prototype

```
webrtc::RTCError cricket::DtlsTransport::SetRemoteParameters(absl::string_view digest_alg,const uint8_t * digest,size_t digest_len,absl::optional<rtc::SSLRole> role)
```

Комментарий исходника

```
SetRemoteParameters must be called after SetLocalCertificate.
```

<a id="sym-2017322"></a>

## cricket::DtlsTransport::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 151 · prototype

```
int cricket::DtlsTransport::SendPacket(const char * data,size_t size,const rtc::PacketOptions & options,int flags)
```

Комментарий исходника

```
Called to send a packet (via DTLS, if turned on).
```

<a id="sym-2017323"></a>

## cricket::DtlsTransport::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 156 · prototype

```
bool cricket::DtlsTransport::GetOption(rtc::Socket::Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017324"></a>

## cricket::DtlsTransport::GetSslVersionBytes

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 159 · prototype

```
bool cricket::DtlsTransport::GetSslVersionBytes(int * version) const
```

Комментарий исходника

```
Find out which TLS version was negotiated
```

<a id="sym-2017325"></a>

## cricket::DtlsTransport::GetSrtpCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 161 · prototype

```
bool cricket::DtlsTransport::GetSrtpCryptoSuite(int * cipher)
```

Комментарий исходника

```
Find out which DTLS-SRTP cipher was negotiated
```

<a id="sym-2017326"></a>

## cricket::DtlsTransport::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 163 · prototype

```
bool cricket::DtlsTransport::GetDtlsRole(rtc::SSLRole * role) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017327"></a>

## cricket::DtlsTransport::SetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 164 · prototype

```
bool cricket::DtlsTransport::SetDtlsRole(rtc::SSLRole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017328"></a>

## cricket::DtlsTransport::GetSslCipherSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 167 · prototype

```
bool cricket::DtlsTransport::GetSslCipherSuite(int * cipher)
```

Комментарий исходника

```
Find out which DTLS cipher was negotiated
```

<a id="sym-2017329"></a>

## cricket::DtlsTransport::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 172 · prototype

```
std::unique_ptr<rtc::SSLCertChain> cricket::DtlsTransport::GetRemoteSSLCertChain() const
```

Комментарий исходника

```
Once DTLS has been established, this method retrieves the certificate
chain in use by the remote peer, for use in external identity
verification.
```

<a id="sym-2017330"></a>

## cricket::DtlsTransport::ExportKeyingMaterial

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 178 · prototype

```
bool cricket::DtlsTransport::ExportKeyingMaterial(absl::string_view label,const uint8_t * context,size_t context_len,bool use_context,uint8_t * result,size_t result_len)
```

Комментарий исходника

```
Once DTLS has established (i.e., this ice_transport is writable), this
method extracts the keys negotiated during the DTLS handshake, for use in
external encryption. DTLS-SRTP uses this to extract the needed SRTP keys.
See the SSLStreamAdapter documentation for info on the specific parameters.
```

<a id="sym-2017331"></a>

## cricket::DtlsTransport::ice_transport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 185 · prototype

```
IceTransportInternal * cricket::DtlsTransport::ice_transport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017332"></a>

## cricket::DtlsTransport::IsDtlsConnected

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 190 · prototype

```
bool cricket::DtlsTransport::IsDtlsConnected()
```

Комментарий исходника

```
For informational purposes. Tells if the DTLS handshake has finished.
This may be true even if writable() is false, if the remote fingerprint
has not yet been verified.
```

<a id="sym-2017333"></a>

## cricket::DtlsTransport::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 192 · prototype

```
bool cricket::DtlsTransport::receiving() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017334"></a>

## cricket::DtlsTransport::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 193 · prototype

```
bool cricket::DtlsTransport::writable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017335"></a>

## cricket::DtlsTransport::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 195 · prototype

```
int cricket::DtlsTransport::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017336"></a>

## cricket::DtlsTransport::network_route

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 197 · prototype

```
absl::optional<rtc::NetworkRoute> cricket::DtlsTransport::network_route() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017337"></a>

## cricket::DtlsTransport::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 199 · prototype

```
int cricket::DtlsTransport::SetOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017338"></a>

## cricket::DtlsTransport::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 201 · function

```
std::string cricket::DtlsTransport::ToString() const
```

AST · строки 201–208

```
202 Объявляет — const absl::string_view RECEIVING_ABBREV[2] = {"_", "R"};
203 Объявляет — const absl::string_view WRITABLE_ABBREV[2] = {"_", "W"};
204 Объявляет — rtc::StringBuilder sb;
205 Операция — sb << "DtlsTransport[" << transport_name() << "|" << component_ << "|" << RECEIVING_ABBREV[receiving()] << WRITABLE_ABBREV[writable()] << "]"
207 Возвращает sb.Release()
```

<a id="sym-2017339"></a>

## cricket::DtlsTransport::ConnectToIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 211 · prototype

```
void cricket::DtlsTransport::ConnectToIceTransport()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017340"></a>

## cricket::DtlsTransport::OnWritableState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 213 · prototype

```
void cricket::DtlsTransport::OnWritableState(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017341"></a>

## cricket::DtlsTransport::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 214 · prototype

```
void cricket::DtlsTransport::OnReadPacket(rtc::PacketTransportInternal * transport,const char * data,size_t size,const int64_t & packet_time_us,int flags)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017342"></a>

## cricket::DtlsTransport::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 219 · prototype

```
void cricket::DtlsTransport::OnSentPacket(rtc::PacketTransportInternal * transport,const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017343"></a>

## cricket::DtlsTransport::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 221 · prototype

```
void cricket::DtlsTransport::OnReadyToSend(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017344"></a>

## cricket::DtlsTransport::OnReceivingState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 222 · prototype

```
void cricket::DtlsTransport::OnReceivingState(rtc::PacketTransportInternal * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017345"></a>

## cricket::DtlsTransport::OnDtlsEvent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 223 · prototype

```
void cricket::DtlsTransport::OnDtlsEvent(rtc::StreamInterface * stream_,int sig,int err)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017346"></a>

## cricket::DtlsTransport::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 224 · prototype

```
void cricket::DtlsTransport::OnNetworkRouteChanged(absl::optional<rtc::NetworkRoute> network_route)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017347"></a>

## cricket::DtlsTransport::SetupDtls

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 225 · prototype

```
bool cricket::DtlsTransport::SetupDtls()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017348"></a>

## cricket::DtlsTransport::MaybeStartDtls

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 226 · prototype

```
void cricket::DtlsTransport::MaybeStartDtls()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017349"></a>

## cricket::DtlsTransport::HandleDtlsPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 227 · prototype

```
bool cricket::DtlsTransport::HandleDtlsPacket(const char * data,size_t size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017350"></a>

## cricket::DtlsTransport::OnDtlsHandshakeError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 228 · prototype

```
void cricket::DtlsTransport::OnDtlsHandshakeError(rtc::SSLHandshakeError error)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017351"></a>

## cricket::DtlsTransport::ConfigureHandshakeTimeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 229 · prototype

```
void cricket::DtlsTransport::ConfigureHandshakeTimeout()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017352"></a>

## cricket::DtlsTransport::set_receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 231 · prototype

```
void cricket::DtlsTransport::set_receiving(bool receiving)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017353"></a>

## cricket::DtlsTransport::set_writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 232 · prototype

```
void cricket::DtlsTransport::set_writable(bool writable)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017354"></a>

## cricket::DtlsTransport::set_dtls_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport.h, строка 234 · prototype

```
void cricket::DtlsTransport::set_dtls_state(webrtc::DtlsTransportState state)
```

Комментарий исходника

```
Sets the DTLS state, signaling if necessary.
```

<a id="sym-2017355"></a>

## cricket::DtlsTransportFactory::~DtlsTransportFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_factory.h, строка 30 · prototype

```
cricket::DtlsTransportFactory::~DtlsTransportFactory()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017356"></a>

## cricket::DtlsTransportFactory::CreateDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_factory.h, строка 32 · prototype

```
std::unique_ptr<DtlsTransportInternal> cricket::DtlsTransportFactory::CreateDtlsTransport(IceTransportInternal * ice,const webrtc::CryptoOptions & crypto_options,rtc::SSLProtocolVersion max_version)
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017357"></a>

## cricket::DtlsTransportInternal::DtlsTransportInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 51 · prototype

```
cricket::DtlsTransportInternal::DtlsTransportInternal(const DtlsTransportInternal &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2017358"></a>

## cricket::DtlsTransportInternal::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 52 · prototype

```
DtlsTransportInternal & cricket::DtlsTransportInternal::operator =(const DtlsTransportInternal &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2017359"></a>

## cricket::DtlsTransportInternal::dtls_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 54 · prototype

```
webrtc::DtlsTransportState cricket::DtlsTransportInternal::dtls_state() const
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017360"></a>

## cricket::DtlsTransportInternal::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 56 · prototype

```
int cricket::DtlsTransportInternal::component() const
```

Явное объявление · строки 56–56

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017361"></a>

## cricket::DtlsTransportInternal::IsDtlsActive

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 58 · prototype

```
bool cricket::DtlsTransportInternal::IsDtlsActive() const
```

Явное объявление · строки 58–58

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017362"></a>

## cricket::DtlsTransportInternal::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 60 · prototype

```
bool cricket::DtlsTransportInternal::GetDtlsRole(rtc::SSLRole * role) const
```

Явное объявление · строки 60–60

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017363"></a>

## cricket::DtlsTransportInternal::SetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 62 · prototype

```
bool cricket::DtlsTransportInternal::SetDtlsRole(rtc::SSLRole role)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017364"></a>

## cricket::DtlsTransportInternal::GetSslVersionBytes

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 65 · prototype

```
bool cricket::DtlsTransportInternal::GetSslVersionBytes(int * version) const
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017365"></a>

## cricket::DtlsTransportInternal::GetSrtpCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 68 · prototype

```
bool cricket::DtlsTransportInternal::GetSrtpCryptoSuite(int * cipher)
```

Явное объявление · строки 68–68

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017366"></a>

## cricket::DtlsTransportInternal::GetSslCipherSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 72 · prototype

```
bool cricket::DtlsTransportInternal::GetSslCipherSuite(int * cipher)
```

Явное объявление · строки 72–72

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017367"></a>

## cricket::DtlsTransportInternal::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 75 · prototype

```
rtc::scoped_refptr<rtc::RTCCertificate> cricket::DtlsTransportInternal::GetLocalCertificate() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017368"></a>

## cricket::DtlsTransportInternal::SetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 78 · prototype

```
bool cricket::DtlsTransportInternal::SetLocalCertificate(const rtc::scoped_refptr<rtc::RTCCertificate> & certificate)
```

Явное объявление · строки 78–78

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017369"></a>

## cricket::DtlsTransportInternal::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 82 · prototype

```
std::unique_ptr<rtc::SSLCertChain> cricket::DtlsTransportInternal::GetRemoteSSLCertChain() const
```

Явное объявление · строки 82–82

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017370"></a>

## cricket::DtlsTransportInternal::ExportKeyingMaterial

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 85 · prototype

```
bool cricket::DtlsTransportInternal::ExportKeyingMaterial(absl::string_view label,const uint8_t * context,size_t context_len,bool use_context,uint8_t * result,size_t result_len)
```

Явное объявление · строки 85–85

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017371"></a>

## cricket::DtlsTransportInternal::SetRemoteFingerprint

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 94 · prototype

```
ABSL_DEPRECATED ("Use SetRemoteParameters instead.")bool cricket::DtlsTransportInternal::SetRemoteFingerprint(absl::string_view digest_alg,const uint8_t * digest,size_t digest_len)
```

Явное объявление · строки 94–94

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017372"></a>

## cricket::DtlsTransportInternal::SetRemoteParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 99 · prototype

```
webrtc::RTCError cricket::DtlsTransportInternal::SetRemoteParameters(absl::string_view digest_alg,const uint8_t * digest,size_t digest_len,absl::optional<rtc::SSLRole> role)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017373"></a>

## cricket::DtlsTransportInternal::SetSslMaxProtocolVersion

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 106 · function

```
ABSL_DEPRECATED ("Set the max version via construction.")bool cricket::DtlsTransportInternal::SetSslMaxProtocolVersion(rtc::SSLProtocolVersion version)
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 106–108

```
107 Возвращает true
```

<a id="sym-2017374"></a>

## cricket::DtlsTransportInternal::ice_transport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 111 · prototype

```
IceTransportInternal * cricket::DtlsTransportInternal::ice_transport()
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017375"></a>

## cricket::DtlsTransportInternal::SubscribeDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 115 · function

```
void cricket::DtlsTransportInternal::SubscribeDtlsTransportState(F && callback)
```

AST · строки 115–117

```
116 Вызывает dtls_transport_state_callback_list_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2017376"></a>

## cricket::DtlsTransportInternal::SubscribeDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 120 · function

```
void cricket::DtlsTransportInternal::SubscribeDtlsTransportState(const void * id,F && callback)
```

AST · строки 120–123

```
121 Вызывает dtls_transport_state_callback_list_.AddReceiver(id, std::forward<F>(callback))
```

<a id="sym-2017377"></a>

## cricket::DtlsTransportInternal::UnsubscribeDtlsTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 125 · function

```
void cricket::DtlsTransportInternal::UnsubscribeDtlsTransportState(const void * id)
```

Передаёт управление dtls_transport_state_callback_list_.RemoveReceivers с аргументами id. Сам вызов записан как отдельная инструкция.

AST · строки 125–127

```
126 Вызывает dtls_transport_state_callback_list_.RemoveReceivers(id)
```

<a id="sym-2017378"></a>

## cricket::DtlsTransportInternal::SendDtlsState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 129 · function

```
void cricket::DtlsTransportInternal::SendDtlsState(DtlsTransportInternal * transport,webrtc::DtlsTransportState state)
```

Передаёт управление dtls_transport_state_callback_list_.Send с аргументами transport, state. Сам вызов записан как отдельная инструкция.

AST · строки 129–132

```
131 Вызывает dtls_transport_state_callback_list_.Send(transport, state)
```

<a id="sym-2017379"></a>

## cricket::DtlsTransportInternal::SubscribeDtlsHandshakeError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 137 · function

```
void cricket::DtlsTransportInternal::SubscribeDtlsHandshakeError(F && callback)
```

AST · строки 137–139

```
138 Вызывает dtls_handshake_error_callback_list_.AddReceiver(std::forward<F>(callback))
```

<a id="sym-2017380"></a>

## cricket::DtlsTransportInternal::SendDtlsHandshakeError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 141 · function

```
void cricket::DtlsTransportInternal::SendDtlsHandshakeError(rtc::SSLHandshakeError error)
```

Передаёт управление dtls_handshake_error_callback_list_.Send с аргументами error. Сам вызов записан как отдельная инструкция.

AST · строки 141–143

```
142 Вызывает dtls_handshake_error_callback_list_.Send(error)
```

<a id="sym-2017381"></a>

## cricket::DtlsTransportInternal::DtlsTransportInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/dtls_transport_internal.h, строка 146 · prototype

```
cricket::DtlsTransportInternal::DtlsTransportInternal()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017382"></a>

## cricket::FakeDtlsTransport::FakeDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 34 · function

```
cricket::FakeDtlsTransport::FakeDtlsTransport(FakeIceTransport * ice_transport)
```

AST · строки 34–44

```
35 Инициализирует — : ice_transport_(ice_transport), transport_name_(ice_transport->transport_name()), component_(ice_transport->component()), dtls_fingerprint_("", nullptr)
39 Вызывает RTC_DCHECK(ice_transport_)
40 Вызывает ice_transport_->SignalReadPacket.connect( this, &FakeDtlsTransport::OnIceTransportReadPacket)
42 Вызывает ice_transport_->SignalNetworkRouteChanged.connect( this, &FakeDtlsTransport::OnNetworkRouteChanged)
```

<a id="sym-2017383"></a>

## cricket::FakeDtlsTransport::FakeDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 46 · function

```
cricket::FakeDtlsTransport::FakeDtlsTransport(std::unique_ptr<FakeIceTransport> ice)
```

AST · строки 46–56

```
47 Инициализирует — : owned_ice_transport_(std::move(ice)), transport_name_(owned_ice_transport_->transport_name()), component_(owned_ice_transport_->component()), dtls_fingerprint_("", rtc::ArrayView<const uint8_t>())
51 Записывает в ice_transport_ значение owned_ice_transport_.get()
52 Вызывает ice_transport_->SignalReadPacket.connect( this, &FakeDtlsTransport::OnIceTransportReadPacket)
54 Вызывает ice_transport_->SignalNetworkRouteChanged.connect( this, &FakeDtlsTransport::OnNetworkRouteChanged)
```

<a id="sym-2017384"></a>

## cricket::FakeDtlsTransport::FakeDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 60 · function

```
cricket::FakeDtlsTransport::FakeDtlsTransport(const std::string & name,int component)
```

AST · строки 60–62

```
61 Инициализирует — : FakeDtlsTransport(std::make_unique<FakeIceTransport>(name, component))
61 Пустое тело функции.
```

<a id="sym-2017385"></a>

## cricket::FakeDtlsTransport::FakeDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 63 · function

```
cricket::FakeDtlsTransport::FakeDtlsTransport(const std::string & name,int component,rtc::Thread * network_thread)
```

AST · строки 63–68

```
66 Инициализирует — : FakeDtlsTransport(std::make_unique<FakeIceTransport>(name, component, network_thread))
68 Пустое тело функции.
```

<a id="sym-2017386"></a>

## cricket::FakeDtlsTransport::~FakeDtlsTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 70 · function

```
cricket::FakeDtlsTransport::~FakeDtlsTransport()
```

AST · строки 70–74

```
71 Если (dest_ && dest_->dest_ == this)
72   Записывает в dest_->dest_ значение nullptr
```

<a id="sym-2017387"></a>

## cricket::FakeDtlsTransport::fake_ice_transport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 77 · function

```
FakeIceTransport * cricket::FakeDtlsTransport::fake_ice_transport()
```

AST · строки 77–77

```
77 Возвращает ice_transport_
```

<a id="sym-2017388"></a>

## cricket::FakeDtlsTransport::SetAsync

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 81 · function

```
void cricket::FakeDtlsTransport::SetAsync(bool async)
```

Передаёт управление ice_transport_->SetAsync с аргументами async. Сам вызов записан как отдельная инструкция.

AST · строки 81–81

```
81 Вызывает ice_transport_->SetAsync(async)
```

<a id="sym-2017389"></a>

## cricket::FakeDtlsTransport::SetAsyncDelay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 82 · function

```
void cricket::FakeDtlsTransport::SetAsyncDelay(int delay_ms)
```

Передаёт управление ice_transport_->SetAsyncDelay с аргументами delay_ms. Сам вызов записан как отдельная инструкция.

AST · строки 82–82

```
82 Вызывает ice_transport_->SetAsyncDelay(delay_ms)
```

<a id="sym-2017390"></a>

## cricket::FakeDtlsTransport::SetWritable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 86 · function

```
void cricket::FakeDtlsTransport::SetWritable(bool writable)
```

AST · строки 86–89

```
87 Вызывает ice_transport_->SetWritable(writable)
88 Вызывает set_writable(writable)
```

<a id="sym-2017391"></a>

## cricket::FakeDtlsTransport::SetReceiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 90 · function

```
void cricket::FakeDtlsTransport::SetReceiving(bool receiving)
```

AST · строки 90–93

```
91 Вызывает ice_transport_->SetReceiving(receiving)
92 Вызывает set_receiving(receiving)
```

<a id="sym-2017392"></a>

## cricket::FakeDtlsTransport::SetDtlsState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 94 · function

```
void cricket::FakeDtlsTransport::SetDtlsState(webrtc::DtlsTransportState state)
```

AST · строки 94–97

```
95 Записывает в dtls_state_ значение state
96 Вызывает SendDtlsState(this, dtls_state_)
```

<a id="sym-2017393"></a>

## cricket::FakeDtlsTransport::SetDestination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 102 · function

```
void cricket::FakeDtlsTransport::SetDestination(FakeDtlsTransport * dest,bool asymmetric=false)
```

AST · строки 102–135

```
103 Если (dest == dest_)
104   Завершает вызов без значения
106 Операция — RTC_DCHECK(!dest || !dest_) << "Changing fake destination from one to another is not supported."
108 Если (dest && !dest_)
110   Записывает в dest_ значение dest
111   Если (local_cert_ && dest_->local_cert_)
112     Записывает в do_dtls_ значение true
113     Операция — RTC_LOG(LS_INFO) << "FakeDtlsTransport is doing DTLS"
114   Иначе
115     Записывает в do_dtls_ значение false
116     Операция — RTC_LOG(LS_INFO) << "FakeDtlsTransport is not doing DTLS"
118   Вызывает SetWritable(true)
119   Если (!asymmetric)
120     Вызывает dest->SetDestination(this, true)
123   Если (!dtls_role_)
124     Записывает в dtls_role_ значение std::move(rtc::SSL_CLIENT)
126   Вызывает SetDtlsState(webrtc::DtlsTransportState::kConnected)
127   Вызывает ice_transport_->SetDestination( static_cast<FakeIceTransport*>(dest->ice_transport()), asymmetric)
129 Иначе
131   Записывает в dest_ значение nullptr
132   Вызывает SetWritable(false)
133   Вызывает ice_transport_->SetDestination(nullptr, asymmetric)
```

<a id="sym-2017394"></a>

## cricket::FakeDtlsTransport::dtls_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 138 · function

```
webrtc::DtlsTransportState cricket::FakeDtlsTransport::dtls_state() const
```

AST · строки 138–138

```
138 Возвращает dtls_state_
```

<a id="sym-2017395"></a>

## cricket::FakeDtlsTransport::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 139 · function

```
const std::string & cricket::FakeDtlsTransport::transport_name() const
```

Границы Ctags · строки 139–139

```
139 Возвращает transport_name_
```

<a id="sym-2017396"></a>

## cricket::FakeDtlsTransport::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 140 · function

```
int cricket::FakeDtlsTransport::component() const
```

AST · строки 140–140

```
140 Возвращает component_
```

<a id="sym-2017397"></a>

## cricket::FakeDtlsTransport::dtls_fingerprint

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 141 · function

```
const rtc::SSLFingerprint & cricket::FakeDtlsTransport::dtls_fingerprint() const
```

Границы Ctags · строки 141–143

```
142 Возвращает dtls_fingerprint_
```

<a id="sym-2017398"></a>

## cricket::FakeDtlsTransport::SetRemoteParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 144 · function

```
webrtc::RTCError cricket::FakeDtlsTransport::SetRemoteParameters(absl::string_view alg,const uint8_t * digest,size_t digest_len,absl::optional<rtc::SSLRole> role)
```

AST · строки 144–153

```
148 Если (role)
149   Вызывает SetDtlsRole(*role)
151 Вызывает SetRemoteFingerprint(alg, digest, digest_len)
152 Возвращает webrtc::RTCError::OK()
```

<a id="sym-2017399"></a>

## cricket::FakeDtlsTransport::SetRemoteFingerprint

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 154 · function

```
bool cricket::FakeDtlsTransport::SetRemoteFingerprint(absl::string_view alg,const uint8_t * digest,size_t digest_len)
```

AST · строки 154–160

```
157 Записывает в dtls_fingerprint_ значение rtc::SSLFingerprint(alg, rtc::MakeArrayView(digest, digest_len))
159 Возвращает true
```

<a id="sym-2017400"></a>

## cricket::FakeDtlsTransport::SetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 161 · function

```
bool cricket::FakeDtlsTransport::SetDtlsRole(rtc::SSLRole role)
```

AST · строки 161–164

```
162 Записывает в dtls_role_ значение std::move(role)
163 Возвращает true
```

<a id="sym-2017401"></a>

## cricket::FakeDtlsTransport::GetDtlsRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 165 · function

```
bool cricket::FakeDtlsTransport::GetDtlsRole(rtc::SSLRole * role) const
```

AST · строки 165–171

```
166 Если (!dtls_role_)
167   Возвращает false
169 Записывает в *role значение *dtls_role_
170 Возвращает true
```

<a id="sym-2017402"></a>

## cricket::FakeDtlsTransport::SetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 172 · function

```
bool cricket::FakeDtlsTransport::SetLocalCertificate(const rtc::scoped_refptr<rtc::RTCCertificate> & certificate)
```

AST · строки 172–177

```
174 Записывает в do_dtls_ значение true
175 Записывает в local_cert_ значение certificate
176 Возвращает true
```

<a id="sym-2017403"></a>

## cricket::FakeDtlsTransport::SetRemoteSSLCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 178 · function

```
void cricket::FakeDtlsTransport::SetRemoteSSLCertificate(rtc::FakeSSLCertificate * cert)
```

Выполняет присваивание remote_cert_ из cert. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 178–180

```
179 Записывает в remote_cert_ значение cert
```

<a id="sym-2017404"></a>

## cricket::FakeDtlsTransport::IsDtlsActive

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 181 · function

```
bool cricket::FakeDtlsTransport::IsDtlsActive() const
```

AST · строки 181–181

```
181 Возвращает do_dtls_
```

<a id="sym-2017405"></a>

## cricket::FakeDtlsTransport::GetSslVersionBytes

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 182 · function

```
bool cricket::FakeDtlsTransport::GetSslVersionBytes(int * version) const
```

AST · строки 182–188

```
183 Если (!do_dtls_)
184   Возвращает false
186 Записывает в *version значение 0x0102
187 Возвращает true
```

<a id="sym-2017406"></a>

## cricket::FakeDtlsTransport::GetSrtpCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 189 · function

```
bool cricket::FakeDtlsTransport::GetSrtpCryptoSuite(int * crypto_suite)
```

AST · строки 189–195

```
190 Если (!do_dtls_)
191   Возвращает false
193 Записывает в *crypto_suite значение crypto_suite_
194 Возвращает true
```

<a id="sym-2017407"></a>

## cricket::FakeDtlsTransport::SetSrtpCryptoSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 196 · function

```
void cricket::FakeDtlsTransport::SetSrtpCryptoSuite(int crypto_suite)
```

Выполняет присваивание crypto_suite_ из crypto_suite. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 196–196

```
196 Записывает в crypto_suite_ значение crypto_suite
```

<a id="sym-2017408"></a>

## cricket::FakeDtlsTransport::GetSslCipherSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 198 · function

```
bool cricket::FakeDtlsTransport::GetSslCipherSuite(int * cipher_suite)
```

AST · строки 198–204

```
199 Если (ssl_cipher_suite_)
200   Записывает в *cipher_suite значение *ssl_cipher_suite_
201   Возвращает true
203 Возвращает false
```

<a id="sym-2017409"></a>

## cricket::FakeDtlsTransport::SetSslCipherSuite

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 205 · function

```
void cricket::FakeDtlsTransport::SetSslCipherSuite(absl::optional<int> cipher_suite)
```

Выполняет присваивание ssl_cipher_suite_ из cipher_suite. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 205–207

```
206 Записывает в ssl_cipher_suite_ значение cipher_suite
```

<a id="sym-2017410"></a>

## cricket::FakeDtlsTransport::GetLocalCertificate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 208 · function

```
rtc::scoped_refptr<rtc::RTCCertificate> cricket::FakeDtlsTransport::GetLocalCertificate() const
```

AST · строки 208–210

```
209 Возвращает local_cert_
```

<a id="sym-2017411"></a>

## cricket::FakeDtlsTransport::GetRemoteSSLCertChain

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 211 · function

```
std::unique_ptr<rtc::SSLCertChain> cricket::FakeDtlsTransport::GetRemoteSSLCertChain() const
```

AST · строки 211–216

```
212 Если (!remote_cert_)
213   Возвращает nullptr
215 Возвращает std::make_unique<rtc::SSLCertChain>(remote_cert_->Clone())
```

<a id="sym-2017412"></a>

## cricket::FakeDtlsTransport::ExportKeyingMaterial

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 217 · function

```
bool cricket::FakeDtlsTransport::ExportKeyingMaterial(absl::string_view label,const uint8_t * context,size_t context_len,bool use_context,uint8_t * result,size_t result_len)
```

AST · строки 217–228

```
223 Если (!do_dtls_)
224   Возвращает false
226 Вызывает memset(result, 0xff, result_len)
227 Возвращает true
```

<a id="sym-2017413"></a>

## cricket::FakeDtlsTransport::set_ssl_max_protocol_version

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 229 · function

```
void cricket::FakeDtlsTransport::set_ssl_max_protocol_version(rtc::SSLProtocolVersion version)
```

Выполняет присваивание ssl_max_version_ из version. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 229–231

```
230 Записывает в ssl_max_version_ значение version
```

<a id="sym-2017414"></a>

## cricket::FakeDtlsTransport::ssl_max_protocol_version

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 232 · function

```
rtc::SSLProtocolVersion cricket::FakeDtlsTransport::ssl_max_protocol_version() const
```

AST · строки 232–234

```
233 Возвращает ssl_max_version_
```

<a id="sym-2017415"></a>

## cricket::FakeDtlsTransport::ice_transport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 236 · function

```
IceTransportInternal * cricket::FakeDtlsTransport::ice_transport()
```

AST · строки 236–236

```
236 Возвращает ice_transport_
```

<a id="sym-2017416"></a>

## cricket::FakeDtlsTransport::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 240 · function

```
bool cricket::FakeDtlsTransport::writable() const
```

AST · строки 240–240

```
240 Возвращает writable_
```

<a id="sym-2017417"></a>

## cricket::FakeDtlsTransport::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 241 · function

```
bool cricket::FakeDtlsTransport::receiving() const
```

AST · строки 241–241

```
241 Возвращает receiving_
```

<a id="sym-2017418"></a>

## cricket::FakeDtlsTransport::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 242 · function

```
int cricket::FakeDtlsTransport::SendPacket(const char * data,size_t len,const rtc::PacketOptions & options,int flags)
```

AST · строки 242–251

```
247 Если (flags != PF_SRTP_BYPASS && flags != 0)
248   Возвращает -1
250 Возвращает ice_transport_->SendPacket(data, len, options, flags)
```

<a id="sym-2017419"></a>

## cricket::FakeDtlsTransport::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 252 · function

```
int cricket::FakeDtlsTransport::SetOption(rtc::Socket::Option opt,int value)
```

Возвращает результат ice_transport_->SetOption с аргументами opt, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 252–254

```
253 Возвращает ice_transport_->SetOption(opt, value)
```

<a id="sym-2017420"></a>

## cricket::FakeDtlsTransport::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 255 · function

```
bool cricket::FakeDtlsTransport::GetOption(rtc::Socket::Option opt,int * value)
```

Возвращает результат ice_transport_->GetOption с аргументами opt, value. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 255–257

```
256 Возвращает ice_transport_->GetOption(opt, value)
```

<a id="sym-2017421"></a>

## cricket::FakeDtlsTransport::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 258 · function

```
int cricket::FakeDtlsTransport::GetError()
```

Возвращает результат ice_transport_->GetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 258–258

```
258 Возвращает ice_transport_->GetError()
```

<a id="sym-2017422"></a>

## cricket::FakeDtlsTransport::network_route

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 260 · function

```
absl::optional<rtc::NetworkRoute> cricket::FakeDtlsTransport::network_route() const
```

Возвращает результат ice_transport_->network_route без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 260–262

```
261 Возвращает ice_transport_->network_route()
```

<a id="sym-2017423"></a>

## cricket::FakeDtlsTransport::OnIceTransportReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 265 · function

```
void cricket::FakeDtlsTransport::OnIceTransportReadPacket(PacketTransportInternal * ice_,const char * data,size_t len,const int64_t & packet_time_us,int flags)
```

Передаёт управление SignalReadPacket с аргументами this, data, len, packet_time_us, flags. Сам вызов записан как отдельная инструкция.

AST · строки 265–271

```
270 Вызывает SignalReadPacket(this, data, len, packet_time_us, flags)
```

<a id="sym-2017424"></a>

## cricket::FakeDtlsTransport::set_receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 273 · function

```
void cricket::FakeDtlsTransport::set_receiving(bool receiving)
```

AST · строки 273–279

```
274 Если (receiving_ == receiving)
275   Завершает вызов без значения
277 Записывает в receiving_ значение receiving
278 Вызывает SignalReceivingState(this)
```

<a id="sym-2017425"></a>

## cricket::FakeDtlsTransport::set_writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 281 · function

```
void cricket::FakeDtlsTransport::set_writable(bool writable)
```

AST · строки 281–290

```
282 Если (writable_ == writable)
283   Завершает вызов без значения
285 Записывает в writable_ значение writable
286 Если (writable_)
287   Вызывает SignalReadyToSend(this)
289 Вызывает SignalWritableState(this)
```

<a id="sym-2017426"></a>

## cricket::FakeDtlsTransport::OnNetworkRouteChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_dtls_transport.h, строка 292 · function

```
void cricket::FakeDtlsTransport::OnNetworkRouteChanged(absl::optional<rtc::NetworkRoute> network_route)
```

Передаёт управление SignalNetworkRouteChanged с аргументами network_route. Сам вызов записан как отдельная инструкция.

AST · строки 292–294

```
293 Вызывает SignalNetworkRouteChanged(network_route)
```

<a id="sym-2017427"></a>

## cricket::FakeIceTransport::FakeIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 38 · function

```
cricket::FakeIceTransport::FakeIceTransport(absl::string_view name,int component,rtc::Thread * network_thread=nullptr)
```

AST · строки 38–46

```
41 Инициализирует — : name_(name), component_(component), network_thread_(network_thread ? network_thread : rtc::Thread::Current())
45 Вызывает RTC_DCHECK(network_thread_)
```

<a id="sym-2017428"></a>

## cricket::FakeIceTransport::~FakeIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 49 · function

```
cricket::FakeIceTransport::~FakeIceTransport()
```

AST · строки 49–53

```
50 Если (dest_ && dest_->dest_ == this)
51   Записывает в dest_->dest_ значение nullptr
```

<a id="sym-2017429"></a>

## cricket::FakeIceTransport::SetAsync

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 57 · function

```
void cricket::FakeIceTransport::SetAsync(bool async)
```

AST · строки 57–60

```
58 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
59 Записывает в async_ значение async
```

<a id="sym-2017430"></a>

## cricket::FakeIceTransport::SetAsyncDelay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 61 · function

```
void cricket::FakeIceTransport::SetAsyncDelay(int delay_ms)
```

AST · строки 61–64

```
62 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
63 Записывает в async_delay_ms_ значение delay_ms
```

<a id="sym-2017431"></a>

## cricket::FakeIceTransport::SetWritable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 68 · function

```
void cricket::FakeIceTransport::SetWritable(bool writable)
```

AST · строки 68–71

```
69 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
70 Вызывает set_writable(writable)
```

<a id="sym-2017432"></a>

## cricket::FakeIceTransport::SetReceiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 72 · function

```
void cricket::FakeIceTransport::SetReceiving(bool receiving)
```

AST · строки 72–75

```
73 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
74 Вызывает set_receiving(receiving)
```

<a id="sym-2017433"></a>

## cricket::FakeIceTransport::SetDestination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 80 · function

```
void cricket::FakeIceTransport::SetDestination(FakeIceTransport * dest,bool asymmetric=false)
```

AST · строки 80–99

```
81 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
82 Если (dest == dest_)
83   Завершает вызов без значения
85 Операция — RTC_DCHECK(!dest || !dest_) << "Changing fake destination from one to another is not supported."
87 Если (dest)
89   Записывает в dest_ значение dest
90   Вызывает set_writable(true)
91   Если (!asymmetric)
92     Вызывает dest->SetDestination(this, true)
94 Иначе
96   Записывает в dest_ значение nullptr
97   Вызывает set_writable(false)
```

<a id="sym-2017434"></a>

## cricket::FakeIceTransport::SetTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 101 · function

```
void cricket::FakeIceTransport::SetTransportState(webrtc::IceTransportState state,IceTransportState legacy_state)
```

AST · строки 101–107

```
103 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
104 Записывает в transport_state_ значение state
105 Записывает в legacy_transport_state_ значение legacy_state
106 Вызывает SignalIceTransportStateChanged(this)
```

<a id="sym-2017435"></a>

## cricket::FakeIceTransport::SetConnectionCount

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 109 · function

```
void cricket::FakeIceTransport::SetConnectionCount(size_t connection_count)
```

AST · строки 109–121

```
110 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
111 Объявляет — size_t old_connection_count = connection_count_;
112 Записывает в connection_count_ значение connection_count
113 Если (connection_count)
114   Записывает в had_connection_ значение true
118 Если (connection_count_ < old_connection_count)
119   Вызывает SignalStateChanged(this)
```

<a id="sym-2017436"></a>

## cricket::FakeIceTransport::SetCandidatesGatheringComplete

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 123 · function

```
void cricket::FakeIceTransport::SetCandidatesGatheringComplete()
```

AST · строки 123–129

```
124 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
125 Если (gathering_state_ != kIceGatheringComplete)
126   Записывает в gathering_state_ значение kIceGatheringComplete
127   Вызывает SignalGatheringState(this)
```

<a id="sym-2017437"></a>

## cricket::FakeIceTransport::receiving_timeout

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 132 · function

```
int cricket::FakeIceTransport::receiving_timeout() const
```

AST · строки 132–135

```
133 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
134 Возвращает ice_config_.receiving_timeout_or_default()
```

<a id="sym-2017438"></a>

## cricket::FakeIceTransport::gather_continually

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 136 · function

```
bool cricket::FakeIceTransport::gather_continually() const
```

AST · строки 136–139

```
137 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
138 Возвращает ice_config_.gather_continually()
```

<a id="sym-2017439"></a>

## cricket::FakeIceTransport::remote_candidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 140 · function

```
const Candidates & cricket::FakeIceTransport::remote_candidates() const
```

Границы Ctags · строки 140–143

```
141 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
142 Возвращает remote_candidates_
```

<a id="sym-2017440"></a>

## cricket::FakeIceTransport::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 146 · function

```
const std::string & cricket::FakeIceTransport::transport_name() const
```

Границы Ctags · строки 146–146

```
146 Возвращает name_
```

<a id="sym-2017441"></a>

## cricket::FakeIceTransport::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 147 · function

```
int cricket::FakeIceTransport::component() const
```

AST · строки 147–147

```
147 Возвращает component_
```

<a id="sym-2017442"></a>

## cricket::FakeIceTransport::IceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 148 · function

```
uint64_t cricket::FakeIceTransport::IceTiebreaker() const
```

AST · строки 148–151

```
149 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
150 Возвращает tiebreaker_
```

<a id="sym-2017443"></a>

## cricket::FakeIceTransport::remote_ice_mode

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 152 · function

```
IceMode cricket::FakeIceTransport::remote_ice_mode() const
```

AST · строки 152–155

```
153 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
154 Возвращает remote_ice_mode_
```

<a id="sym-2017444"></a>

## cricket::FakeIceTransport::ice_ufrag

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 156 · function

```
const std::string & cricket::FakeIceTransport::ice_ufrag() const
```

Границы Ctags · строки 156–156

```
156 Возвращает ice_parameters_.ufrag
```

<a id="sym-2017445"></a>

## cricket::FakeIceTransport::ice_pwd

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 157 · function

```
const std::string & cricket::FakeIceTransport::ice_pwd() const
```

Границы Ctags · строки 157–157

```
157 Возвращает ice_parameters_.pwd
```

<a id="sym-2017446"></a>

## cricket::FakeIceTransport::remote_ice_ufrag

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 158 · function

```
const std::string & cricket::FakeIceTransport::remote_ice_ufrag() const
```

Границы Ctags · строки 158–160

```
159 Возвращает remote_ice_parameters_.ufrag
```

<a id="sym-2017447"></a>

## cricket::FakeIceTransport::remote_ice_pwd

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 161 · function

```
const std::string & cricket::FakeIceTransport::remote_ice_pwd() const
```

Границы Ctags · строки 161–163

```
162 Возвращает remote_ice_parameters_.pwd
```

<a id="sym-2017448"></a>

## cricket::FakeIceTransport::ice_parameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 164 · function

```
const IceParameters & cricket::FakeIceTransport::ice_parameters() const
```

Границы Ctags · строки 164–164

```
164 Возвращает ice_parameters_
```

<a id="sym-2017449"></a>

## cricket::FakeIceTransport::remote_ice_parameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 165 · function

```
const IceParameters & cricket::FakeIceTransport::remote_ice_parameters() const
```

Границы Ctags · строки 165–167

```
166 Возвращает remote_ice_parameters_
```

<a id="sym-2017450"></a>

## cricket::FakeIceTransport::GetState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 169 · function

```
IceTransportState cricket::FakeIceTransport::GetState() const
```

AST · строки 169–185

```
170 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
171 Если (legacy_transport_state_)
172   Возвращает *legacy_transport_state_
175 Если (connection_count_ == 0)
176   Возвращает had_connection_ ? IceTransportState::STATE_FAILED : IceTransportState::STATE_INIT
180 Если (connection_count_ == 1)
181   Возвращает IceTransportState::STATE_COMPLETED
184 Возвращает IceTransportState::STATE_CONNECTING
```

<a id="sym-2017451"></a>

## cricket::FakeIceTransport::GetIceTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 187 · function

```
webrtc::IceTransportState cricket::FakeIceTransport::GetIceTransportState() const
```

AST · строки 187–203

```
188 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
189 Если (transport_state_)
190   Возвращает *transport_state_
193 Если (connection_count_ == 0)
194   Возвращает had_connection_ ? webrtc::IceTransportState::kFailed : webrtc::IceTransportState::kNew
198 Если (connection_count_ == 1)
199   Возвращает webrtc::IceTransportState::kCompleted
202 Возвращает webrtc::IceTransportState::kConnected
```

<a id="sym-2017452"></a>

## cricket::FakeIceTransport::SetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 205 · function

```
void cricket::FakeIceTransport::SetIceRole(IceRole role)
```

AST · строки 205–208

```
206 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
207 Записывает в role_ значение role
```

<a id="sym-2017453"></a>

## cricket::FakeIceTransport::GetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 209 · function

```
IceRole cricket::FakeIceTransport::GetIceRole() const
```

AST · строки 209–212

```
210 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
211 Возвращает role_
```

<a id="sym-2017454"></a>

## cricket::FakeIceTransport::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 213 · function

```
void cricket::FakeIceTransport::SetIceTiebreaker(uint64_t tiebreaker)
```

AST · строки 213–216

```
214 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
215 Записывает в tiebreaker_ значение tiebreaker
```

<a id="sym-2017455"></a>

## cricket::FakeIceTransport::SetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 217 · function

```
void cricket::FakeIceTransport::SetIceParameters(const IceParameters & ice_params)
```

AST · строки 217–220

```
218 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
219 Записывает в ice_parameters_ значение ice_params
```

<a id="sym-2017456"></a>

## cricket::FakeIceTransport::SetRemoteIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 221 · function

```
void cricket::FakeIceTransport::SetRemoteIceParameters(const IceParameters & params)
```

AST · строки 221–224

```
222 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
223 Записывает в remote_ice_parameters_ значение params
```

<a id="sym-2017457"></a>

## cricket::FakeIceTransport::SetRemoteIceMode

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 226 · function

```
void cricket::FakeIceTransport::SetRemoteIceMode(IceMode mode)
```

AST · строки 226–229

```
227 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
228 Записывает в remote_ice_mode_ значение mode
```

<a id="sym-2017458"></a>

## cricket::FakeIceTransport::MaybeStartGathering

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 231 · function

```
void cricket::FakeIceTransport::MaybeStartGathering()
```

AST · строки 231–237

```
232 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
233 Если (gathering_state_ == kIceGatheringNew)
234   Записывает в gathering_state_ значение kIceGatheringGathering
235   Вызывает SignalGatheringState(this)
```

<a id="sym-2017459"></a>

## cricket::FakeIceTransport::gathering_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 239 · function

```
IceGatheringState cricket::FakeIceTransport::gathering_state() const
```

AST · строки 239–242

```
240 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
241 Возвращает gathering_state_
```

<a id="sym-2017460"></a>

## cricket::FakeIceTransport::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 244 · function

```
void cricket::FakeIceTransport::SetIceConfig(const IceConfig & config)
```

AST · строки 244–247

```
245 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
246 Записывает в ice_config_ значение config
```

<a id="sym-2017461"></a>

## cricket::FakeIceTransport::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 249 · function

```
void cricket::FakeIceTransport::AddRemoteCandidate(const Candidate & candidate)
```

AST · строки 249–252

```
250 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
251 Вызывает remote_candidates_.push_back(candidate)
```

<a id="sym-2017462"></a>

## cricket::FakeIceTransport::RemoveRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 253 · function

```
void cricket::FakeIceTransport::RemoveRemoteCandidate(const Candidate & candidate)
```

AST · строки 253–262

```
254 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
255 Объявляет — auto it = absl::c_find(remote_candidates_, candidate);
256 Если (it == remote_candidates_.end())
257   Операция — RTC_LOG(LS_INFO) << "Trying to remove a candidate which doesn't exist."
258   Завершает вызов без значения
261 Вызывает remote_candidates_.erase(it)
```

<a id="sym-2017463"></a>

## cricket::FakeIceTransport::RemoveAllRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 264 · function

```
void cricket::FakeIceTransport::RemoveAllRemoteCandidates()
```

AST · строки 264–267

```
265 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
266 Вызывает remote_candidates_.clear()
```

<a id="sym-2017464"></a>

## cricket::FakeIceTransport::GetStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 269 · function

```
bool cricket::FakeIceTransport::GetStats(IceTransportStats * ice_transport_stats)
```

AST · строки 269–277

```
270 Объявляет — CandidateStats candidate_stats;
271 Объявляет — ConnectionInfo candidate_pair_stats;
272 Вызывает ice_transport_stats->candidate_stats_list.clear()
273 Вызывает ice_transport_stats->candidate_stats_list.push_back(candidate_stats)
274 Вызывает ice_transport_stats->connection_infos.clear()
275 Вызывает ice_transport_stats->connection_infos.push_back(candidate_pair_stats)
276 Возвращает true
```

<a id="sym-2017465"></a>

## cricket::FakeIceTransport::GetRttEstimate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 279 · function

```
absl::optional<int> cricket::FakeIceTransport::GetRttEstimate()
```

AST · строки 279–279

```
279 Возвращает absl::nullopt
```

<a id="sym-2017466"></a>

## cricket::FakeIceTransport::selected_connection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 281 · function

```
const Connection * cricket::FakeIceTransport::selected_connection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 281–281

```
281 Возвращает nullptr
```

<a id="sym-2017467"></a>

## cricket::FakeIceTransport::GetSelectedCandidatePair

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 282 · function

```
absl::optional<const CandidatePair> cricket::FakeIceTransport::GetSelectedCandidatePair() const
```

AST · строки 282–285

```
284 Возвращает absl::nullopt
```

<a id="sym-2017468"></a>

## cricket::FakeIceTransport::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 288 · function

```
bool cricket::FakeIceTransport::writable() const
```

AST · строки 288–291

```
289 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
290 Возвращает writable_
```

<a id="sym-2017469"></a>

## cricket::FakeIceTransport::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 292 · function

```
bool cricket::FakeIceTransport::receiving() const
```

AST · строки 292–295

```
293 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
294 Возвращает receiving_
```

<a id="sym-2017470"></a>

## cricket::FakeIceTransport::combine_outgoing_packets

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 298 · function

```
void cricket::FakeIceTransport::combine_outgoing_packets(bool combine)
```

AST · строки 298–301

```
299 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
300 Записывает в combine_outgoing_packets_ значение combine
```

<a id="sym-2017471"></a>

## cricket::FakeIceTransport::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 302 · function

```
int cricket::FakeIceTransport::SendPacket(const char * data,size_t len,const rtc::PacketOptions & options,int flags)
```

AST · строки 302–329

```
306 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
307 Если (!dest_)
308   Возвращает -1
311 Вызывает send_packet_.AppendData(data, len)
312 Если (!combine_outgoing_packets_ || send_packet_.size() > len)
313   Объявляет — rtc::CopyOnWriteBuffer packet(std::move(send_packet_));
314   Если (async_)
315     Вызывает network_thread_->PostDelayedTask( SafeTask(task_safety_.flag(), [this, packet] { RTC_DCHECK_RUN_ON(network_thread_); FakeIceTransport::SendPacketInternal(packet); }), TimeDelta::Millis(async_delay_ms_))
322   Иначе
323     Вызывает SendPacketInternal(packet)
326 Объявляет — rtc::SentPacket sent_packet(options.packet_id, rtc::TimeMillis());
327 Вызывает SignalSentPacket(this, sent_packet)
328 Возвращает static_cast<int>(len)
```

<a id="sym-2017472"></a>

## cricket::FakeIceTransport::SendPacket::__anon695111f90102

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 317 · function

```
cricket::FakeIceTransport::SendPacket::__anon695111f90102
```

Лямбда AST · строки 317–320

```
317 Захват лямбды — [this, packet]
318 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
319 Вызывает FakeIceTransport::SendPacketInternal(packet)
```

<a id="sym-2017473"></a>

## cricket::FakeIceTransport::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 331 · function

```
int cricket::FakeIceTransport::SetOption(rtc::Socket::Option opt,int value)
```

AST · строки 331–335

```
332 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
333 Записывает в socket_options_[opt] значение value
334 Возвращает true
```

<a id="sym-2017474"></a>

## cricket::FakeIceTransport::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 336 · function

```
bool cricket::FakeIceTransport::GetOption(rtc::Socket::Option opt,int * value)
```

AST · строки 336–345

```
337 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
338 Объявляет — auto it = socket_options_.find(opt);
339 Если (it != socket_options_.end())
340   Записывает в *value значение it->second
341   Возвращает true
342 Иначе
343   Возвращает false
```

<a id="sym-2017475"></a>

## cricket::FakeIceTransport::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 347 · function

```
int cricket::FakeIceTransport::GetError()
```

AST · строки 347–347

```
347 Возвращает 0
```

<a id="sym-2017476"></a>

## cricket::FakeIceTransport::last_sent_packet

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 349 · function

```
rtc::CopyOnWriteBuffer cricket::FakeIceTransport::last_sent_packet()
```

AST · строки 349–352

```
350 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
351 Возвращает last_sent_packet_
```

<a id="sym-2017477"></a>

## cricket::FakeIceTransport::network_route

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 354 · function

```
absl::optional<rtc::NetworkRoute> cricket::FakeIceTransport::network_route() const
```

AST · строки 354–357

```
355 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
356 Возвращает network_route_
```

<a id="sym-2017478"></a>

## cricket::FakeIceTransport::SetNetworkRoute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 358 · function

```
void cricket::FakeIceTransport::SetNetworkRoute(absl::optional<rtc::NetworkRoute> network_route)
```

AST · строки 358–365

```
359 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
360 Записывает в network_route_ значение network_route
361 Вызывает SendTask(network_thread_, [this] { RTC_DCHECK_RUN_ON(network_thread_); SignalNetworkRouteChanged(network_route_); })
```

<a id="sym-2017479"></a>

## cricket::FakeIceTransport::SetNetworkRoute::__anon695111f90202

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 361 · function

```
cricket::FakeIceTransport::SetNetworkRoute::__anon695111f90202
```

Лямбда AST · строки 361–364

```
361 Захват лямбды — [this]
362 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
363 Вызывает SignalNetworkRouteChanged(network_route_)
```

<a id="sym-2017480"></a>

## cricket::FakeIceTransport::set_writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 368 · function

```
void cricket::FakeIceTransport::set_writable(bool writable)
```

Границы Ctags · строки 368–379

```
370 Если (writable_ == writable)
371   Завершает вызов без значения
373 Операция — RTC_LOG(LS_INFO) << "Change writable_ to " << writable
374 Записывает в writable_ значение writable
375 Если (writable_)
376   Вызывает SignalReadyToSend(this)
378 Вызывает SignalWritableState(this)
```

<a id="sym-2017481"></a>

## cricket::FakeIceTransport::set_receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 381 · function

```
void cricket::FakeIceTransport::set_receiving(bool receiving)
```

Границы Ctags · строки 381–388

```
383 Если (receiving_ == receiving)
384   Завершает вызов без значения
386 Записывает в receiving_ значение receiving
387 Вызывает SignalReceivingState(this)
```

<a id="sym-2017482"></a>

## cricket::FakeIceTransport::SendPacketInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 390 · function

```
void cricket::FakeIceTransport::SendPacketInternal(const rtc::CopyOnWriteBuffer & packet)
```

Границы Ctags · строки 390–397

```
392 Если (dest_)
393   Записывает в last_sent_packet_ значение packet
394   Вызывает dest_->SignalReadPacket(dest_, packet.data<char>(), packet.size(), rtc::TimeMicros(), 0)
```

<a id="sym-2017483"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 401 · prototype

```
FakeIceTransport * dest_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017484"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 402 · prototype

```
bool async_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017485"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 403 · prototype

```
int async_delay_ms_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 403–403

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017486"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 404 · prototype

```
Candidates remote_candidates_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017487"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 405 · prototype

```
IceConfig ice_config_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017488"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 406 · prototype

```
IceRole role_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017489"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 407 · prototype

```
uint64_t tiebreaker_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 407–407

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017490"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 408 · prototype

```
IceParameters ice_parameters_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017491"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 409 · prototype

```
IceParameters remote_ice_parameters_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017492"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 410 · prototype

```
IceMode remote_ice_mode_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017493"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 411 · prototype

```
size_t connection_count_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 411–411

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017494"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 413 · prototype

```
absl::optional<webrtc::IceTransportState> transport_state_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017495"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 415 · prototype

```
absl::optional<IceTransportState> legacy_transport_state_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017496"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 416 · prototype

```
IceGatheringState gathering_state_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017497"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 418 · prototype

```
bool had_connection_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017498"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 419 · prototype

```
bool writable_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017499"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 420 · prototype

```
bool receiving_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017500"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 421 · prototype

```
bool combine_outgoing_packets_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017501"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 422 · prototype

```
rtc::CopyOnWriteBuffer send_packet_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017502"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 424 · prototype

```
absl::optional<rtc::NetworkRoute> network_route_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017503"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 426 · prototype

```
std::map<rtc::Socket::Option,int> socket_options_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017504"></a>

## cricket::FakeIceTransport::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 427 · prototype

```
rtc::CopyOnWriteBuffer last_sent_packet_ cricket::FakeIceTransport::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017505"></a>

## cricket::FakeIceTransportWrapper::FakeIceTransportWrapper

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 434 · function

```
cricket::FakeIceTransportWrapper::FakeIceTransportWrapper(std::unique_ptr<cricket::FakeIceTransport> internal)
```

AST · строки 434–436

```
436 Инициализирует — : internal_(std::move(internal))
436 Пустое тело функции.
```

<a id="sym-2017506"></a>

## cricket::FakeIceTransportWrapper::internal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_ice_transport.h, строка 438 · function

```
cricket::IceTransportInternal * cricket::FakeIceTransportWrapper::internal()
```

Возвращает результат internal_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 438–438

```
438 Возвращает internal_.get()
```

<a id="sym-2017507"></a>

## rtc::FakePacketTransport::FakePacketTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 25 · function

```
rtc::FakePacketTransport::FakePacketTransport(const std::string & transport_name)
```

AST · строки 25–26

```
26 Инициализирует — : transport_name_(transport_name)
26 Пустое тело функции.
```

<a id="sym-2017508"></a>

## rtc::FakePacketTransport::~FakePacketTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 27 · function

```
rtc::FakePacketTransport::~FakePacketTransport()
```

AST · строки 27–31

```
28 Если (dest_ && dest_->dest_ == this)
29   Записывает в dest_->dest_ значение nullptr
```

<a id="sym-2017509"></a>

## rtc::FakePacketTransport::SetWritable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 35 · function

```
void rtc::FakePacketTransport::SetWritable(bool writable)
```

Передаёт управление set_writable с аргументами writable. Сам вызов записан как отдельная инструкция.

AST · строки 35–35

```
35 Вызывает set_writable(writable)
```

<a id="sym-2017510"></a>

## rtc::FakePacketTransport::SetReceiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 36 · function

```
void rtc::FakePacketTransport::SetReceiving(bool receiving)
```

Передаёт управление set_receiving с аргументами receiving. Сам вызов записан как отдельная инструкция.

AST · строки 36–36

```
36 Вызывает set_receiving(receiving)
```

<a id="sym-2017511"></a>

## rtc::FakePacketTransport::SetDestination

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 41 · function

```
void rtc::FakePacketTransport::SetDestination(FakePacketTransport * dest,bool asymmetric)
```

AST · строки 41–53

```
42 Если (dest)
43   Записывает в dest_ значение dest
44   Вызывает set_writable(true)
45   Если (!asymmetric)
46     Вызывает dest->SetDestination(this, true)
48 Иначе
50   Записывает в dest_ значение nullptr
51   Вызывает set_writable(false)
```

<a id="sym-2017512"></a>

## rtc::FakePacketTransport::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 56 · function

```
const std::string & rtc::FakePacketTransport::transport_name() const
```

Границы Ctags · строки 56–56

```
56 Возвращает transport_name_
```

<a id="sym-2017513"></a>

## rtc::FakePacketTransport::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 57 · function

```
bool rtc::FakePacketTransport::writable() const
```

AST · строки 57–57

```
57 Возвращает writable_
```

<a id="sym-2017514"></a>

## rtc::FakePacketTransport::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 58 · function

```
bool rtc::FakePacketTransport::receiving() const
```

AST · строки 58–58

```
58 Возвращает receiving_
```

<a id="sym-2017515"></a>

## rtc::FakePacketTransport::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 59 · function

```
int rtc::FakePacketTransport::SendPacket(const char * data,size_t len,const PacketOptions & options,int flags)
```

AST · строки 59–72

```
63 Если (!dest_)
64   Возвращает -1
66 Объявляет — CopyOnWriteBuffer packet(data, len);
67 Вызывает SendPacketInternal(packet)
69 Объявляет — SentPacket sent_packet(options.packet_id, TimeMillis());
70 Вызывает SignalSentPacket(this, sent_packet)
71 Возвращает static_cast<int>(len)
```

<a id="sym-2017516"></a>

## rtc::FakePacketTransport::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 74 · function

```
int rtc::FakePacketTransport::SetOption(Socket::Option opt,int value)
```

AST · строки 74–77

```
75 Записывает в options_[opt] значение value
76 Возвращает 0
```

<a id="sym-2017517"></a>

## rtc::FakePacketTransport::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 79 · function

```
bool rtc::FakePacketTransport::GetOption(Socket::Option opt,int * value)
```

AST · строки 79–86

```
80 Объявляет — auto it = options_.find(opt);
81 Если (it == options_.end())
82   Возвращает false
84 Записывает в *value значение it->second
85 Возвращает true
```

<a id="sym-2017518"></a>

## rtc::FakePacketTransport::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 88 · function

```
int rtc::FakePacketTransport::GetError()
```

AST · строки 88–88

```
88 Возвращает error_
```

<a id="sym-2017519"></a>

## rtc::FakePacketTransport::SetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 89 · function

```
void rtc::FakePacketTransport::SetError(int error)
```

Выполняет присваивание error_ из error. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 89–89

```
89 Записывает в error_ значение error
```

<a id="sym-2017520"></a>

## rtc::FakePacketTransport::last_sent_packet

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 91 · function

```
const CopyOnWriteBuffer * rtc::FakePacketTransport::last_sent_packet()
```

Применяет унарный оператор & к last_sent_packet_ и возвращает результат.

AST · строки 91–91

```
91 Возвращает &last_sent_packet_
```

<a id="sym-2017521"></a>

## rtc::FakePacketTransport::network_route

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 93 · function

```
absl::optional<NetworkRoute> rtc::FakePacketTransport::network_route() const
```

AST · строки 93–95

```
94 Возвращает network_route_
```

<a id="sym-2017522"></a>

## rtc::FakePacketTransport::SetNetworkRoute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 96 · function

```
void rtc::FakePacketTransport::SetNetworkRoute(absl::optional<NetworkRoute> network_route)
```

AST · строки 96–99

```
97 Записывает в network_route_ значение network_route
98 Вызывает SignalNetworkRouteChanged(network_route)
```

<a id="sym-2017523"></a>

## rtc::FakePacketTransport::set_writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 102 · function

```
void rtc::FakePacketTransport::set_writable(bool writable)
```

AST · строки 102–111

```
103 Если (writable_ == writable)
104   Завершает вызов без значения
106 Записывает в writable_ значение writable
107 Если (writable_)
108   Вызывает SignalReadyToSend(this)
110 Вызывает SignalWritableState(this)
```

<a id="sym-2017524"></a>

## rtc::FakePacketTransport::set_receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 113 · function

```
void rtc::FakePacketTransport::set_receiving(bool receiving)
```

AST · строки 113–119

```
114 Если (receiving_ == receiving)
115   Завершает вызов без значения
117 Записывает в receiving_ значение receiving
118 Вызывает SignalReceivingState(this)
```

<a id="sym-2017525"></a>

## rtc::FakePacketTransport::SendPacketInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_packet_transport.h, строка 121 · function

```
void rtc::FakePacketTransport::SendPacketInternal(const CopyOnWriteBuffer & packet)
```

AST · строки 121–127

```
122 Записывает в last_sent_packet_ значение packet
123 Если (dest_)
124   Вызывает dest_->SignalReadPacket(dest_, packet.data<char>(), packet.size(), TimeMicros(), 0)
```

<a id="sym-2017526"></a>

## cricket::TestUDPPort::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 37 · function

```
TestUDPPort * cricket::TestUDPPort::Create(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,bool emit_localhost_for_anyaddress,const webrtc::FieldTrialsView * field_trials)
```

AST · строки 37–54

```
46 Объявляет — TestUDPPort* port = new TestUDPPort(thread, factory, network, min_port, max_port, username, password, emit_localhost_for_anyaddress, field_trials);
49 Если (!port->Init())
50   Операция — delete port
51   Записывает в port значение nullptr
53 Возвращает port
```

<a id="sym-2017527"></a>

## cricket::TestUDPPort::TestUDPPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 57 · function

```
cricket::TestUDPPort::TestUDPPort(rtc::Thread * thread,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username,absl::string_view password,bool emit_localhost_for_anyaddress,const webrtc::FieldTrialsView * field_trials)
```

AST · строки 57–74

```
66 Инициализирует — : UDPPort(thread, factory, network, min_port, max_port, username, password, emit_localhost_for_anyaddress, field_trials)
74 Пустое тело функции.
```

<a id="sym-2017528"></a>

## cricket::FakePortAllocatorSession::FakePortAllocatorSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 82 · function

```
cricket::FakePortAllocatorSession::FakePortAllocatorSession(PortAllocator * allocator,rtc::Thread * network_thread,rtc::PacketSocketFactory * factory,absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd,const webrtc::FieldTrialsView & field_trials)
```

AST · строки 82–113

```
90 Инициализирует — : PortAllocatorSession(content_name, component, ice_ufrag, ice_pwd, allocator->flags()), network_thread_(network_thread), factory_(factory), ipv4_network_("network", "unittest", rtc::IPAddress(INADDR_LOOPBACK), 32), ipv6_network_("network", "unittest", rtc::IPAddress(in6addr_loopback), 64), port_(), port_config_count_(0), stun_servers_(allocator->stun_servers()), turn_servers_(allocator->turn_servers()), field_trials_(field_trials)
110 Вызывает ipv4_network_.AddIP(rtc::IPAddress(INADDR_LOOPBACK))
111 Вызывает ipv6_network_.AddIP(rtc::IPAddress(in6addr_loopback))
112 Вызывает set_ice_tiebreaker(/*kTiebreakerDefault = */ 44444)
```

<a id="sym-2017529"></a>

## cricket::FakePortAllocatorSession::SetCandidateFilter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 115 · function

```
void cricket::FakePortAllocatorSession::SetCandidateFilter(uint32_t filter)
```

Выполняет присваивание candidate_filter_ из filter. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 115–117

```
116 Записывает в candidate_filter_ значение filter
```

<a id="sym-2017530"></a>

## cricket::FakePortAllocatorSession::StartGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 119 · function

```
void cricket::FakePortAllocatorSession::StartGettingPorts()
```

AST · строки 119–136

```
120 Если (!port_)
121   Объявляет — rtc::Network& network = (rtc::HasIPv6Enabled() && (flags() & PORTALLOCATOR_ENABLE_IPV6)) ? ipv6_network_ : ipv4_network_;
125   Вызывает port_.reset(TestUDPPort::Create(network_thread_, factory_, &network, 0, 0, username(), password(), false, &field_trials_))
128   Вызывает RTC_DCHECK(port_)
129   Вызывает port_->SetIceTiebreaker(ice_tiebreaker())
130   Вызывает port_->SubscribePortDestroyed( [this](PortInterface* port) { OnPortDestroyed(port); })
132   Вызывает AddPort(port_.get())
134 Операция — ++port_config_count_
135 Записывает в running_ значение true
```

<a id="sym-2017531"></a>

## cricket::FakePortAllocatorSession::StartGettingPorts::__anonbf69c7610102

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 131 · function

```
cricket::FakePortAllocatorSession::StartGettingPorts::__anonbf69c7610102(PortInterface* port)
```

Лямбда AST · строки 131–131

```
131 Захват лямбды — [this]
131 Вызывает OnPortDestroyed(port)
```

<a id="sym-2017532"></a>

## cricket::FakePortAllocatorSession::StopGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 138 · function

```
void cricket::FakePortAllocatorSession::StopGettingPorts()
```

Выполняет присваивание running_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 138–138

```
138 Записывает в running_ значение false
```

<a id="sym-2017533"></a>

## cricket::FakePortAllocatorSession::IsGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 139 · function

```
bool cricket::FakePortAllocatorSession::IsGettingPorts()
```

AST · строки 139–139

```
139 Возвращает running_
```

<a id="sym-2017534"></a>

## cricket::FakePortAllocatorSession::ClearGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 140 · function

```
void cricket::FakePortAllocatorSession::ClearGettingPorts()
```

Выполняет присваивание is_cleared из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 140–140

```
140 Записывает в is_cleared значение true
```

<a id="sym-2017535"></a>

## cricket::FakePortAllocatorSession::IsCleared

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 141 · function

```
bool cricket::FakePortAllocatorSession::IsCleared() const
```

AST · строки 141–141

```
141 Возвращает is_cleared
```

<a id="sym-2017536"></a>

## cricket::FakePortAllocatorSession::RegatherOnFailedNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 143 · function

```
void cricket::FakePortAllocatorSession::RegatherOnFailedNetworks()
```

Передаёт управление SignalIceRegathering с аргументами this, IceRegatheringReason::NETWORK_FAILURE. Сам вызов записан как отдельная инструкция.

AST · строки 143–145

```
144 Вызывает SignalIceRegathering(this, IceRegatheringReason::NETWORK_FAILURE)
```

<a id="sym-2017537"></a>

## cricket::FakePortAllocatorSession::ReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 147 · function

```
std::vector<PortInterface * > cricket::FakePortAllocatorSession::ReadyPorts() const
```

AST · строки 147–149

```
148 Возвращает ready_ports_
```

<a id="sym-2017538"></a>

## cricket::FakePortAllocatorSession::ReadyCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 150 · function

```
std::vector<Candidate> cricket::FakePortAllocatorSession::ReadyCandidates() const
```

AST · строки 150–152

```
151 Возвращает candidates_
```

<a id="sym-2017539"></a>

## cricket::FakePortAllocatorSession::PruneAllPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 153 · function

```
void cricket::FakePortAllocatorSession::PruneAllPorts()
```

Передаёт управление port_->Prune без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 153–153

```
153 Вызывает port_->Prune()
```

<a id="sym-2017540"></a>

## cricket::FakePortAllocatorSession::CandidatesAllocationDone

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 154 · function

```
bool cricket::FakePortAllocatorSession::CandidatesAllocationDone() const
```

AST · строки 154–154

```
154 Возвращает allocation_done_
```

<a id="sym-2017541"></a>

## cricket::FakePortAllocatorSession::port_config_count

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 156 · function

```
int cricket::FakePortAllocatorSession::port_config_count()
```

AST · строки 156–156

```
156 Возвращает port_config_count_
```

<a id="sym-2017542"></a>

## cricket::FakePortAllocatorSession::stun_servers

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 158 · function

```
const ServerAddresses & cricket::FakePortAllocatorSession::stun_servers() const
```

Границы Ctags · строки 158–158

```
158 Возвращает stun_servers_
```

<a id="sym-2017543"></a>

## cricket::FakePortAllocatorSession::turn_servers

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 160 · function

```
const std::vector<RelayServerConfig> & cricket::FakePortAllocatorSession::turn_servers() const
```

Границы Ctags · строки 160–162

```
161 Возвращает turn_servers_
```

<a id="sym-2017544"></a>

## cricket::FakePortAllocatorSession::candidate_filter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 164 · function

```
uint32_t cricket::FakePortAllocatorSession::candidate_filter() const
```

AST · строки 164–164

```
164 Возвращает candidate_filter_
```

<a id="sym-2017545"></a>

## cricket::FakePortAllocatorSession::transport_info_update_count

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 166 · function

```
int cricket::FakePortAllocatorSession::transport_info_update_count() const
```

AST · строки 166–168

```
167 Возвращает transport_info_update_count_
```

<a id="sym-2017546"></a>

## cricket::FakePortAllocatorSession::UpdateIceParametersInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 171 · function

```
void cricket::FakePortAllocatorSession::UpdateIceParametersInternal()
```

AST · строки 171–175

```
174 Операция — ++transport_info_update_count_
```

<a id="sym-2017547"></a>

## cricket::FakePortAllocatorSession::AddPort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 178 · function

```
void cricket::FakePortAllocatorSession::AddPort(cricket::Port * port)
```

AST · строки 178–187

```
179 Вызывает port->set_component(component())
180 Вызывает port->set_generation(generation())
181 Вызывает port->SignalPortComplete.connect(this, &FakePortAllocatorSession::OnPortComplete)
183 Вызывает port->PrepareAddress()
184 Вызывает ready_ports_.push_back(port)
185 Вызывает SignalPortReady(this, port)
186 Вызывает port->KeepAliveUntilPruned()
```

<a id="sym-2017548"></a>

## cricket::FakePortAllocatorSession::OnPortComplete

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 188 · function

```
void cricket::FakePortAllocatorSession::OnPortComplete(cricket::Port * port)
```

AST · строки 188–195

```
189 Объявляет — const std::vector<Candidate>& candidates = port->Candidates();
190 Вызывает candidates_.insert(candidates_.end(), candidates.begin(), candidates.end())
191 Вызывает SignalCandidatesReady(this, candidates)
193 Записывает в allocation_done_ значение true
194 Вызывает SignalCandidatesAllocationDone(this)
```

<a id="sym-2017549"></a>

## cricket::FakePortAllocatorSession::OnPortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 196 · function

```
void cricket::FakePortAllocatorSession::OnPortDestroyed(cricket::PortInterface * port)
```

Передаёт управление port_.release без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 196–199

```
198 Вызывает port_.release()
```

<a id="sym-2017550"></a>

## cricket::FakePortAllocator::FakePortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 221 · function

```
cricket::FakePortAllocator::FakePortAllocator(rtc::Thread * network_thread,rtc::PacketSocketFactory * factory)
```

AST · строки 221–223

```
223 Инициализирует — : FakePortAllocator(network_thread, factory, nullptr)
223 Пустое тело функции.
```

<a id="sym-2017551"></a>

## cricket::FakePortAllocator::FakePortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 225 · function

```
cricket::FakePortAllocator::FakePortAllocator(rtc::Thread * network_thread,std::unique_ptr<rtc::PacketSocketFactory> factory)
```

AST · строки 225–227

```
227 Инициализирует — : FakePortAllocator(network_thread, nullptr, std::move(factory))
227 Пустое тело функции.
```

<a id="sym-2017552"></a>

## cricket::FakePortAllocator::SetNetworkIgnoreMask

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 229 · function

```
void cricket::FakePortAllocator::SetNetworkIgnoreMask(int network_ignore_mask)
```

AST · строки 229–229

```
229 Пустое тело функции.
```

<a id="sym-2017553"></a>

## cricket::FakePortAllocator::CreateSessionInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 231 · function

```
cricket::PortAllocatorSession * cricket::FakePortAllocator::CreateSessionInternal(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

AST · строки 231–239

```
236 Возвращает new FakePortAllocatorSession( this, network_thread_, factory_.get(), std::string(content_name), component, std::string(ice_ufrag), std::string(ice_pwd), field_trials_)
```

<a id="sym-2017554"></a>

## cricket::FakePortAllocator::initialized

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 241 · function

```
bool cricket::FakePortAllocator::initialized() const
```

AST · строки 241–241

```
241 Возвращает initialized_
```

<a id="sym-2017555"></a>

## cricket::FakePortAllocator::MdnsObfuscationEnabled

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 244 · function

```
bool cricket::FakePortAllocator::MdnsObfuscationEnabled() const
```

AST · строки 244–246

```
245 Возвращает mdns_obfuscation_enabled_
```

<a id="sym-2017556"></a>

## cricket::FakePortAllocator::SetMdnsObfuscationEnabledForTesting

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 247 · function

```
void cricket::FakePortAllocator::SetMdnsObfuscationEnabledForTesting(bool enabled)
```

Выполняет присваивание mdns_obfuscation_enabled_ из enabled. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 247–249

```
248 Записывает в mdns_obfuscation_enabled_ значение enabled
```

<a id="sym-2017557"></a>

## cricket::FakePortAllocator::FakePortAllocator

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 252 · function

```
cricket::FakePortAllocator::FakePortAllocator(rtc::Thread * network_thread,rtc::PacketSocketFactory * factory,std::unique_ptr<rtc::PacketSocketFactory> owned_factory)
```

AST · строки 252–263

```
255 Инициализирует — : network_thread_(network_thread), factory_(std::move(owned_factory), factory)
257 Если (network_thread_ == nullptr)
258   Записывает в network_thread_ значение rtc::Thread::Current()
259   Вызывает Initialize()
260   Завершает вызов без значения
262 Вызывает SendTask(network_thread_, [this] { Initialize(); })
```

<a id="sym-2017558"></a>

## cricket::FakePortAllocator::FakePortAllocator::__anonbf69c7610202

Source/ThirdParty/WebRTC/5414/Include/p2p/base/fake_port_allocator.h, строка 262 · function

```
cricket::FakePortAllocator::FakePortAllocator::__anonbf69c7610202
```

Лямбда AST · строки 262–262

```
262 Захват лямбды — [this]
262 Вызывает Initialize()
```

<a id="sym-2017559"></a>

## cricket::IceAgentInterface::~IceAgentInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 25 · prototype

```
cricket::IceAgentInterface::~IceAgentInterface()
```

Явное объявление · строки 25–25

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017560"></a>

## cricket::IceAgentInterface::GetLastPingSentMs

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 32 · prototype

```
int64_t cricket::IceAgentInterface::GetLastPingSentMs() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017561"></a>

## cricket::IceAgentInterface::GetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 35 · prototype

```
IceRole cricket::IceAgentInterface::GetIceRole() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017562"></a>

## cricket::IceAgentInterface::OnStartedPinging

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 38 · prototype

```
void cricket::IceAgentInterface::OnStartedPinging()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017563"></a>

## cricket::IceAgentInterface::UpdateConnectionStates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 41 · prototype

```
void cricket::IceAgentInterface::UpdateConnectionStates()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017564"></a>

## cricket::IceAgentInterface::UpdateState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 48 · prototype

```
void cricket::IceAgentInterface::UpdateState()
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017565"></a>

## cricket::IceAgentInterface::ForgetLearnedStateForConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 62 · prototype

```
void cricket::IceAgentInterface::ForgetLearnedStateForConnections(rtc::ArrayView<const Connection * const> connections)
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017566"></a>

## cricket::IceAgentInterface::SendPingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 66 · prototype

```
void cricket::IceAgentInterface::SendPingRequest(const Connection * connection)
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017567"></a>

## cricket::IceAgentInterface::SwitchSelectedConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 69 · prototype

```
void cricket::IceAgentInterface::SwitchSelectedConnection(const Connection * new_connection,IceSwitchReason reason)
```

Явное объявление · строки 69–69

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017568"></a>

## cricket::IceAgentInterface::PruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_agent_interface.h, строка 74 · prototype

```
bool cricket::IceAgentInterface::PruneConnections(rtc::ArrayView<const Connection * const> connections)
```

Явное объявление · строки 74–74

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017569"></a>

## cricket::IceControllerFactoryInterface::~IceControllerFactoryInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_factory_interface.h, строка 33 · prototype

```
cricket::IceControllerFactoryInterface::~IceControllerFactoryInterface()
```

Явное объявление · строки 33–33

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017570"></a>

## cricket::IceControllerFactoryInterface::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_factory_interface.h, строка 34 · prototype

```
std::unique_ptr<IceControllerInterface> cricket::IceControllerFactoryInterface::Create(const IceControllerFactoryArgs & args)
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017571"></a>

## cricket::IceRecheckEvent::IceRecheckEvent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 28 · function

```
cricket::IceRecheckEvent::IceRecheckEvent(IceSwitchReason _reason,int _recheck_delay_ms)
```

AST · строки 28–29

```
29 Инициализирует — : reason(_reason), recheck_delay_ms(_recheck_delay_ms)
29 Пустое тело функции.
```

<a id="sym-2017572"></a>

## cricket::IceRecheckEvent::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 31 · prototype

```
std::string cricket::IceRecheckEvent::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017573"></a>

## cricket::IceControllerInterface::PingResult::PingResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 76 · function

```
cricket::IceControllerInterface::PingResult::PingResult(const Connection * conn,int _recheck_delay_ms)
```

AST · строки 76–79

```
77 Инициализирует — : connection(conn ? absl::optional<const Connection*>(conn) : absl::nullopt), recheck_delay_ms(_recheck_delay_ms)
79 Пустое тело функции.
```

<a id="sym-2017574"></a>

## cricket::IceControllerInterface::~IceControllerInterface

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 94 · prototype

```
cricket::IceControllerInterface::~IceControllerInterface()
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017575"></a>

## cricket::IceControllerInterface::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 97 · prototype

```
void cricket::IceControllerInterface::SetIceConfig(const IceConfig & config)
```

Явное объявление · строки 97–97

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017576"></a>

## cricket::IceControllerInterface::SetSelectedConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 98 · prototype

```
void cricket::IceControllerInterface::SetSelectedConnection(const Connection * selected_connection)
```

Явное объявление · строки 98–98

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017577"></a>

## cricket::IceControllerInterface::AddConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 99 · prototype

```
void cricket::IceControllerInterface::AddConnection(const Connection * connection)
```

Явное объявление · строки 99–99

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017578"></a>

## cricket::IceControllerInterface::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 100 · prototype

```
void cricket::IceControllerInterface::OnConnectionDestroyed(const Connection * connection)
```

Явное объявление · строки 100–100

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017579"></a>

## cricket::IceControllerInterface::connections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 103 · prototype

```
rtc::ArrayView<const Connection * > cricket::IceControllerInterface::connections() const
```

Явное объявление · строки 103–103

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017580"></a>

## cricket::IceControllerInterface::HasPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 108 · prototype

```
bool cricket::IceControllerInterface::HasPingableConnection() const
```

Явное объявление · строки 108–108

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017581"></a>

## cricket::IceControllerInterface::SelectConnectionToPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 111 · prototype

```
PingResult cricket::IceControllerInterface::SelectConnectionToPing(int64_t last_ping_sent_ms)
```

Явное объявление · строки 111–111

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017582"></a>

## cricket::IceControllerInterface::GetUseCandidateAttr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 114 · prototype

```
bool cricket::IceControllerInterface::GetUseCandidateAttr(const Connection * conn,NominationMode mode,IceMode remote_ice_mode) const
```

Явное объявление · строки 114–114

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017583"></a>

## cricket::IceControllerInterface::FindNextPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 120 · prototype

```
const Connection * cricket::IceControllerInterface::FindNextPingableConnection()
```

Явное объявление · строки 120–120

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017584"></a>

## cricket::IceControllerInterface::MarkConnectionPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 121 · prototype

```
void cricket::IceControllerInterface::MarkConnectionPinged(const Connection * con)
```

Явное объявление · строки 121–121

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017585"></a>

## cricket::IceControllerInterface::ShouldSwitchConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 126 · prototype

```
SwitchResult cricket::IceControllerInterface::ShouldSwitchConnection(IceSwitchReason reason,const Connection * connection)
```

Явное объявление · строки 126–126

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017586"></a>

## cricket::IceControllerInterface::SortAndSwitchConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 130 · prototype

```
SwitchResult cricket::IceControllerInterface::SortAndSwitchConnection(IceSwitchReason reason)
```

Явное объявление · строки 130–130

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017587"></a>

## cricket::IceControllerInterface::PruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_controller_interface.h, строка 133 · prototype

```
std::vector<const Connection * > cricket::IceControllerInterface::PruneConnections()
```

Явное объявление · строки 133–133

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017588"></a>

## cricket::IceCredentialsIterator::IceCredentialsIterator

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_credentials_iterator.h, строка 22 · prototype

```
cricket::IceCredentialsIterator::IceCredentialsIterator(const std::vector<IceParameters> &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017589"></a>

## cricket::IceCredentialsIterator::~IceCredentialsIterator

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_credentials_iterator.h, строка 23 · prototype

```
cricket::IceCredentialsIterator::~IceCredentialsIterator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017590"></a>

## cricket::IceCredentialsIterator::GetIceCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_credentials_iterator.h, строка 27 · prototype

```
IceParameters cricket::IceCredentialsIterator::GetIceCredentials()
```

Комментарий исходника

```
Get next pooled ice credentials.
Returns a new random credential if the pool is empty.
```

<a id="sym-2017591"></a>

## cricket::IceCredentialsIterator::CreateRandomIceCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_credentials_iterator.h, строка 29 · prototype

```
IceParameters cricket::IceCredentialsIterator::CreateRandomIceCredentials()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017592"></a>

## cricket::IceSwitchReasonToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_switch_reason.h, строка 34 · prototype

```
std::string cricket::IceSwitchReasonToString(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017593"></a>

## cricket::VerifyCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 96 · prototype

```
webrtc::RTCError cricket::VerifyCandidate(const Candidate & cand)
```

Комментарий исходника

```
Utility method that checks if various required Candidate fields are filled in
and contain valid values. If conditions are not met, an RTCError with the
appropriated error number and description is returned. If the configuration
is valid RTCError::OK() is returned.
```

<a id="sym-2017594"></a>

## cricket::VerifyCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 101 · prototype

```
webrtc::RTCError cricket::VerifyCandidates(const Candidates & candidates)
```

Комментарий исходника

```
Runs through a list of cricket::Candidate instances and calls VerifyCandidate
for each one, stopping on the first error encounted and returning that error
value if so. On success returns RTCError::OK().
```

<a id="sym-2017595"></a>

## cricket::IceConfig::gather_continually

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 115 · function

```
bool cricket::IceConfig::gather_continually() const
```

Результат определяет оператор == для левого операнда continual_gathering_policy и правого операнда GATHER_CONTINUALLY.

AST · строки 115–117

```
116 Возвращает continual_gathering_policy == GATHER_CONTINUALLY
```

<a id="sym-2017596"></a>

## cricket::IceConfig::IceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 194 · prototype

```
cricket::IceConfig::IceConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017597"></a>

## cricket::IceConfig::IceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 195 · prototype

```
cricket::IceConfig::IceConfig(int receiving_timeout_ms,int backup_connection_ping_interval,ContinualGatheringPolicy gathering_policy,bool prioritize_most_likely_candidate_pairs,int stable_writable_connection_ping_interval_ms,bool presume_writable_when_fully_relayed,int regather_on_failed_networks_interval_ms,int receiving_switching_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017598"></a>

## cricket::IceConfig::~IceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 203 · prototype

```
cricket::IceConfig::~IceConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017599"></a>

## cricket::IceConfig::receiving_timeout_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 208 · prototype

```
int cricket::IceConfig::receiving_timeout_or_default() const
```

Комментарий исходника

```
Helper getters for parameters with implementation-specific default value.
By convention, parameters with default value are represented by
absl::optional and setting a parameter to null restores its default value.
```

<a id="sym-2017600"></a>

## cricket::IceConfig::backup_connection_ping_interval_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 209 · prototype

```
int cricket::IceConfig::backup_connection_ping_interval_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017601"></a>

## cricket::IceConfig::stable_writable_connection_ping_interval_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 210 · prototype

```
int cricket::IceConfig::stable_writable_connection_ping_interval_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017602"></a>

## cricket::IceConfig::regather_on_failed_networks_interval_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 211 · prototype

```
int cricket::IceConfig::regather_on_failed_networks_interval_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017603"></a>

## cricket::IceConfig::receiving_switching_delay_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 212 · prototype

```
int cricket::IceConfig::receiving_switching_delay_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017604"></a>

## cricket::IceConfig::ice_check_interval_strong_connectivity_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 213 · prototype

```
int cricket::IceConfig::ice_check_interval_strong_connectivity_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017605"></a>

## cricket::IceConfig::ice_check_interval_weak_connectivity_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 214 · prototype

```
int cricket::IceConfig::ice_check_interval_weak_connectivity_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017606"></a>

## cricket::IceConfig::ice_check_min_interval_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 215 · prototype

```
int cricket::IceConfig::ice_check_min_interval_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017607"></a>

## cricket::IceConfig::ice_unwritable_timeout_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 216 · prototype

```
int cricket::IceConfig::ice_unwritable_timeout_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017608"></a>

## cricket::IceConfig::ice_unwritable_min_checks_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 217 · prototype

```
int cricket::IceConfig::ice_unwritable_min_checks_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017609"></a>

## cricket::IceConfig::ice_inactive_timeout_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 218 · prototype

```
int cricket::IceConfig::ice_inactive_timeout_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017610"></a>

## cricket::IceConfig::stun_keepalive_interval_or_default

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 219 · prototype

```
int cricket::IceConfig::stun_keepalive_interval_or_default() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017611"></a>

## cricket::IceTransportInternal::IceTransportInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 243 · prototype

```
cricket::IceTransportInternal::IceTransportInternal()
```

Вхождение вызова · строки 243–243

```
243 В теле другой функции вызывается IceTransportInternal(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2017612"></a>

## cricket::IceTransportInternal::GetState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 248 · prototype

```
IceTransportState cricket::IceTransportInternal::GetState() const
```

Явное объявление · строки 248–248

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017613"></a>

## cricket::IceTransportInternal::GetIceTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 249 · prototype

```
webrtc::IceTransportState cricket::IceTransportInternal::GetIceTransportState() const
```

Явное объявление · строки 249–249

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017614"></a>

## cricket::IceTransportInternal::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 251 · prototype

```
int cricket::IceTransportInternal::component() const
```

Явное объявление · строки 251–251

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017615"></a>

## cricket::IceTransportInternal::GetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 253 · prototype

```
IceRole cricket::IceTransportInternal::GetIceRole() const
```

Явное объявление · строки 253–253

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017616"></a>

## cricket::IceTransportInternal::SetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 255 · prototype

```
void cricket::IceTransportInternal::SetIceRole(IceRole role)
```

Явное объявление · строки 255–255

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017617"></a>

## cricket::IceTransportInternal::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 257 · prototype

```
void cricket::IceTransportInternal::SetIceTiebreaker(uint64_t tiebreaker)
```

Явное объявление · строки 257–257

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017618"></a>

## cricket::IceTransportInternal::SetIceProtocolType

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 261 · function

```
void cricket::IceTransportInternal::SetIceProtocolType(IceProtocolType type)
```

AST · строки 261–261

```
261 Пустое тело функции.
```

<a id="sym-2017619"></a>

## cricket::IceTransportInternal::SetIceCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 263 · prototype

```
void cricket::IceTransportInternal::SetIceCredentials(absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017620"></a>

## cricket::IceTransportInternal::SetRemoteIceCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 266 · prototype

```
void cricket::IceTransportInternal::SetRemoteIceCredentials(absl::string_view ice_ufrag,absl::string_view ice_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017621"></a>

## cricket::IceTransportInternal::SetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 271 · prototype

```
void cricket::IceTransportInternal::SetIceParameters(const IceParameters & ice_params)
```

Явное объявление · строки 271–271

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017622"></a>

## cricket::IceTransportInternal::SetRemoteIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 273 · prototype

```
void cricket::IceTransportInternal::SetRemoteIceParameters(const IceParameters & ice_params)
```

Явное объявление · строки 273–273

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017623"></a>

## cricket::IceTransportInternal::SetRemoteIceMode

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 275 · prototype

```
void cricket::IceTransportInternal::SetRemoteIceMode(IceMode mode)
```

Явное объявление · строки 275–275

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017624"></a>

## cricket::IceTransportInternal::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 277 · prototype

```
void cricket::IceTransportInternal::SetIceConfig(const IceConfig & config)
```

Явное объявление · строки 277–277

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017625"></a>

## cricket::IceTransportInternal::MaybeStartGathering

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 281 · prototype

```
void cricket::IceTransportInternal::MaybeStartGathering()
```

Явное объявление · строки 281–281

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017626"></a>

## cricket::IceTransportInternal::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 283 · prototype

```
void cricket::IceTransportInternal::AddRemoteCandidate(const Candidate & candidate)
```

Явное объявление · строки 283–283

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017627"></a>

## cricket::IceTransportInternal::RemoveRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 285 · prototype

```
void cricket::IceTransportInternal::RemoveRemoteCandidate(const Candidate & candidate)
```

Явное объявление · строки 285–285

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017628"></a>

## cricket::IceTransportInternal::RemoveAllRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 287 · prototype

```
void cricket::IceTransportInternal::RemoveAllRemoteCandidates()
```

Явное объявление · строки 287–287

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017629"></a>

## cricket::IceTransportInternal::gathering_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 289 · prototype

```
IceGatheringState cricket::IceTransportInternal::gathering_state() const
```

Явное объявление · строки 289–289

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017630"></a>

## cricket::IceTransportInternal::GetStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 292 · prototype

```
bool cricket::IceTransportInternal::GetStats(IceTransportStats * ice_transport_stats)
```

Явное объявление · строки 292–292

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017631"></a>

## cricket::IceTransportInternal::GetRttEstimate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 296 · prototype

```
absl::optional<int> cricket::IceTransportInternal::GetRttEstimate()
```

Явное объявление · строки 296–296

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017632"></a>

## cricket::IceTransportInternal::selected_connection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 299 · prototype

```
const Connection * cricket::IceTransportInternal::selected_connection() const
```

Явное объявление · строки 299–299

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017633"></a>

## cricket::IceTransportInternal::GetSelectedCandidatePair

Source/ThirdParty/WebRTC/5414/Include/p2p/base/ice_transport_internal.h, строка 303 · prototype

```
absl::optional<const CandidatePair> cricket::IceTransportInternal::GetSelectedCandidatePair() const
```

Явное объявление · строки 303–303

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017634"></a>

## cricket::MockActiveIceController::MockActiveIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_active_ice_controller.h, строка 24 · function

```
cricket::MockActiveIceController::MockActiveIceController(const cricket::ActiveIceControllerFactoryArgs & args)
```

AST · строки 24–25

```
25 Пустое тело функции.
```

<a id="sym-2017635"></a>

## cricket::MockActiveIceController::~MockActiveIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_active_ice_controller.h, строка 26 · prototype

```
cricket::MockActiveIceController::~MockActiveIceController()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017636"></a>

## cricket::MockActiveIceControllerFactory::~MockActiveIceControllerFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_active_ice_controller.h, строка 76 · prototype

```
cricket::MockActiveIceControllerFactory::~MockActiveIceControllerFactory()
```

Явное объявление · строки 76–76

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017637"></a>

## cricket::MockActiveIceControllerFactory::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_active_ice_controller.h, строка 78 · function

```
std::unique_ptr<cricket::ActiveIceControllerInterface> cricket::MockActiveIceControllerFactory::Create(const cricket::ActiveIceControllerFactoryArgs & args)
```

AST · строки 78–82

```
80 Вызывает RecordActiveIceControllerCreated()
81 Возвращает std::make_unique<MockActiveIceController>(args)
```

<a id="sym-2017638"></a>

## rtc::MockAsyncResolver::MockAsyncResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_async_resolver.h, строка 25 · function

```
rtc::MockAsyncResolver::MockAsyncResolver()
```

AST · строки 25–29

```
26 Вызывает ON_CALL(*this, Start(_)).WillByDefault(InvokeWithoutArgs([this] { SignalDone(this); }))
```

<a id="sym-2017639"></a>

## rtc::MockAsyncResolver::MockAsyncResolver::__anoncf98999e0102

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_async_resolver.h, строка 26 · function

```
rtc::MockAsyncResolver::MockAsyncResolver::__anoncf98999e0102
```

Лямбда AST · строки 26–28

```
26 Захват лямбды — [this]
27 Вызывает SignalDone(this)
```

<a id="sym-2017640"></a>

## rtc::MockAsyncResolver::~MockAsyncResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_async_resolver.h, строка 30 · prototype

```
rtc::MockAsyncResolver::~MockAsyncResolver()
```

Явное объявление · строки 30–30

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017641"></a>

## rtc::MockDnsResolvingPacketSocketFactory::MockDnsResolvingPacketSocketFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_dns_resolving_packet_socket_factory.h, строка 29 · function

```
rtc::MockDnsResolvingPacketSocketFactory::MockDnsResolvingPacketSocketFactory(SocketFactory * socket_factory)
```

AST · строки 29–30

```
30 Инициализирует — : BasicPacketSocketFactory(socket_factory)
30 Пустое тело функции.
```

<a id="sym-2017642"></a>

## rtc::MockDnsResolvingPacketSocketFactory::CreateAsyncDnsResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_dns_resolving_packet_socket_factory.h, строка 32 · function

```
std::unique_ptr<webrtc::AsyncDnsResolverInterface> rtc::MockDnsResolvingPacketSocketFactory::CreateAsyncDnsResolver()
```

AST · строки 32–40

```
34 Объявляет — std::unique_ptr<webrtc::MockAsyncDnsResolver> resolver = std::make_unique<webrtc::MockAsyncDnsResolver>();
36 Если (expectations_)
37   Вызывает expectations_(resolver.get(), &resolver_result_)
39 Возвращает resolver
```

<a id="sym-2017643"></a>

## rtc::MockDnsResolvingPacketSocketFactory::SetExpectations

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_dns_resolving_packet_socket_factory.h, строка 42 · function

```
void rtc::MockDnsResolvingPacketSocketFactory::SetExpectations(Expectations expectations)
```

Выполняет присваивание expectations_ из expectations. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 42–44

```
43 Записывает в expectations_ значение expectations
```

<a id="sym-2017644"></a>

## cricket::MockIceAgent::~MockIceAgent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_agent.h, строка 26 · prototype

```
cricket::MockIceAgent::~MockIceAgent()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017645"></a>

## cricket::MockIceController::MockIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_controller.h, строка 25 · function

```
cricket::MockIceController::MockIceController(const cricket::IceControllerFactoryArgs & args)
```

AST · строки 25–25

```
25 Пустое тело функции.
```

<a id="sym-2017646"></a>

## cricket::MockIceController::~MockIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_controller.h, строка 26 · prototype

```
cricket::MockIceController::~MockIceController()
```

Явное объявление · строки 26–26

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017647"></a>

## cricket::MockIceControllerFactory::~MockIceControllerFactory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_controller.h, строка 77 · prototype

```
cricket::MockIceControllerFactory::~MockIceControllerFactory()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017648"></a>

## cricket::MockIceControllerFactory::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_controller.h, строка 79 · function

```
std::unique_ptr<cricket::IceControllerInterface> cricket::MockIceControllerFactory::Create(const cricket::IceControllerFactoryArgs & args)
```

AST · строки 79–83

```
81 Вызывает RecordIceControllerCreated()
82 Возвращает std::make_unique<MockIceController>(args)
```

<a id="sym-2017649"></a>

## cricket::MockIceTransport::MockIceTransport

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 30 · function

```
cricket::MockIceTransport::MockIceTransport()
```

AST · строки 30–33

```
31 Вызывает SignalReadyToSend(this)
32 Вызывает SignalWritableState(this)
```

<a id="sym-2017650"></a>

## cricket::MockIceTransport::GetState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 50 · function

```
IceTransportState cricket::MockIceTransport::GetState() const
```

AST · строки 50–52

```
51 Возвращает IceTransportState::STATE_INIT
```

<a id="sym-2017651"></a>

## cricket::MockIceTransport::GetIceTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 53 · function

```
webrtc::IceTransportState cricket::MockIceTransport::GetIceTransportState() const
```

AST · строки 53–55

```
54 Возвращает webrtc::IceTransportState::kNew
```

<a id="sym-2017652"></a>

## cricket::MockIceTransport::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 57 · function

```
const std::string & cricket::MockIceTransport::transport_name() const
```

Границы Ctags · строки 57–57

```
57 Возвращает transport_name_
```

<a id="sym-2017653"></a>

## cricket::MockIceTransport::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 58 · function

```
int cricket::MockIceTransport::component() const
```

AST · строки 58–58

```
58 Возвращает 0
```

<a id="sym-2017654"></a>

## cricket::MockIceTransport::SetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 59 · function

```
void cricket::MockIceTransport::SetIceRole(IceRole role)
```

AST · строки 59–59

```
59 Пустое тело функции.
```

<a id="sym-2017655"></a>

## cricket::MockIceTransport::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 60 · function

```
void cricket::MockIceTransport::SetIceTiebreaker(uint64_t tiebreaker)
```

AST · строки 60–60

```
60 Пустое тело функции.
```

<a id="sym-2017656"></a>

## cricket::MockIceTransport::SetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 63 · function

```
void cricket::MockIceTransport::SetIceParameters(const IceParameters & ice_params)
```

AST · строки 63–63

```
63 Пустое тело функции.
```

<a id="sym-2017657"></a>

## cricket::MockIceTransport::SetRemoteIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 64 · function

```
void cricket::MockIceTransport::SetRemoteIceParameters(const IceParameters & ice_params)
```

AST · строки 64–64

```
64 Пустое тело функции.
```

<a id="sym-2017658"></a>

## cricket::MockIceTransport::SetRemoteIceMode

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 65 · function

```
void cricket::MockIceTransport::SetRemoteIceMode(IceMode mode)
```

AST · строки 65–65

```
65 Пустое тело функции.
```

<a id="sym-2017659"></a>

## cricket::MockIceTransport::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 66 · function

```
void cricket::MockIceTransport::SetIceConfig(const IceConfig & config)
```

AST · строки 66–66

```
66 Пустое тело функции.
```

<a id="sym-2017660"></a>

## cricket::MockIceTransport::GetRttEstimate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 67 · function

```
absl::optional<int> cricket::MockIceTransport::GetRttEstimate()
```

AST · строки 67–67

```
67 Возвращает absl::nullopt
```

<a id="sym-2017661"></a>

## cricket::MockIceTransport::selected_connection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 68 · function

```
const Connection * cricket::MockIceTransport::selected_connection() const
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 68–68

```
68 Возвращает nullptr
```

<a id="sym-2017662"></a>

## cricket::MockIceTransport::GetSelectedCandidatePair

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 69 · function

```
absl::optional<const CandidatePair> cricket::MockIceTransport::GetSelectedCandidatePair() const
```

AST · строки 69–72

```
71 Возвращает absl::nullopt
```

<a id="sym-2017663"></a>

## cricket::MockIceTransport::MaybeStartGathering

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 73 · function

```
void cricket::MockIceTransport::MaybeStartGathering()
```

AST · строки 73–73

```
73 Пустое тело функции.
```

<a id="sym-2017664"></a>

## cricket::MockIceTransport::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 74 · function

```
void cricket::MockIceTransport::AddRemoteCandidate(const Candidate & candidate)
```

AST · строки 74–74

```
74 Пустое тело функции.
```

<a id="sym-2017665"></a>

## cricket::MockIceTransport::RemoveRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 75 · function

```
void cricket::MockIceTransport::RemoveRemoteCandidate(const Candidate & candidate)
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-2017666"></a>

## cricket::MockIceTransport::RemoveAllRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 76 · function

```
void cricket::MockIceTransport::RemoveAllRemoteCandidates()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-2017667"></a>

## cricket::MockIceTransport::gathering_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 77 · function

```
IceGatheringState cricket::MockIceTransport::gathering_state() const
```

AST · строки 77–79

```
78 Возвращает IceGatheringState::kIceGatheringComplete
```

<a id="sym-2017668"></a>

## cricket::MockIceTransport::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 81 · function

```
bool cricket::MockIceTransport::receiving() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 81–81

```
81 Возвращает true
```

<a id="sym-2017669"></a>

## cricket::MockIceTransport::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/mock_ice_transport.h, строка 82 · function

```
bool cricket::MockIceTransport::writable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 82–82

```
82 Возвращает true
```

<a id="sym-2017670"></a>

## cricket::IceCredentialsChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 90 · prototype

```
bool cricket::IceCredentialsChanged(absl::string_view old_ufrag,absl::string_view old_pwd,absl::string_view new_ufrag,absl::string_view new_pwd)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017671"></a>

## cricket::RemoteCandidate::RemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 98 · function

```
cricket::RemoteCandidate::RemoteCandidate(const Candidate & c,PortInterface * origin_port)
```

AST · строки 98–99

```
99 Инициализирует — : Candidate(c), origin_port_(origin_port)
99 Пустое тело функции.
```

<a id="sym-2017672"></a>

## cricket::RemoteCandidate::origin_port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 101 · function

```
PortInterface * cricket::RemoteCandidate::origin_port()
```

AST · строки 101–101

```
101 Возвращает origin_port_
```

<a id="sym-2017673"></a>

## cricket::P2PTransportChannel::Create

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 112 · prototype

```
std::unique_ptr<P2PTransportChannel> cricket::P2PTransportChannel::Create(absl::string_view transport_name,int component,webrtc::IceTransportInit init)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017674"></a>

## cricket::P2PTransportChannel::P2PTransportChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 119 · prototype

```
cricket::P2PTransportChannel::P2PTransportChannel(absl::string_view transport_name,int component,PortAllocator * allocator,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Комментарий исходника

```
For testing only.
TODO(zstein): Remove once AsyncDnsResolverFactory is required.
```

<a id="sym-2017675"></a>

## cricket::P2PTransportChannel::P2PTransportChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 126 · prototype

```
cricket::P2PTransportChannel::P2PTransportChannel(const P2PTransportChannel &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2017676"></a>

## cricket::P2PTransportChannel::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 127 · prototype

```
P2PTransportChannel & cricket::P2PTransportChannel::operator =(const P2PTransportChannel &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2017677"></a>

## cricket::P2PTransportChannel::GetState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 130 · prototype

```
IceTransportState cricket::P2PTransportChannel::GetState() const
```

Комментарий исходника

```
From TransportChannelImpl:
```

<a id="sym-2017678"></a>

## cricket::P2PTransportChannel::GetIceTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 131 · prototype

```
webrtc::IceTransportState cricket::P2PTransportChannel::GetIceTransportState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017679"></a>

## cricket::P2PTransportChannel::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 133 · prototype

```
const std::string & cricket::P2PTransportChannel::transport_name() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017680"></a>

## cricket::P2PTransportChannel::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 134 · prototype

```
int cricket::P2PTransportChannel::component() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017681"></a>

## cricket::P2PTransportChannel::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 135 · prototype

```
bool cricket::P2PTransportChannel::writable() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017682"></a>

## cricket::P2PTransportChannel::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 136 · prototype

```
bool cricket::P2PTransportChannel::receiving() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017683"></a>

## cricket::P2PTransportChannel::SetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 137 · prototype

```
void cricket::P2PTransportChannel::SetIceRole(IceRole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017684"></a>

## cricket::P2PTransportChannel::GetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 138 · prototype

```
IceRole cricket::P2PTransportChannel::GetIceRole() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017685"></a>

## cricket::P2PTransportChannel::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 139 · prototype

```
void cricket::P2PTransportChannel::SetIceTiebreaker(uint64_t tiebreaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017686"></a>

## cricket::P2PTransportChannel::SetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 140 · prototype

```
void cricket::P2PTransportChannel::SetIceParameters(const IceParameters & ice_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017687"></a>

## cricket::P2PTransportChannel::SetRemoteIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 141 · prototype

```
void cricket::P2PTransportChannel::SetRemoteIceParameters(const IceParameters & ice_params)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017688"></a>

## cricket::P2PTransportChannel::SetRemoteIceMode

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 142 · prototype

```
void cricket::P2PTransportChannel::SetRemoteIceMode(IceMode mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017689"></a>

## cricket::P2PTransportChannel::Connect

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 145 · function

```
void cricket::P2PTransportChannel::Connect()
```

AST · строки 145–145

```
145 Пустое тело функции.
```

<a id="sym-2017690"></a>

## cricket::P2PTransportChannel::MaybeStartGathering

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 146 · prototype

```
void cricket::P2PTransportChannel::MaybeStartGathering()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017691"></a>

## cricket::P2PTransportChannel::gathering_state

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 147 · prototype

```
IceGatheringState cricket::P2PTransportChannel::gathering_state() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017692"></a>

## cricket::P2PTransportChannel::ResolveHostnameCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 148 · prototype

```
void cricket::P2PTransportChannel::ResolveHostnameCandidate(const Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017693"></a>

## cricket::P2PTransportChannel::AddRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 149 · prototype

```
void cricket::P2PTransportChannel::AddRemoteCandidate(const Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017694"></a>

## cricket::P2PTransportChannel::RemoveRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 150 · prototype

```
void cricket::P2PTransportChannel::RemoveRemoteCandidate(const Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017695"></a>

## cricket::P2PTransportChannel::RemoveAllRemoteCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 151 · prototype

```
void cricket::P2PTransportChannel::RemoveAllRemoteCandidates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017696"></a>

## cricket::P2PTransportChannel::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 157 · prototype

```
void cricket::P2PTransportChannel::SetIceConfig(const IceConfig & config)
```

Комментарий исходника

```
Sets the parameters in IceConfig. We do not set them blindly. Instead, we
only update the parameter if it is considered set in `config`. For example,
a negative value of receiving_timeout will be considered "not set" and we
will not use it to update the respective parameter in `config_`.
TODO(deadbeef): Use absl::optional instead of negative values.
```

<a id="sym-2017697"></a>

## cricket::P2PTransportChannel::config

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 158 · prototype

```
const IceConfig & cricket::P2PTransportChannel::config() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017698"></a>

## cricket::P2PTransportChannel::ValidateIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 159 · prototype

```
webrtc::RTCError cricket::P2PTransportChannel::ValidateIceConfig(const IceConfig & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017699"></a>

## cricket::P2PTransportChannel::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 162 · prototype

```
int cricket::P2PTransportChannel::SendPacket(const char * data,size_t len,const rtc::PacketOptions & options,int flags)
```

Комментарий исходника

```
From TransportChannel:
```

<a id="sym-2017700"></a>

## cricket::P2PTransportChannel::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 166 · prototype

```
int cricket::P2PTransportChannel::SetOption(rtc::Socket::Option opt,int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017701"></a>

## cricket::P2PTransportChannel::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 167 · prototype

```
bool cricket::P2PTransportChannel::GetOption(rtc::Socket::Option opt,int * value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017702"></a>

## cricket::P2PTransportChannel::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 168 · prototype

```
int cricket::P2PTransportChannel::GetError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017703"></a>

## cricket::P2PTransportChannel::GetStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 169 · prototype

```
bool cricket::P2PTransportChannel::GetStats(IceTransportStats * ice_transport_stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017704"></a>

## cricket::P2PTransportChannel::GetRttEstimate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 170 · prototype

```
absl::optional<int> cricket::P2PTransportChannel::GetRttEstimate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017705"></a>

## cricket::P2PTransportChannel::selected_connection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 171 · prototype

```
const Connection * cricket::P2PTransportChannel::selected_connection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017706"></a>

## cricket::P2PTransportChannel::GetSelectedCandidatePair

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 172 · prototype

```
absl::optional<const CandidatePair> cricket::P2PTransportChannel::GetSelectedCandidatePair() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017707"></a>

## cricket::P2PTransportChannel::OnStartedPinging

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 175 · prototype

```
void cricket::P2PTransportChannel::OnStartedPinging()
```

Комментарий исходника

```
From IceAgentInterface
```

<a id="sym-2017708"></a>

## cricket::P2PTransportChannel::GetLastPingSentMs

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 176 · prototype

```
int64_t cricket::P2PTransportChannel::GetLastPingSentMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017709"></a>

## cricket::P2PTransportChannel::UpdateConnectionStates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 177 · prototype

```
void cricket::P2PTransportChannel::UpdateConnectionStates()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017710"></a>

## cricket::P2PTransportChannel::UpdateState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 178 · prototype

```
void cricket::P2PTransportChannel::UpdateState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017711"></a>

## cricket::P2PTransportChannel::SendPingRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 179 · prototype

```
void cricket::P2PTransportChannel::SendPingRequest(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017712"></a>

## cricket::P2PTransportChannel::SwitchSelectedConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 180 · prototype

```
void cricket::P2PTransportChannel::SwitchSelectedConnection(const Connection * connection,IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017713"></a>

## cricket::P2PTransportChannel::ForgetLearnedStateForConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 182 · prototype

```
void cricket::P2PTransportChannel::ForgetLearnedStateForConnections(rtc::ArrayView<const Connection * const> connections)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017714"></a>

## cricket::P2PTransportChannel::PruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 184 · prototype

```
bool cricket::P2PTransportChannel::PruneConnections(rtc::ArrayView<const Connection * const> connections)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017715"></a>

## cricket::P2PTransportChannel::best_connection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 189 · function

```
const Connection * cricket::P2PTransportChannel::best_connection() const
```

AST · строки 189–192

```
190 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
191 Возвращает selected_connection_
```

<a id="sym-2017716"></a>

## cricket::P2PTransportChannel::set_incoming_only

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 194 · function

```
void cricket::P2PTransportChannel::set_incoming_only(bool value)
```

AST · строки 194–197

```
195 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
196 Записывает в incoming_only_ значение value
```

<a id="sym-2017717"></a>

## cricket::P2PTransportChannel::ports

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 201 · function

```
const std::vector<PortInterface * > & cricket::P2PTransportChannel::ports()
```

Границы Ctags · строки 201–204

```
202 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
203 Возвращает ports_
```

<a id="sym-2017718"></a>

## cricket::P2PTransportChannel::pruned_ports

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 205 · function

```
const std::vector<PortInterface * > & cricket::P2PTransportChannel::pruned_ports()
```

Границы Ctags · строки 205–208

```
206 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
207 Возвращает pruned_ports_
```

<a id="sym-2017719"></a>

## cricket::P2PTransportChannel::remote_ice_mode

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 210 · function

```
IceMode cricket::P2PTransportChannel::remote_ice_mode() const
```

AST · строки 210–213

```
211 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
212 Возвращает remote_ice_mode_
```

<a id="sym-2017720"></a>

## cricket::P2PTransportChannel::PruneAllPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 215 · prototype

```
void cricket::P2PTransportChannel::PruneAllPorts()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017721"></a>

## cricket::P2PTransportChannel::check_receiving_interval

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 216 · prototype

```
int cricket::P2PTransportChannel::check_receiving_interval() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017722"></a>

## cricket::P2PTransportChannel::network_route

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 217 · prototype

```
absl::optional<rtc::NetworkRoute> cricket::P2PTransportChannel::network_route() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017723"></a>

## cricket::P2PTransportChannel::RemoveConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 219 · prototype

```
void cricket::P2PTransportChannel::RemoveConnection(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017724"></a>

## cricket::P2PTransportChannel::DefaultDscpValue

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 222 · prototype

```
rtc::DiffServCodePoint cricket::P2PTransportChannel::DefaultDscpValue() const
```

Комментарий исходника

```
Helper method used only in unittest.
```

<a id="sym-2017725"></a>

## cricket::P2PTransportChannel::FindNextPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 225 · prototype

```
Connection * cricket::P2PTransportChannel::FindNextPingableConnection()
```

Комментарий исходника

```
Public for unit tests.
```

<a id="sym-2017726"></a>

## cricket::P2PTransportChannel::MarkConnectionPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 226 · prototype

```
void cricket::P2PTransportChannel::MarkConnectionPinged(Connection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017727"></a>

## cricket::P2PTransportChannel::connections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 229 · prototype

```
rtc::ArrayView<Connection * > cricket::P2PTransportChannel::connections() const
```

Комментарий исходника

```
Public for unit tests.
```

<a id="sym-2017728"></a>

## cricket::P2PTransportChannel::RemoveConnectionForTest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 230 · prototype

```
void cricket::P2PTransportChannel::RemoveConnectionForTest(Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017729"></a>

## cricket::P2PTransportChannel::allocator_session

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 233 · function

```
PortAllocatorSession * cricket::P2PTransportChannel::allocator_session() const
```

AST · строки 233–239

```
234 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
235 Если (allocator_sessions_.empty())
236   Возвращает nullptr
238 Возвращает allocator_sessions_.back().get()
```

<a id="sym-2017730"></a>

## cricket::P2PTransportChannel::remote_candidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 242 · function

```
const std::vector<RemoteCandidate> & cricket::P2PTransportChannel::remote_candidates() const
```

Границы Ctags · строки 242–245

```
243 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
244 Возвращает remote_candidates_
```

<a id="sym-2017731"></a>

## cricket::P2PTransportChannel::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 247 · function

```
std::string cricket::P2PTransportChannel::ToString() const
```

AST · строки 247–255

```
248 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
249 Объявляет — const std::string RECEIVING_ABBREV[2] = {"_", "R"};
250 Объявляет — const std::string WRITABLE_ABBREV[2] = {"_", "W"};
251 Объявляет — rtc::StringBuilder ss;
252 Операция — ss << "Channel[" << transport_name_ << "|" << component_ << "|" << RECEIVING_ABBREV[receiving_] << WRITABLE_ABBREV[writable_] << "]"
254 Возвращает ss.Release()
```

<a id="sym-2017732"></a>

## cricket::P2PTransportChannel::P2PTransportChannel

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 258 · prototype

```
cricket::P2PTransportChannel::P2PTransportChannel(absl::string_view transport_name,int component,PortAllocator * allocator,webrtc::AsyncDnsResolverFactoryInterface * async_dns_resolver_factory,std::unique_ptr<webrtc::AsyncDnsResolverFactoryInterface> owned_dns_resolver_factory,webrtc::RtcEventLog * event_log,IceControllerFactoryInterface * ice_controller_factory,ActiveIceControllerFactoryInterface * active_ice_controller_factory,const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017733"></a>

## cricket::P2PTransportChannel::IsGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 273 · function

```
bool cricket::P2PTransportChannel::IsGettingPorts()
```

AST · строки 273–276

```
274 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
275 Возвращает allocator_session()->IsGettingPorts()
```

<a id="sym-2017734"></a>

## cricket::P2PTransportChannel::ReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 279 · prototype

```
bool cricket::P2PTransportChannel::ReadyToSend(const Connection * connection) const
```

Комментарий исходника

```
Returns true if it's possible to send packets on `connection`.
```

<a id="sym-2017735"></a>

## cricket::P2PTransportChannel::PresumedWritable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 280 · prototype

```
bool cricket::P2PTransportChannel::PresumedWritable(const Connection * conn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017736"></a>

## cricket::P2PTransportChannel::RequestSortAndStateUpdate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 282 · prototype

```
void cricket::P2PTransportChannel::RequestSortAndStateUpdate(IceSwitchReason reason_to_sort)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017737"></a>

## cricket::P2PTransportChannel::MaybeStartPinging

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 286 · prototype

```
void cricket::P2PTransportChannel::MaybeStartPinging()
```

Комментарий исходника

```
Start pinging if we haven't already started, and we now have a connection
that's pingable.
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017738"></a>

## cricket::P2PTransportChannel::SendPingRequestInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 287 · prototype

```
void cricket::P2PTransportChannel::SendPingRequestInternal(Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017739"></a>

## cricket::P2PTransportChannel::SortConnectionsAndUpdateState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 290 · prototype

```
void cricket::P2PTransportChannel::SortConnectionsAndUpdateState(IceSwitchReason reason_to_sort)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017740"></a>

## cricket::P2PTransportChannel::ConfigureNetworkRoute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 291 · prototype

```
rtc::NetworkRoute cricket::P2PTransportChannel::ConfigureNetworkRoute(const Connection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017741"></a>

## cricket::P2PTransportChannel::SwitchSelectedConnectionInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 292 · prototype

```
void cricket::P2PTransportChannel::SwitchSelectedConnectionInternal(Connection * conn,IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017742"></a>

## cricket::P2PTransportChannel::UpdateTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 294 · prototype

```
void cricket::P2PTransportChannel::UpdateTransportState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017743"></a>

## cricket::P2PTransportChannel::HandleAllTimedOut

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 295 · prototype

```
void cricket::P2PTransportChannel::HandleAllTimedOut()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017744"></a>

## cricket::P2PTransportChannel::MaybeStopPortAllocatorSessions

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 296 · prototype

```
void cricket::P2PTransportChannel::MaybeStopPortAllocatorSessions()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017745"></a>

## cricket::P2PTransportChannel::OnSelectedConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 297 · prototype

```
void cricket::P2PTransportChannel::OnSelectedConnectionDestroyed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017746"></a>

## cricket::P2PTransportChannel::ComputeState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 303 · prototype

```
IceTransportState cricket::P2PTransportChannel::ComputeState() const
```

Комментарий исходника

```
ComputeIceTransportState computes the RTCIceTransportState as described in
https://w3c.github.io/webrtc-pc/#dom-rtcicetransportstate. ComputeState
computes the value we currently export as RTCIceTransportState.
TODO(bugs.webrtc.org/9308): Remove ComputeState once it's no longer used.
```

<a id="sym-2017747"></a>

## cricket::P2PTransportChannel::ComputeIceTransportState

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 304 · prototype

```
webrtc::IceTransportState cricket::P2PTransportChannel::ComputeIceTransportState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017748"></a>

## cricket::P2PTransportChannel::CreateConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 306 · prototype

```
bool cricket::P2PTransportChannel::CreateConnections(const Candidate & remote_candidate,PortInterface * origin_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017749"></a>

## cricket::P2PTransportChannel::CreateConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 308 · prototype

```
bool cricket::P2PTransportChannel::CreateConnection(PortInterface * port,const Candidate & remote_candidate,PortInterface * origin_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017750"></a>

## cricket::P2PTransportChannel::FindConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 311 · prototype

```
bool cricket::P2PTransportChannel::FindConnection(const Connection * connection) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017751"></a>

## cricket::P2PTransportChannel::GetRemoteCandidateGeneration

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 313 · prototype

```
uint32_t cricket::P2PTransportChannel::GetRemoteCandidateGeneration(const Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017752"></a>

## cricket::P2PTransportChannel::IsDuplicateRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 314 · prototype

```
bool cricket::P2PTransportChannel::IsDuplicateRemoteCandidate(const Candidate & candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017753"></a>

## cricket::P2PTransportChannel::RememberRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 315 · prototype

```
void cricket::P2PTransportChannel::RememberRemoteCandidate(const Candidate & remote_candidate,PortInterface * origin_port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017754"></a>

## cricket::P2PTransportChannel::PingConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 317 · prototype

```
void cricket::P2PTransportChannel::PingConnection(Connection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017755"></a>

## cricket::P2PTransportChannel::AddAllocatorSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 318 · prototype

```
void cricket::P2PTransportChannel::AddAllocatorSession(std::unique_ptr<PortAllocatorSession> session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017756"></a>

## cricket::P2PTransportChannel::AddConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 319 · prototype

```
void cricket::P2PTransportChannel::AddConnection(Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017757"></a>

## cricket::P2PTransportChannel::OnPortReady

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 321 · prototype

```
void cricket::P2PTransportChannel::OnPortReady(PortAllocatorSession * session,PortInterface * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017758"></a>

## cricket::P2PTransportChannel::OnPortsPruned

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 322 · prototype

```
void cricket::P2PTransportChannel::OnPortsPruned(PortAllocatorSession * session,const std::vector<PortInterface * > & ports)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017759"></a>

## cricket::P2PTransportChannel::OnCandidatesReady

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 324 · prototype

```
void cricket::P2PTransportChannel::OnCandidatesReady(PortAllocatorSession * session,const std::vector<Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017760"></a>

## cricket::P2PTransportChannel::OnCandidateError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 326 · prototype

```
void cricket::P2PTransportChannel::OnCandidateError(PortAllocatorSession * session,const IceCandidateErrorEvent & event)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017761"></a>

## cricket::P2PTransportChannel::OnCandidatesRemoved

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 328 · prototype

```
void cricket::P2PTransportChannel::OnCandidatesRemoved(PortAllocatorSession * session,const std::vector<Candidate> & candidates)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017762"></a>

## cricket::P2PTransportChannel::OnCandidatesAllocationDone

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 330 · prototype

```
void cricket::P2PTransportChannel::OnCandidatesAllocationDone(PortAllocatorSession * session)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017763"></a>

## cricket::P2PTransportChannel::OnUnknownAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 331 · prototype

```
void cricket::P2PTransportChannel::OnUnknownAddress(PortInterface * port,const rtc::SocketAddress & addr,ProtocolType proto,IceMessage * stun_msg,const std::string & remote_username,bool port_muxed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017764"></a>

## cricket::P2PTransportChannel::OnCandidateFilterChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 337 · prototype

```
void cricket::P2PTransportChannel::OnCandidateFilterChanged(uint32_t prev_filter,uint32_t cur_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017765"></a>

## cricket::P2PTransportChannel::OnPortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 341 · prototype

```
void cricket::P2PTransportChannel::OnPortDestroyed(PortInterface * port)
```

Комментарий исходника

```
When a port is destroyed, remove it from both lists `ports_`
and `pruned_ports_`.
```

<a id="sym-2017766"></a>

## cricket::P2PTransportChannel::PrunePort

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 344 · prototype

```
bool cricket::P2PTransportChannel::PrunePort(PortInterface * port)
```

Комментарий исходника

```
When pruning a port, move it from `ports_` to `pruned_ports_`.
Returns true if the port is found and removed from `ports_`.
```

<a id="sym-2017767"></a>

## cricket::P2PTransportChannel::OnRoleConflict

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 345 · prototype

```
void cricket::P2PTransportChannel::OnRoleConflict(PortInterface * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017768"></a>

## cricket::P2PTransportChannel::OnConnectionStateChange

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 347 · prototype

```
void cricket::P2PTransportChannel::OnConnectionStateChange(Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017769"></a>

## cricket::P2PTransportChannel::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 348 · prototype

```
void cricket::P2PTransportChannel::OnReadPacket(Connection * connection,const char * data,size_t len,int64_t packet_time_us)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017770"></a>

## cricket::P2PTransportChannel::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 352 · prototype

```
void cricket::P2PTransportChannel::OnSentPacket(const rtc::SentPacket & sent_packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017771"></a>

## cricket::P2PTransportChannel::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 353 · prototype

```
void cricket::P2PTransportChannel::OnReadyToSend(Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017772"></a>

## cricket::P2PTransportChannel::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 354 · prototype

```
void cricket::P2PTransportChannel::OnConnectionDestroyed(Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017773"></a>

## cricket::P2PTransportChannel::OnNominated

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 356 · prototype

```
void cricket::P2PTransportChannel::OnNominated(Connection * conn)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017774"></a>

## cricket::P2PTransportChannel::CheckAndPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 359 · prototype

```
void cricket::P2PTransportChannel::CheckAndPing()
```

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017775"></a>

## cricket::P2PTransportChannel::LogCandidatePairConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 361 · prototype

```
void cricket::P2PTransportChannel::LogCandidatePairConfig(Connection * conn,webrtc::IceCandidatePairConfigType type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017776"></a>

## cricket::P2PTransportChannel::GetNominationAttr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 364 · prototype

```
uint32_t cricket::P2PTransportChannel::GetNominationAttr(Connection * conn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017777"></a>

## cricket::P2PTransportChannel::GetUseCandidateAttr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 365 · prototype

```
bool cricket::P2PTransportChannel::GetUseCandidateAttr(Connection * conn) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017778"></a>

## cricket::P2PTransportChannel::MaybeSwitchSelectedConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 369 · prototype

```
bool cricket::P2PTransportChannel::MaybeSwitchSelectedConnection(const Connection * new_connection,IceSwitchReason reason)
```

Комментарий исходника

```
Returns true if the new_connection is selected for transmission.
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017779"></a>

## cricket::P2PTransportChannel::MaybeSwitchSelectedConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 372 · prototype

```
bool cricket::P2PTransportChannel::MaybeSwitchSelectedConnection(IceSwitchReason reason,IceControllerInterface::SwitchResult result)
```

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017780"></a>

## cricket::P2PTransportChannel::AllowedToPruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 375 · prototype

```
bool cricket::P2PTransportChannel::AllowedToPruneConnections() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017781"></a>

## cricket::P2PTransportChannel::PruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 377 · prototype

```
void cricket::P2PTransportChannel::PruneConnections()
```

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017782"></a>

## cricket::P2PTransportChannel::remote_ice

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 381 · function

```
IceParameters * cricket::P2PTransportChannel::remote_ice()
```

AST · строки 381–385

```
382 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
383 Возвращает remote_ice_parameters_.empty() ? nullptr : &remote_ice_parameters_.back()
```

<a id="sym-2017783"></a>

## cricket::P2PTransportChannel::FindRemoteIceFromUfrag

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 388 · prototype

```
const IceParameters * cricket::P2PTransportChannel::FindRemoteIceFromUfrag(absl::string_view ufrag,uint32_t * generation)
```

Комментарий исходника

```
Returns the remote IceParameters and generation that match `ufrag`
if found, and returns nullptr otherwise.
```

<a id="sym-2017784"></a>

## cricket::P2PTransportChannel::remote_ice_generation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 392 · function

```
uint32_t cricket::P2PTransportChannel::remote_ice_generation()
```

AST · строки 392–397

```
393 Вызывает RTC_DCHECK_RUN_ON(network_thread_)
394 Возвращает remote_ice_parameters_.empty() ? 0 : static_cast<uint32_t>(remote_ice_parameters_.size() - 1)
```

<a id="sym-2017785"></a>

## cricket::P2PTransportChannel::IsPortPruned

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 400 · prototype

```
bool cricket::P2PTransportChannel::IsPortPruned(const Port * port) const
```

Комментарий исходника

```
Indicates if the given local port has been pruned.
```

<a id="sym-2017786"></a>

## cricket::P2PTransportChannel::IsRemoteCandidatePruned

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 403 · prototype

```
bool cricket::P2PTransportChannel::IsRemoteCandidatePruned(const Candidate & cand) const
```

Комментарий исходника

```
Indicates if the given remote candidate has been pruned.
```

<a id="sym-2017787"></a>

## cricket::P2PTransportChannel::SetWritable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 406 · prototype

```
void cricket::P2PTransportChannel::SetWritable(bool writable)
```

Комментарий исходника

```
Sets the writable state, signaling if necessary.
```

<a id="sym-2017788"></a>

## cricket::P2PTransportChannel::SetReceiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 408 · prototype

```
void cricket::P2PTransportChannel::SetReceiving(bool receiving)
```

Комментарий исходника

```
Sets the receiving state, signaling if necessary.
```

<a id="sym-2017789"></a>

## cricket::P2PTransportChannel::SanitizeLocalCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 412 · prototype

```
Candidate cricket::P2PTransportChannel::SanitizeLocalCandidate(const Candidate & c) const
```

Комментарий исходника

```
Clears the address and the related address fields of a local candidate to
avoid IP leakage. This is applicable in several scenarios as commented in
`PortAllocator::SanitizeCandidate`.
```

<a id="sym-2017790"></a>

## cricket::P2PTransportChannel::SanitizeRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 417 · prototype

```
Candidate cricket::P2PTransportChannel::SanitizeRemoteCandidate(const Candidate & c) const
```

Комментарий исходника

```
Clears the address field of a remote candidate to avoid IP leakage. This is
applicable in the following scenarios:
1. mDNS candidates are received.
2. Peer-reflexive remote candidates.
```

<a id="sym-2017791"></a>

## cricket::P2PTransportChannel::FromIceController

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 422 · function

```
Connection * cricket::P2PTransportChannel::FromIceController(const Connection * conn)
```

AST · строки 422–427

```
425 Вызывает RTC_DCHECK(FindConnection(conn))
426 Возвращает const_cast<Connection*>(conn)
```

<a id="sym-2017792"></a>

## cricket::P2PTransportChannel::ComputeEstimatedDisconnectedTimeMs

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 429 · prototype

```
int64_t cricket::P2PTransportChannel::ComputeEstimatedDisconnectedTimeMs(int64_t now,Connection * old_connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017793"></a>

## cricket::P2PTransportChannel::ParseFieldTrials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 432 · prototype

```
void cricket::P2PTransportChannel::ParseFieldTrials(const webrtc::FieldTrialsView * field_trials)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017794"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 436 · prototype

```
std::string transport_name_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017795"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 437 · prototype

```
int component_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017796"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 438 · prototype

```
PortAllocator * allocator_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017797"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 440 · prototype

```
webrtc::AsyncDnsResolverFactoryInterface * const async_dns_resolver_factory_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017798"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 444 · prototype

```
bool incoming_only_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017799"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 445 · prototype

```
int error_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017800"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 447 · prototype

```
std::vector<std::unique_ptr<PortAllocatorSession>> allocator_sessions_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017801"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 450 · prototype

```
std::vector<PortInterface * > ports_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
`ports_` contains ports that are used to form new connections when
new remote candidates are added.
```

<a id="sym-2017802"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 455 · prototype

```
std::vector<PortInterface * > pruned_ports_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
`pruned_ports_` contains ports that have been removed from `ports_` and
are not being used to form new connections, but that aren't yet destroyed.
They may have existing connections, and they still fire signals such as
SignalUnknownAddress.
```

<a id="sym-2017803"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 457 · prototype

```
Connection * selected_connection_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017804"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 458 · prototype

```
std::vector<Connection * > connections_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017805"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 461 · prototype

```
std::vector<RemoteCandidate> remote_candidates_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017806"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 463 · prototype

```
bool sort_dirty_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017807"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 465 · prototype

```
bool had_connection_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017808"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 468 · prototype

```
OptionMap options_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017809"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 469 · prototype

```
IceParameters ice_parameters_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017810"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 471 · prototype

```
std::vector<IceParameters> remote_ice_parameters_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017811"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 472 · prototype

```
IceMode remote_ice_mode_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017812"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 473 · prototype

```
IceRole ice_role_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017813"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 474 · prototype

```
uint64_t tiebreaker_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017814"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 475 · prototype

```
IceGatheringState gathering_state_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017815"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 477 · prototype

```
std::unique_ptr<webrtc::BasicRegatheringController> regathering_controller_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017816"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 478 · prototype

```
int64_t last_ping_sent_ms_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 478–478

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017817"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 479 · prototype

```
int weak_ping_interval_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017818"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 482 · prototype

```
IceTransportState state_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
TODO(jonasolsson): Remove state_ and rename standardized_state_ once state_
is no longer used to compute the ICE connection state.
```

<a id="sym-2017819"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 485 · prototype

```
webrtc::IceTransportState standardized_state_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017820"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 486 · prototype

```
IceConfig config_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017821"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 487 · prototype

```
int last_sent_packet_id_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017822"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 490 · prototype

```
bool started_pinging_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

Комментарий исходника

```
TODO(bugs.webrtc.org/14367) remove once refactor lands.
```

<a id="sym-2017823"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 493 · prototype

```
uint32_t nomination_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

Явное объявление · строки 493–493

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017824"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 494 · prototype

```
bool receiving_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017825"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 495 · prototype

```
bool writable_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017826"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 496 · prototype

```
bool has_been_writable_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017827"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 500 · prototype

```
absl::optional<rtc::NetworkRoute> network_route_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017828"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 501 · prototype

```
webrtc::IceEventLog ice_event_log_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017829"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::IceControllerAdapter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 508 · prototype

```
cricket::P2PTransportChannel::IceControllerAdapter::IceControllerAdapter(const IceControllerFactoryArgs & args,IceControllerFactoryInterface * ice_controller_factory,ActiveIceControllerFactoryInterface * active_ice_controller_factory,const webrtc::FieldTrialsView * field_trials,P2PTransportChannel * transport)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017830"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::SetIceConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 517 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::SetIceConfig(const IceConfig & config)
```

Комментарий исходника

```
ActiveIceControllerInterface overrides
```

<a id="sym-2017831"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionAdded

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 518 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionAdded(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017832"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionSwitched

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 519 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionSwitched(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017833"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionPinged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 520 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionPinged(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017834"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 521 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionDestroyed(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017835"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionUpdated

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 522 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnConnectionUpdated(const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017836"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnSortAndSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 523 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnSortAndSwitchRequest(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017837"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnImmediateSortAndSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 524 · prototype

```
void cricket::P2PTransportChannel::IceControllerAdapter::OnImmediateSortAndSwitchRequest(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017838"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::OnImmediateSwitchRequest

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 525 · prototype

```
bool cricket::P2PTransportChannel::IceControllerAdapter::OnImmediateSwitchRequest(IceSwitchReason reason,const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017839"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::GetUseCandidateAttribute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 527 · prototype

```
bool cricket::P2PTransportChannel::IceControllerAdapter::GetUseCandidateAttribute(const Connection * connection,NominationMode mode,IceMode remote_ice_mode) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017840"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::FindNextPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 530 · prototype

```
const Connection * cricket::P2PTransportChannel::IceControllerAdapter::FindNextPingableConnection()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017841"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::LegacyConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 533 · prototype

```
rtc::ArrayView<Connection * > cricket::P2PTransportChannel::IceControllerAdapter::LegacyConnections() const
```

Комментарий исходника

```
Methods only available with legacy ICE controller.
```

<a id="sym-2017842"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::LegacyHasPingableConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 534 · prototype

```
bool cricket::P2PTransportChannel::IceControllerAdapter::LegacyHasPingableConnection() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017843"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::LegacySelectConnectionToPing

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 535 · prototype

```
IceControllerInterface::PingResult cricket::P2PTransportChannel::IceControllerAdapter::LegacySelectConnectionToPing(int64_t last_ping_sent_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017844"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::LegacyShouldSwitchConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 537 · prototype

```
IceControllerInterface::SwitchResult cricket::P2PTransportChannel::IceControllerAdapter::LegacyShouldSwitchConnection(IceSwitchReason reason,const Connection * connection)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017845"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::LegacySortAndSwitchConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 540 · prototype

```
IceControllerInterface::SwitchResult cricket::P2PTransportChannel::IceControllerAdapter::LegacySortAndSwitchConnection(IceSwitchReason reason)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017846"></a>

## cricket::P2PTransportChannel::IceControllerAdapter::LegacyPruneConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 542 · prototype

```
std::vector<const Connection * > cricket::P2PTransportChannel::IceControllerAdapter::LegacyPruneConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017847"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 550 · prototype

```
std::unique_ptr<IceControllerAdapter> ice_adapter_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017848"></a>

## cricket::P2PTransportChannel::CandidateAndResolver::CandidateAndResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 553 · prototype

```
cricket::P2PTransportChannel::CandidateAndResolver::CandidateAndResolver(const Candidate & candidate,std::unique_ptr<webrtc::AsyncDnsResolverInterface> && resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017849"></a>

## cricket::P2PTransportChannel::CandidateAndResolver::~CandidateAndResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 556 · prototype

```
cricket::P2PTransportChannel::CandidateAndResolver::~CandidateAndResolver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017850"></a>

## cricket::P2PTransportChannel::CandidateAndResolver::CandidateAndResolver

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 558 · prototype

```
cricket::P2PTransportChannel::CandidateAndResolver::CandidateAndResolver(CandidateAndResolver &&)
```

Явное объявление · строки 558–558

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017851"></a>

## cricket::P2PTransportChannel::CandidateAndResolver::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 559 · prototype

```
CandidateAndResolver & cricket::P2PTransportChannel::CandidateAndResolver::operator =(CandidateAndResolver &&)
```

Явное объявление · строки 559–559

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2017852"></a>

## cricket::P2PTransportChannel::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 564 · prototype

```
std::vector<CandidateAndResolver> resolvers_ cricket::P2PTransportChannel::RTC_GUARDED_BY(network_thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017853"></a>

## cricket::P2PTransportChannel::FinishAddingRemoteCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 565 · prototype

```
void cricket::P2PTransportChannel::FinishAddingRemoteCandidate(const Candidate & new_remote_candidate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017854"></a>

## cricket::P2PTransportChannel::OnCandidateResolved

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 566 · prototype

```
void cricket::P2PTransportChannel::OnCandidateResolved(webrtc::AsyncDnsResolverInterface * resolver)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017855"></a>

## cricket::P2PTransportChannel::AddRemoteCandidateWithResult

Source/ThirdParty/WebRTC/5414/Include/p2p/base/p2p_transport_channel.h, строка 567 · prototype

```
void cricket::P2PTransportChannel::AddRemoteCandidateWithResult(Candidate candidate,const webrtc::AsyncDnsResolverResult & result)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017856"></a>

## rtc::PacketTransportInternal::transport_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 31 · prototype

```
const std::string & rtc::PacketTransportInternal::transport_name() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017857"></a>

## rtc::PacketTransportInternal::writable

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 34 · prototype

```
bool rtc::PacketTransportInternal::writable() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017858"></a>

## rtc::PacketTransportInternal::receiving

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 38 · prototype

```
bool rtc::PacketTransportInternal::receiving() const
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017859"></a>

## rtc::PacketTransportInternal::SendPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 48 · prototype

```
int rtc::PacketTransportInternal::SendPacket(const char * data,size_t len,const rtc::PacketOptions & options,int flags=0)
```

Явное объявление · строки 48–48

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017860"></a>

## rtc::PacketTransportInternal::SetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 55 · prototype

```
int rtc::PacketTransportInternal::SetOption(rtc::Socket::Option opt,int value)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017861"></a>

## rtc::PacketTransportInternal::GetOption

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 59 · prototype

```
bool rtc::PacketTransportInternal::GetOption(rtc::Socket::Option opt,int * value)
```

Комментарий исходника

```
TODO(pthatcher): Once Chrome's MockPacketTransportInterface implements
this, remove the default implementation.
```

<a id="sym-2017862"></a>

## rtc::PacketTransportInternal::GetError

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 62 · prototype

```
int rtc::PacketTransportInternal::GetError()
```

Явное объявление · строки 62–62

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017863"></a>

## rtc::PacketTransportInternal::network_route

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 66 · prototype

```
absl::optional<NetworkRoute> rtc::PacketTransportInternal::network_route() const
```

Комментарий исходника

```
Returns the current network route with transport overhead.
TODO(zhihuang): Make it pure virtual once the Chrome/remoting is updated.
```

<a id="sym-2017864"></a>

## rtc::PacketTransportInternal::PacketTransportInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/packet_transport_internal.h, строка 102 · prototype

```
rtc::PacketTransportInternal::PacketTransportInternal()
```

Вхождение вызова · строки 102–102

```
102 В теле другой функции вызывается PacketTransportInternal(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2017865"></a>

## cricket::StunStats::StunStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 93 · prototype

```
cricket::StunStats::StunStats()
```

Явное объявление · строки 93–93

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017866"></a>

## cricket::StunStats::StunStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 94 · prototype

```
cricket::StunStats::StunStats(const StunStats &)
```

Явное объявление · строки 94–94

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017867"></a>

## cricket::StunStats::~StunStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 95 · prototype

```
cricket::StunStats::~StunStats()
```

Явное объявление · строки 95–95

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017868"></a>

## cricket::StunStats::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 97 · prototype

```
StunStats & cricket::StunStats::operator =(const StunStats & other)
```

Явное объявление · строки 97–97

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2017869"></a>

## cricket::CandidateStats::CandidateStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 108 · prototype

```
cricket::CandidateStats::CandidateStats()
```

Явное объявление · строки 108–108

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017870"></a>

## cricket::CandidateStats::CandidateStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 109 · prototype

```
cricket::CandidateStats::CandidateStats(const CandidateStats &)
```

Явное объявление · строки 109–109

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017871"></a>

## cricket::CandidateStats::CandidateStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 110 · prototype

```
cricket::CandidateStats::CandidateStats(CandidateStats &&)
```

Явное объявление · строки 110–110

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017872"></a>

## cricket::CandidateStats::CandidateStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 111 · function

```
cricket::CandidateStats::CandidateStats(Candidate candidate,absl::optional<StunStats> stats=absl::nullopt)
```

AST · строки 111–113

```
113 Инициализирует — : candidate_(std::move(candidate)), stun_stats_(std::move(stats))
113 Пустое тело функции.
```

<a id="sym-2017873"></a>

## cricket::CandidateStats::~CandidateStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 114 · prototype

```
cricket::CandidateStats::~CandidateStats()
```

Явное объявление · строки 114–114

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017874"></a>

## cricket::CandidateStats::operator =

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 116 · prototype

```
CandidateStats & cricket::CandidateStats::operator =(const CandidateStats & other)
```

Явное объявление · строки 116–116

```
Оператор задан по умолчанию. Компилятор формирует соответствующую специальную операцию для полей и базовых классов по правилам C++.
```

<a id="sym-2017875"></a>

## cricket::CandidateStats::candidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 118 · function

```
const Candidate & cricket::CandidateStats::candidate() const
```

Границы Ctags · строки 118–118

```
118 Возвращает candidate_
```

<a id="sym-2017876"></a>

## cricket::CandidateStats::stun_stats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 120 · function

```
const absl::optional<StunStats> & cricket::CandidateStats::stun_stats() const
```

Границы Ctags · строки 120–120

```
120 Возвращает stun_stats_
```

<a id="sym-2017877"></a>

## cricket::ProtoToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 130 · prototype

```
const char * cricket::ProtoToString(ProtocolType proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017878"></a>

## cricket::StringToProto

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 131 · prototype

```
absl::optional<ProtocolType> cricket::StringToProto(absl::string_view proto_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017879"></a>

## cricket::ProtocolAddress::ProtocolAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 137 · function

```
cricket::ProtocolAddress::ProtocolAddress(const rtc::SocketAddress & a,ProtocolType p)
```

AST · строки 137–138

```
138 Инициализирует — : address(a), proto(p)
138 Пустое тело функции.
```

<a id="sym-2017880"></a>

## cricket::ProtocolAddress::operator ==

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 140 · function

```
bool cricket::ProtocolAddress::operator ==(const ProtocolAddress & o) const
```

AST · строки 140–142

```
141 Возвращает address == o.address && proto == o.proto
```

<a id="sym-2017881"></a>

## cricket::ProtocolAddress::operator !=

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 143 · function

```
bool cricket::ProtocolAddress::operator !=(const ProtocolAddress & o) const
```

AST · строки 143–143

```
143 Возвращает !(*this == o)
```

<a id="sym-2017882"></a>

## cricket::IceCandidateErrorEvent::IceCandidateErrorEvent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 147 · prototype

```
cricket::IceCandidateErrorEvent::IceCandidateErrorEvent()
```

Явное объявление · строки 147–147

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2017883"></a>

## cricket::IceCandidateErrorEvent::IceCandidateErrorEvent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 148 · function

```
cricket::IceCandidateErrorEvent::IceCandidateErrorEvent(absl::string_view address,int port,absl::string_view url,int error_code,absl::string_view error_text)
```

AST · строки 148–157

```
153 Инициализирует — : address(std::move(address)), port(port), url(std::move(url)), error_code(error_code), error_text(std::move(error_text))
157 Пустое тело функции.
```

<a id="sym-2017884"></a>

## cricket::Port::Port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 187 · prototype

```
cricket::Port::Port(webrtc::TaskQueueBase * thread,absl::string_view type,rtc::PacketSocketFactory * factory,const rtc::Network * network,absl::string_view username_fragment,absl::string_view password,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017885"></a>

## cricket::Port::Port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 194 · prototype

```
cricket::Port::Port(webrtc::TaskQueueBase * thread,absl::string_view type,rtc::PacketSocketFactory * factory,const rtc::Network * network,uint16_t min_port,uint16_t max_port,absl::string_view username_fragment,absl::string_view password,const webrtc::FieldTrialsView * field_trials=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017886"></a>

## cricket::Port::Type

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 210 · prototype

```
const std::string & cricket::Port::Type() const
```

Комментарий исходника

```
Note that the port type does NOT uniquely identify different subclasses of
Port. Use the 2-tuple of the port type AND the protocol (GetProtocol()) to
uniquely identify subclasses. Whenever a new subclass of Port introduces a
conflit in the value of the 2-tuple, make sure that the implementation that
relies on this 2-tuple for RTTI is properly changed.
```

<a id="sym-2017887"></a>

## cricket::Port::Network

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 211 · prototype

```
const rtc::Network * cricket::Port::Network() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017888"></a>

## cricket::Port::GetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 214 · prototype

```
IceRole cricket::Port::GetIceRole() const
```

Комментарий исходника

```
Methods to set/get ICE role and tiebreaker values.
```

<a id="sym-2017889"></a>

## cricket::Port::SetIceRole

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 215 · prototype

```
void cricket::Port::SetIceRole(IceRole role)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017890"></a>

## cricket::Port::SetIceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 217 · prototype

```
void cricket::Port::SetIceTiebreaker(uint64_t tiebreaker)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017891"></a>

## cricket::Port::IceTiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 218 · prototype

```
uint64_t cricket::Port::IceTiebreaker() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017892"></a>

## cricket::Port::SharedSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 220 · prototype

```
bool cricket::Port::SharedSocket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017893"></a>

## cricket::Port::ResetSharedSocket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 221 · function

```
void cricket::Port::ResetSharedSocket()
```

Выполняет присваивание shared_socket_ из false. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 221–221

```
221 Записывает в shared_socket_ значение false
```

<a id="sym-2017894"></a>

## cricket::Port::KeepAliveUntilPruned

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 225 · prototype

```
void cricket::Port::KeepAliveUntilPruned()
```

Комментарий исходника

```
Should not destroy the port even if no connection is using it. Called when
a port is ready to use.
```

<a id="sym-2017895"></a>

## cricket::Port::Prune

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 227 · prototype

```
void cricket::Port::Prune()
```

Комментарий исходника

```
Allows a port to be destroyed if no connection is using it.
```

<a id="sym-2017896"></a>

## cricket::Port::CancelPendingTasks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 230 · prototype

```
void cricket::Port::CancelPendingTasks()
```

Комментарий исходника

```
Call to stop any currently pending operations from running.
```

<a id="sym-2017897"></a>

## cricket::Port::thread

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 233 · function

```
webrtc::TaskQueueBase * cricket::Port::thread()
```

AST · строки 233–233

```
233 Возвращает thread_
```

<a id="sym-2017898"></a>

## cricket::Port::socket_factory

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 236 · function

```
rtc::PacketSocketFactory * cricket::Port::socket_factory() const
```

AST · строки 236–236

```
236 Возвращает factory_
```

<a id="sym-2017899"></a>

## cricket::Port::content_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 239 · function

```
const std::string & cricket::Port::content_name() const
```

Границы Ctags · строки 239–239

```
239 Возвращает content_name_
```

<a id="sym-2017900"></a>

## cricket::Port::set_content_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 240 · function

```
void cricket::Port::set_content_name(absl::string_view content_name)
```

AST · строки 240–242

```
241 Записывает в content_name_ значение std::string(content_name)
```

<a id="sym-2017901"></a>

## cricket::Port::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 244 · function

```
int cricket::Port::component() const
```

AST · строки 244–244

```
244 Возвращает component_
```

<a id="sym-2017902"></a>

## cricket::Port::set_component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 245 · function

```
void cricket::Port::set_component(int component)
```

Выполняет присваивание component_ из component. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 245–245

```
245 Записывает в component_ значение component
```

<a id="sym-2017903"></a>

## cricket::Port::send_retransmit_count_attribute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 247 · function

```
bool cricket::Port::send_retransmit_count_attribute() const
```

AST · строки 247–249

```
248 Возвращает send_retransmit_count_attribute_
```

<a id="sym-2017904"></a>

## cricket::Port::set_send_retransmit_count_attribute

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 250 · function

```
void cricket::Port::set_send_retransmit_count_attribute(bool enable)
```

Выполняет присваивание send_retransmit_count_attribute_ из enable. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 250–252

```
251 Записывает в send_retransmit_count_attribute_ значение enable
```

<a id="sym-2017905"></a>

## cricket::Port::generation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 255 · function

```
uint32_t cricket::Port::generation() const
```

AST · строки 255–255

```
255 Возвращает generation_
```

<a id="sym-2017906"></a>

## cricket::Port::set_generation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 256 · function

```
void cricket::Port::set_generation(uint32_t generation)
```

Выполняет присваивание generation_ из generation. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 256–256

```
256 Записывает в generation_ значение generation
```

<a id="sym-2017907"></a>

## cricket::Port::username_fragment

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 258 · prototype

```
const std::string cricket::Port::username_fragment() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017908"></a>

## cricket::Port::password

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 259 · function

```
const std::string & cricket::Port::password() const
```

Границы Ctags · строки 259–259

```
259 Возвращает password_
```

<a id="sym-2017909"></a>

## cricket::Port::SetIceParameters

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 264 · prototype

```
void cricket::Port::SetIceParameters(int component,absl::string_view username_fragment,absl::string_view password)
```

Комментарий исходника

```
May be called when this port was initially created by a pooled
PortAllocatorSession, and is now being assigned to an ICE transport.
Updates the information for candidates as well.
```

<a id="sym-2017910"></a>

## cricket::Port::Candidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 272 · prototype

```
const std::vector<Candidate> & cricket::Port::Candidates() const
```

Комментарий исходника

```
Provides all of the above information in one handy object.
```

<a id="sym-2017911"></a>

## cricket::Port::SubscribePortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 286 · prototype

```
void cricket::Port::SubscribePortDestroyed(std::function<void (PortInterface *)> callback)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017912"></a>

## cricket::Port::SendPortDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 288 · prototype

```
void cricket::Port::SendPortDestroyed(Port * port)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017913"></a>

## cricket::Port::connections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 292 · function

```
const AddressMap & cricket::Port::connections()
```

Границы Ctags · строки 292–292

```
292 Возвращает connections_
```

<a id="sym-2017914"></a>

## cricket::Port::GetConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 295 · prototype

```
Connection * cricket::Port::GetConnection(const rtc::SocketAddress & remote_addr)
```

Комментарий исходника

```
Returns the connection to the given address or NULL if none exists.
```

<a id="sym-2017915"></a>

## cricket::Port::DestroyConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 302 · function

```
void cricket::Port::DestroyConnection(Connection * conn)
```

Передаёт управление DestroyConnectionInternal с аргументами conn, false. Сам вызов записан как отдельная инструкция.

AST · строки 302–304

```
303 Вызывает DestroyConnectionInternal(conn, false)
```

<a id="sym-2017916"></a>

## cricket::Port::DestroyConnectionAsync

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 306 · function

```
void cricket::Port::DestroyConnectionAsync(Connection * conn)
```

Передаёт управление DestroyConnectionInternal с аргументами conn, true. Сам вызов записан как отдельная инструкция.

AST · строки 306–308

```
307 Вызывает DestroyConnectionInternal(conn, true)
```

<a id="sym-2017917"></a>

## cricket::Port::HandleIncomingPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 314 · prototype

```
bool cricket::Port::HandleIncomingPacket(rtc::AsyncPacketSocket * socket,const char * data,size_t size,const rtc::SocketAddress & remote_addr,int64_t packet_time_us)
```

Комментарий исходника

```
In a shared socket mode each port which shares the socket will decide
to accept the packet based on the `remote_addr`. Currently only UDP
port implemented this method.
TODO(mallinath) - Make it pure virtual.
```

<a id="sym-2017918"></a>

## cricket::Port::CanHandleIncomingPacketsFrom

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 322 · prototype

```
bool cricket::Port::CanHandleIncomingPacketsFrom(const rtc::SocketAddress & remote_addr) const
```

Комментарий исходника

```
Shall the port handle packet from this `remote_addr`.
This method is overridden by TurnPort.
```

<a id="sym-2017919"></a>

## cricket::Port::SendBindingErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 326 · prototype

```
void cricket::Port::SendBindingErrorResponse(StunMessage * message,const rtc::SocketAddress & addr,int error_code,absl::string_view reason)
```

Комментарий исходника

```
Sends a response error to the given request.
```

<a id="sym-2017920"></a>

## cricket::Port::SendUnknownAttributesErrorResponse

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 330 · prototype

```
void cricket::Port::SendUnknownAttributesErrorResponse(StunMessage * message,const rtc::SocketAddress & addr,const std::vector<uint16_t> & unknown_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017921"></a>

## cricket::Port::set_proxy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 335 · function

```
void cricket::Port::set_proxy(absl::string_view user_agent,const rtc::ProxyInfo & proxy)
```

AST · строки 335–338

```
336 Записывает в user_agent_ значение std::string(user_agent)
337 Записывает в proxy_ значение proxy
```

<a id="sym-2017922"></a>

## cricket::Port::user_agent

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 339 · function

```
const std::string & cricket::Port::user_agent()
```

Границы Ctags · строки 339–339

```
339 Возвращает user_agent_
```

<a id="sym-2017923"></a>

## cricket::Port::proxy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 340 · function

```
const rtc::ProxyInfo & cricket::Port::proxy()
```

Границы Ctags · строки 340–340

```
340 Возвращает proxy_
```

<a id="sym-2017924"></a>

## cricket::Port::EnablePortPackets

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 342 · prototype

```
void cricket::Port::EnablePortPackets()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017925"></a>

## cricket::Port::Destroy

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 345 · prototype

```
void cricket::Port::Destroy()
```

Комментарий исходника

```
Called if the port has no connections and is no longer useful.
```

<a id="sym-2017926"></a>

## cricket::Port::ToString

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 348 · prototype

```
std::string cricket::Port::ToString() const
```

Комментарий исходника

```
Debugging description of this port
```

<a id="sym-2017927"></a>

## cricket::Port::min_port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 349 · function

```
uint16_t cricket::Port::min_port()
```

AST · строки 349–349

```
349 Возвращает min_port_
```

<a id="sym-2017928"></a>

## cricket::Port::max_port

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 350 · function

```
uint16_t cricket::Port::max_port()
```

AST · строки 350–350

```
350 Возвращает max_port_
```

<a id="sym-2017929"></a>

## cricket::Port::set_timeout_delay

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 353 · prototype

```
void cricket::Port::set_timeout_delay(int delay)
```

Комментарий исходника

```
Timeout shortening function to speed up unit tests.
```

<a id="sym-2017930"></a>

## cricket::Port::ParseStunUsername

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 357 · prototype

```
bool cricket::Port::ParseStunUsername(const StunMessage * stun_msg,std::string * local_username,std::string * remote_username) const
```

Комментарий исходника

```
This method will return local and remote username fragements from the
stun username attribute if present.
```

<a id="sym-2017931"></a>

## cricket::Port::CreateStunUsername

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 360 · prototype

```
std::string cricket::Port::CreateStunUsername(absl::string_view remote_username) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017932"></a>

## cricket::Port::MaybeIceRoleConflict

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 362 · prototype

```
bool cricket::Port::MaybeIceRoleConflict(const rtc::SocketAddress & addr,IceMessage * stun_msg,absl::string_view remote_ufrag)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017933"></a>

## cricket::Port::OnSentPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 370 · prototype

```
void cricket::Port::OnSentPacket(rtc::AsyncPacketSocket * socket,const rtc::SentPacket & sent_packet)
```

Явное объявление · строки 370–370

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017934"></a>

## cricket::Port::OnReadyToSend

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 374 · prototype

```
void cricket::Port::OnReadyToSend()
```

Комментарий исходника

```
Called when the socket is currently able to send.
```

<a id="sym-2017935"></a>

## cricket::Port::AddPrflxCandidate

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 377 · prototype

```
void cricket::Port::AddPrflxCandidate(const Candidate & local)
```

Комментарий исходника

```
Called when the Connection discovers a local peer reflexive candidate.
```

<a id="sym-2017936"></a>

## cricket::Port::network_cost

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 379 · function

```
int16_t cricket::Port::network_cost() const
```

AST · строки 379–379

```
379 Возвращает network_cost_
```

<a id="sym-2017937"></a>

## cricket::Port::GetStunStats

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 381 · function

```
void cricket::Port::GetStunStats(absl::optional<StunStats> * stats)
```

AST · строки 381–381

```
381 Пустое тело функции.
```

<a id="sym-2017938"></a>

## cricket::Port::ComputeFoundation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 389 · prototype

```
std::string cricket::Port::ComputeFoundation(absl::string_view type,absl::string_view protocol,absl::string_view relay_protocol,const rtc::SocketAddress & base_address)
```

Комментарий исходника

```
Foundation:  An arbitrary string that is the same for two candidates
that have the same type, base IP address, protocol (UDP, TCP,
etc.), and STUN or TURN server.  If any of these are different,
then the foundation will be different.  Two candidate pairs with
the same foundation pairs are likely to have similar network
characteristics. Foundations are used in the frozen algorithm.
```

<a id="sym-2017939"></a>

## cricket::Port::UpdateNetworkCost

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 395 · prototype

```
void cricket::Port::UpdateNetworkCost()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017940"></a>

## cricket::Port::set_type

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 397 · function

```
void cricket::Port::set_type(absl::string_view type)
```

AST · строки 397–397

```
397 Записывает в type_ значение std::string(type)
```

<a id="sym-2017941"></a>

## cricket::Port::NewWeakPtr

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 399 · function

```
rtc::WeakPtr<Port> cricket::Port::NewWeakPtr()
```

Возвращает результат weak_factory_.GetWeakPtr без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 399–399

```
399 Возвращает weak_factory_.GetWeakPtr()
```

<a id="sym-2017942"></a>

## cricket::Port::AddAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 401 · prototype

```
void cricket::Port::AddAddress(const rtc::SocketAddress & address,const rtc::SocketAddress & base_address,const rtc::SocketAddress & related_address,absl::string_view protocol,absl::string_view relay_protocol,absl::string_view tcptype,absl::string_view type,uint32_t type_preference,uint32_t relay_preference,absl::string_view url,bool is_final)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017943"></a>

## cricket::Port::FinishAddingAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 413 · prototype

```
void cricket::Port::FinishAddingAddress(const Candidate & c,bool is_final)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017944"></a>

## cricket::Port::PostAddAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 416 · prototype

```
void cricket::Port::PostAddAddress(bool is_final)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017945"></a>

## cricket::Port::AddOrReplaceConnection

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 421 · prototype

```
void cricket::Port::AddOrReplaceConnection(Connection * conn)
```

Комментарий исходника

```
Adds the given connection to the map keyed by the remote candidate address.
If an existing connection has the same address, the existing one will be
replaced and destroyed.
```

<a id="sym-2017946"></a>

## cricket::Port::OnReadPacket

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 426 · prototype

```
void cricket::Port::OnReadPacket(const char * data,size_t size,const rtc::SocketAddress & addr,ProtocolType proto)
```

Комментарий исходника

```
Called when a packet is received from an unknown address that is not
currently a connection.  If this is an authenticated STUN binding request,
then we will signal the client.
```

<a id="sym-2017947"></a>

## cricket::Port::GetStunMessage

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 436 · prototype

```
bool cricket::Port::GetStunMessage(const char * data,size_t size,const rtc::SocketAddress & addr,std::unique_ptr<IceMessage> * out_msg,std::string * out_username)
```

Комментарий исходника

```
If the given data comprises a complete and correct STUN message then the
return value is true, otherwise false. If the message username corresponds
with this port's username fragment, msg will contain the parsed STUN
message.  Otherwise, the function may send a STUN response internally.
remote_username contains the remote fragment of the STUN username.
```

<a id="sym-2017948"></a>

## cricket::Port::IsCompatibleAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 443 · prototype

```
bool cricket::Port::IsCompatibleAddress(const rtc::SocketAddress & addr)
```

Комментарий исходника

```
Checks if the address in addr is compatible with the port's ip.
```

<a id="sym-2017949"></a>

## cricket::Port::StunDscpValue

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 446 · prototype

```
rtc::DiffServCodePoint cricket::Port::StunDscpValue() const
```

Комментарий исходника

```
Returns DSCP value packets generated by the port itself should use.
```

<a id="sym-2017950"></a>

## cricket::Port::HandleConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 449 · function

```
void cricket::Port::HandleConnectionDestroyed(Connection * conn)
```

AST · строки 449–449

```
449 Пустое тело функции.
```

<a id="sym-2017951"></a>

## cricket::Port::DestroyAllConnections

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 451 · prototype

```
void cricket::Port::DestroyAllConnections()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017952"></a>

## cricket::Port::CopyPortInformationToPacketInfo

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 453 · prototype

```
void cricket::Port::CopyPortInformationToPacketInfo(rtc::PacketInfo * info) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2017953"></a>

## cricket::Port::mdns_name_registration_status

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 455 · function

```
MdnsNameRegistrationStatus cricket::Port::mdns_name_registration_status() const
```

AST · строки 455–457

```
456 Возвращает mdns_name_registration_status_
```

<a id="sym-2017954"></a>

## cricket::Port::set_mdns_name_registration_status

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 458 · function

```
void cricket::Port::set_mdns_name_registration_status(MdnsNameRegistrationStatus status)
```

Выполняет присваивание mdns_name_registration_status_ из status. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 458–460

```
459 Записывает в mdns_name_registration_status_ значение status
```

<a id="sym-2017955"></a>

## cricket::Port::field_trials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 462 · function

```
const webrtc::FieldTrialsView & cricket::Port::field_trials() const
```

Границы Ctags · строки 462–462

```
462 Возвращает *field_trials_
```

<a id="sym-2017956"></a>

## cricket::Port::Construct

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 465 · prototype

```
void cricket::Port::Construct()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017957"></a>

## cricket::Port::PostDestroyIfDead

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 467 · prototype

```
void cricket::Port::PostDestroyIfDead(bool delayed)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017958"></a>

## cricket::Port::DestroyIfDead

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 468 · prototype

```
void cricket::Port::DestroyIfDead()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017959"></a>

## cricket::Port::OnConnectionDestroyed

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 477 · prototype

```
bool cricket::Port::OnConnectionDestroyed(Connection * conn)
```

Комментарий исходника

```
Called internally when deleting a connection object.
Returns true if the connection object was removed from the `connections_`
list and the state updated accordingly. If the connection was not found
in the list, the return value is false. Note that this may indicate
incorrect behavior of external code that might be attempting to delete
connection objects from within a 'on destroyed' callback notification
for the connection object itself.
```

<a id="sym-2017960"></a>

## cricket::Port::DestroyConnectionInternal

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 481 · prototype

```
void cricket::Port::DestroyConnectionInternal(Connection * conn,bool async)
```

Комментарий исходника

```
Private implementation of DestroyConnection to keep the async usage
distinct.
```

<a id="sym-2017961"></a>

## cricket::Port::OnNetworkTypeChanged

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 483 · prototype

```
void cricket::Port::OnNetworkTypeChanged(const rtc::Network * network)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017962"></a>

## cricket::Port::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 505 · prototype

```
std::vector<Candidate> candidates_ cricket::Port::RTC_GUARDED_BY(thread_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2017963"></a>

## cricket::Port::MaybeObfuscateAddress

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port.h, строка 530 · prototype

```
bool cricket::Port::MaybeObfuscateAddress(Candidate * c,absl::string_view type,bool is_final)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017964"></a>

## cricket::RelayCredentials::RelayCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 137 · function

```
cricket::RelayCredentials::RelayCredentials()
```

AST · строки 137–137

```
137 Пустое тело функции.
```

<a id="sym-2017965"></a>

## cricket::RelayCredentials::RelayCredentials

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 138 · function

```
cricket::RelayCredentials::RelayCredentials(absl::string_view username,absl::string_view password)
```

AST · строки 138–139

```
139 Инициализирует — : username(username), password(password)
139 Пустое тело функции.
```

<a id="sym-2017966"></a>

## cricket::RelayCredentials::operator ==

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 141 · function

```
bool cricket::RelayCredentials::operator ==(const RelayCredentials & o) const
```

AST · строки 141–143

```
142 Возвращает username == o.username && password == o.password
```

<a id="sym-2017967"></a>

## cricket::RelayCredentials::operator !=

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 144 · function

```
bool cricket::RelayCredentials::operator !=(const RelayCredentials & o) const
```

AST · строки 144–144

```
144 Возвращает !(*this == o)
```

<a id="sym-2017968"></a>

## cricket::RelayServerConfig::RelayServerConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 153 · prototype

```
cricket::RelayServerConfig::RelayServerConfig()
```

Вхождение вызова · строки 153–153

```
153 В теле другой функции вызывается RelayServerConfig(). Эта запись индексатора указывает на место использования имени.
```

<a id="sym-2017969"></a>

## cricket::RelayServerConfig::RelayServerConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 154 · prototype

```
cricket::RelayServerConfig::RelayServerConfig(const rtc::SocketAddress & address,absl::string_view username,absl::string_view password,ProtocolType proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017970"></a>

## cricket::RelayServerConfig::RelayServerConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 158 · prototype

```
cricket::RelayServerConfig::RelayServerConfig(absl::string_view address,int port,absl::string_view username,absl::string_view password,ProtocolType proto)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017971"></a>

## cricket::RelayServerConfig::RelayServerConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 164 · prototype

```
cricket::RelayServerConfig::RelayServerConfig(absl::string_view address,int port,absl::string_view username,absl::string_view password,ProtocolType proto,bool secure)
```

Комментарий исходника

```
Legacy constructor where "secure" and PROTO_TCP implies PROTO_TLS.
```

<a id="sym-2017972"></a>

## cricket::RelayServerConfig::RelayServerConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 170 · prototype

```
cricket::RelayServerConfig::RelayServerConfig(const RelayServerConfig &)
```

Реализация для этой записи пока не установлена.

<a id="sym-2017973"></a>

## cricket::RelayServerConfig::~RelayServerConfig

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 171 · prototype

```
cricket::RelayServerConfig::~RelayServerConfig()
```

Реализация для этой записи пока не установлена.

<a id="sym-2017974"></a>

## cricket::RelayServerConfig::operator ==

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 173 · function

```
bool cricket::RelayServerConfig::operator ==(const RelayServerConfig & o) const
```

AST · строки 173–175

```
174 Возвращает ports == o.ports && credentials == o.credentials
```

<a id="sym-2017975"></a>

## cricket::RelayServerConfig::operator !=

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 176 · function

```
bool cricket::RelayServerConfig::operator !=(const RelayServerConfig & o) const
```

AST · строки 176–176

```
176 Возвращает !(*this == o)
```

<a id="sym-2017976"></a>

## cricket::PortAllocatorSession::PortAllocatorSession

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 190 · prototype

```
cricket::PortAllocatorSession::PortAllocatorSession(absl::string_view content_name,int component,absl::string_view ice_ufrag,absl::string_view ice_pwd,uint32_t flags)
```

Комментарий исходника

```
Content name passed in mostly for logging and debugging.
```

<a id="sym-2017977"></a>

## cricket::PortAllocatorSession::flags

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 199 · function

```
uint32_t cricket::PortAllocatorSession::flags() const
```

AST · строки 199–199

```
199 Возвращает flags_
```

<a id="sym-2017978"></a>

## cricket::PortAllocatorSession::set_flags

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 200 · function

```
void cricket::PortAllocatorSession::set_flags(uint32_t flags)
```

Выполняет присваивание flags_ из flags. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 200–200

```
200 Записывает в flags_ значение flags
```

<a id="sym-2017979"></a>

## cricket::PortAllocatorSession::content_name

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 201 · function

```
std::string cricket::PortAllocatorSession::content_name() const
```

AST · строки 201–201

```
201 Возвращает content_name_
```

<a id="sym-2017980"></a>

## cricket::PortAllocatorSession::component

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 202 · function

```
int cricket::PortAllocatorSession::component() const
```

AST · строки 202–202

```
202 Возвращает component_
```

<a id="sym-2017981"></a>

## cricket::PortAllocatorSession::ice_ufrag

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 203 · function

```
const std::string & cricket::PortAllocatorSession::ice_ufrag() const
```

Границы Ctags · строки 203–203

```
203 Возвращает ice_ufrag_
```

<a id="sym-2017982"></a>

## cricket::PortAllocatorSession::ice_pwd

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 204 · function

```
const std::string & cricket::PortAllocatorSession::ice_pwd() const
```

Границы Ctags · строки 204–204

```
204 Возвращает ice_pwd_
```

<a id="sym-2017983"></a>

## cricket::PortAllocatorSession::pooled

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 205 · function

```
bool cricket::PortAllocatorSession::pooled() const
```

AST · строки 205–205

```
205 Возвращает pooled_
```

<a id="sym-2017984"></a>

## cricket::PortAllocatorSession::set_ice_tiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 208 · function

```
void cricket::PortAllocatorSession::set_ice_tiebreaker(uint64_t tiebreaker)
```

Выполняет присваивание tiebreaker_ из tiebreaker. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 208–208

```
208 Записывает в tiebreaker_ значение tiebreaker
```

<a id="sym-2017985"></a>

## cricket::PortAllocatorSession::ice_tiebreaker

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 209 · function

```
uint64_t cricket::PortAllocatorSession::ice_tiebreaker() const
```

AST · строки 209–209

```
209 Возвращает tiebreaker_
```

<a id="sym-2017986"></a>

## cricket::PortAllocatorSession::SetCandidateFilter

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 216 · prototype

```
void cricket::PortAllocatorSession::SetCandidateFilter(uint32_t filter)
```

Явное объявление · строки 216–216

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017987"></a>

## cricket::PortAllocatorSession::StartGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 219 · prototype

```
void cricket::PortAllocatorSession::StartGettingPorts()
```

Явное объявление · строки 219–219

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017988"></a>

## cricket::PortAllocatorSession::StopGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 222 · prototype

```
void cricket::PortAllocatorSession::StopGettingPorts()
```

Явное объявление · строки 222–222

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017989"></a>

## cricket::PortAllocatorSession::IsGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 224 · prototype

```
bool cricket::PortAllocatorSession::IsGettingPorts()
```

Явное объявление · строки 224–224

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017990"></a>

## cricket::PortAllocatorSession::ClearGettingPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 234 · prototype

```
void cricket::PortAllocatorSession::ClearGettingPorts()
```

Явное объявление · строки 234–234

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017991"></a>

## cricket::PortAllocatorSession::IsCleared

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 237 · prototype

```
bool cricket::PortAllocatorSession::IsCleared() const
```

Комментарий исходника

```
Whether it is in the state where the existing gathering process is stopped,
but new ones may be started (basically after calling ClearGettingPorts).
```

<a id="sym-2017992"></a>

## cricket::PortAllocatorSession::IsStopped

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 239 · prototype

```
bool cricket::PortAllocatorSession::IsStopped() const
```

Комментарий исходника

```
Whether the session has completely stopped.
```

<a id="sym-2017993"></a>

## cricket::PortAllocatorSession::RegatherOnFailedNetworks

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 245 · function

```
void cricket::PortAllocatorSession::RegatherOnFailedNetworks()
```

AST · строки 245–245

```
245 Пустое тело функции.
```

<a id="sym-2017994"></a>

## cricket::PortAllocatorSession::GetCandidateStatsFromReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 248 · function

```
void cricket::PortAllocatorSession::GetCandidateStatsFromReadyPorts(CandidateStatsList * candidate_stats_list) const
```

AST · строки 248–249

```
249 Пустое тело функции.
```

<a id="sym-2017995"></a>

## cricket::PortAllocatorSession::SetStunKeepaliveIntervalForReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 254 · function

```
void cricket::PortAllocatorSession::SetStunKeepaliveIntervalForReadyPorts(const absl::optional<int> & stun_keepalive_interval)
```

AST · строки 254–255

```
255 Пустое тело функции.
```

<a id="sym-2017996"></a>

## cricket::PortAllocatorSession::ReadyPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 260 · prototype

```
std::vector<PortInterface * > cricket::PortAllocatorSession::ReadyPorts() const
```

Явное объявление · строки 260–260

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017997"></a>

## cricket::PortAllocatorSession::ReadyCandidates

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 261 · prototype

```
std::vector<Candidate> cricket::PortAllocatorSession::ReadyCandidates() const
```

Явное объявление · строки 261–261

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017998"></a>

## cricket::PortAllocatorSession::CandidatesAllocationDone

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 262 · prototype

```
bool cricket::PortAllocatorSession::CandidatesAllocationDone() const
```

Явное объявление · строки 262–262

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2017999"></a>

## cricket::PortAllocatorSession::PruneAllPorts

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 265 · function

```
void cricket::PortAllocatorSession::PruneAllPorts()
```

AST · строки 265–265

```
265 Пустое тело функции.
```

<a id="sym-2018000"></a>

## cricket::PortAllocatorSession::generation

Source/ThirdParty/WebRTC/5414/Include/p2p/base/port_allocator.h, строка 287 · prototype

```
uint32_t cricket::PortAllocatorSession::generation()
```

Реализация для этой записи пока не установлена.

