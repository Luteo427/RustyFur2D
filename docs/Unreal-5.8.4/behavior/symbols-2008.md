# Записи 2007001–2008000

[По модулям](README.md) · [Предыдущий том](symbols-2007.md) · [Следующий том](symbols-2009.md)

<a id="sym-2007001"></a>

## webrtc::Accelerate::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 36 · prototype

```
Accelerate & webrtc::Accelerate::operator =(const Accelerate &)
```

Явное объявление · строки 36–36

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007002"></a>

## webrtc::Accelerate::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 45 · prototype

```
ReturnCodes webrtc::Accelerate::Process(const int16_t * input,size_t input_length,bool fast_accelerate,AudioMultiVector * output,size_t * length_change_samples)
```

Комментарий исходника

```
This method performs the actual Accelerate operation. The samples are
read from `input`, of length `input_length` elements, and are written to
`output`. The number of samples removed through time-stretching is
is provided in the output `length_change_samples`. The method returns
the outcome of the operation as an enumerator value. If `fast_accelerate`
is true, the algorithm will relax the requirements on finding strong
correlations, and may remove multiple pitch periods if possible.
```

<a id="sym-2007003"></a>

## webrtc::Accelerate::SetParametersForPassiveSpeech

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 54 · prototype

```
void webrtc::Accelerate::SetParametersForPassiveSpeech(size_t len,int16_t * best_correlation,size_t * peak_index) const
```

Комментарий исходника

```
Sets the parameters `best_correlation` and `peak_index` to suitable
values when the signal contains no active speech.
```

<a id="sym-2007004"></a>

## webrtc::Accelerate::CheckCriteriaAndStretch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 60 · prototype

```
ReturnCodes webrtc::Accelerate::CheckCriteriaAndStretch(const int16_t * input,size_t input_length,size_t peak_index,int16_t best_correlation,bool active_speech,bool fast_mode,AudioMultiVector * output) const
```

Комментарий исходника

```
Checks the criteria for performing the time-stretching operation and,
if possible, performs the time-stretching.
```

<a id="sym-2007005"></a>

## webrtc::AccelerateFactory::AccelerateFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 70 · function

```
webrtc::AccelerateFactory::AccelerateFactory()
```

AST · строки 70–70

```
70 Пустое тело функции.
```

<a id="sym-2007006"></a>

## webrtc::AccelerateFactory::~AccelerateFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 71 · function

```
webrtc::AccelerateFactory::~AccelerateFactory()
```

AST · строки 71–71

```
71 Пустое тело функции.
```

<a id="sym-2007007"></a>

## webrtc::AccelerateFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/accelerate.h, строка 73 · prototype

```
Accelerate * webrtc::AccelerateFactory::Create(int sample_rate_hz,size_t num_channels,const BackgroundNoise & background_noise) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007008"></a>

## webrtc::AudioMultiVector::AudioMultiVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 28 · prototype

```
webrtc::AudioMultiVector::AudioMultiVector(size_t N)
```

Комментарий исходника

```
Creates an empty AudioMultiVector with `N` audio channels. `N` must be
larger than 0.
```

<a id="sym-2007009"></a>

## webrtc::AudioMultiVector::AudioMultiVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 32 · prototype

```
webrtc::AudioMultiVector::AudioMultiVector(size_t N,size_t initial_size)
```

Комментарий исходника

```
Creates an AudioMultiVector with `N` audio channels, each channel having
an initial size. `N` must be larger than 0.
```

<a id="sym-2007010"></a>

## webrtc::AudioMultiVector::~AudioMultiVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 34 · prototype

```
webrtc::AudioMultiVector::~AudioMultiVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007011"></a>

## webrtc::AudioMultiVector::AudioMultiVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 36 · prototype

```
webrtc::AudioMultiVector::AudioMultiVector(const AudioMultiVector &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007012"></a>

## webrtc::AudioMultiVector::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 37 · prototype

```
AudioMultiVector & webrtc::AudioMultiVector::operator =(const AudioMultiVector &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007013"></a>

## webrtc::AudioMultiVector::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 40 · prototype

```
void webrtc::AudioMultiVector::Clear()
```

Комментарий исходника

```
Deletes all values and make the vector empty.
```

<a id="sym-2007014"></a>

## webrtc::AudioMultiVector::Zeros

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 43 · prototype

```
void webrtc::AudioMultiVector::Zeros(size_t length)
```

Комментарий исходника

```
Clears the vector and inserts `length` zeros into each channel.
```

<a id="sym-2007015"></a>

## webrtc::AudioMultiVector::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 49 · prototype

```
void webrtc::AudioMultiVector::CopyTo(AudioMultiVector * copy_to) const
```

Комментарий исходника

```
Copies all values from this vector to `copy_to`. Any contents in `copy_to`
are deleted. After the operation is done, `copy_to` will be an exact
replica of this object. The source and the destination must have the same
number of channels.
```

<a id="sym-2007016"></a>

## webrtc::AudioMultiVector::PushBackInterleaved

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 55 · prototype

```
void webrtc::AudioMultiVector::PushBackInterleaved(rtc::ArrayView<const int16_t> append_this)
```

Комментарий исходника

```
Appends the contents of `append_this` to the end of this object. The array
is assumed to be channel-interleaved. The length must be an even multiple
of this object's number of channels. The length of this object is increased
with the length of the array divided by the number of channels.
```

<a id="sym-2007017"></a>

## webrtc::AudioMultiVector::PushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 59 · prototype

```
void webrtc::AudioMultiVector::PushBack(const AudioMultiVector & append_this)
```

Комментарий исходника

```
Appends the contents of AudioMultiVector `append_this` to this object. The
length of this object is increased with the length of `append_this`.
```

<a id="sym-2007018"></a>

## webrtc::AudioMultiVector::PushBackFromIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 64 · prototype

```
void webrtc::AudioMultiVector::PushBackFromIndex(const AudioMultiVector & append_this,size_t index)
```

Комментарий исходника

```
Appends the contents of AudioMultiVector `append_this` to this object,
taken from `index` up until the end of `append_this`. The length of this
object is increased.
```

<a id="sym-2007019"></a>

## webrtc::AudioMultiVector::PopFront

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 69 · prototype

```
void webrtc::AudioMultiVector::PopFront(size_t length)
```

Комментарий исходника

```
Removes `length` elements from the beginning of this object, from each
channel.
```

<a id="sym-2007020"></a>

## webrtc::AudioMultiVector::PopBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 73 · prototype

```
void webrtc::AudioMultiVector::PopBack(size_t length)
```

Комментарий исходника

```
Removes `length` elements from the end of this object, from each
channel.
```

<a id="sym-2007021"></a>

## webrtc::AudioMultiVector::ReadInterleaved

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 80 · prototype

```
size_t webrtc::AudioMultiVector::ReadInterleaved(size_t length,int16_t * destination) const
```

Комментарий исходника

```
Reads `length` samples from each channel and writes them interleaved to
`destination`. The total number of elements written to `destination` is
returned, i.e., `length` * number of channels. If the AudioMultiVector
contains less than `length` samples per channel, this is reflected in the
return value.
```

<a id="sym-2007022"></a>

## webrtc::AudioMultiVector::ReadInterleavedFromIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 84 · prototype

```
size_t webrtc::AudioMultiVector::ReadInterleavedFromIndex(size_t start_index,size_t length,int16_t * destination) const
```

Комментарий исходника

```
Like ReadInterleaved() above, but reads from `start_index` instead of from
the beginning.
```

<a id="sym-2007023"></a>

## webrtc::AudioMultiVector::ReadInterleavedFromEnd

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 90 · prototype

```
size_t webrtc::AudioMultiVector::ReadInterleavedFromEnd(size_t length,int16_t * destination) const
```

Комментарий исходника

```
Like ReadInterleaved() above, but reads from the end instead of from
the beginning.
```

<a id="sym-2007024"></a>

## webrtc::AudioMultiVector::OverwriteAt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 100 · prototype

```
void webrtc::AudioMultiVector::OverwriteAt(const AudioMultiVector & insert_this,size_t length,size_t position)
```

Комментарий исходника

```
Overwrites each channel in this AudioMultiVector with values taken from
`insert_this`. The values are taken from the beginning of `insert_this` and
are inserted starting at `position`. `length` values are written into each
channel. If `length` and `position` are selected such that the new data
extends beyond the end of the current AudioVector, the vector is extended
to accommodate the new data. `length` is limited to the length of
`insert_this`.
```

<a id="sym-2007025"></a>

## webrtc::AudioMultiVector::CrossFade

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 107 · prototype

```
void webrtc::AudioMultiVector::CrossFade(const AudioMultiVector & append_this,size_t fade_length)
```

Комментарий исходника

```
Appends `append_this` to the end of the current vector. Lets the two
vectors overlap by `fade_length` samples (per channel), and cross-fade
linearly in this region.
```

<a id="sym-2007026"></a>

## webrtc::AudioMultiVector::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 111 · prototype

```
size_t webrtc::AudioMultiVector::Channels() const
```

Комментарий исходника

```
Returns the number of channels.
```

<a id="sym-2007027"></a>

## webrtc::AudioMultiVector::Size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 114 · prototype

```
size_t webrtc::AudioMultiVector::Size() const
```

Комментарий исходника

```
Returns the number of elements per channel in this AudioMultiVector.
```

<a id="sym-2007028"></a>

## webrtc::AudioMultiVector::AssertSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 118 · prototype

```
void webrtc::AudioMultiVector::AssertSize(size_t required_size)
```

Комментарий исходника

```
Verify that each channel can hold at least `required_size` elements. If
not, extend accordingly.
```

<a id="sym-2007029"></a>

## webrtc::AudioMultiVector::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 120 · prototype

```
bool webrtc::AudioMultiVector::Empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007030"></a>

## webrtc::AudioMultiVector::CopyChannel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 125 · prototype

```
void webrtc::AudioMultiVector::CopyChannel(size_t from_channel,size_t to_channel)
```

Комментарий исходника

```
Copies the data between two channels in the AudioMultiVector. The method
does not add any new channel. Thus, `from_channel` and `to_channel` must
both be valid channel numbers.
```

<a id="sym-2007031"></a>

## webrtc::AudioMultiVector::operator []

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 129 · prototype

```
const AudioVector & webrtc::AudioMultiVector::operator [](size_t index) const
```

Комментарий исходника

```
Accesses and modifies a channel (i.e., an AudioVector object) of this
AudioMultiVector.
```

<a id="sym-2007032"></a>

## webrtc::AudioMultiVector::operator []

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_multi_vector.h, строка 130 · prototype

```
AudioVector & webrtc::AudioMultiVector::operator [](size_t index)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007033"></a>

## webrtc::AudioVector::AudioVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 26 · prototype

```
webrtc::AudioVector::AudioVector()
```

Комментарий исходника

```
Creates an empty AudioVector.
```

<a id="sym-2007034"></a>

## webrtc::AudioVector::AudioVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 29 · prototype

```
webrtc::AudioVector::AudioVector(size_t initial_size)
```

Комментарий исходника

```
Creates an AudioVector with an initial size.
```

<a id="sym-2007035"></a>

## webrtc::AudioVector::~AudioVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 31 · prototype

```
webrtc::AudioVector::~AudioVector()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007036"></a>

## webrtc::AudioVector::AudioVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 33 · prototype

```
webrtc::AudioVector::AudioVector(const AudioVector &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007037"></a>

## webrtc::AudioVector::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 34 · prototype

```
AudioVector & webrtc::AudioVector::operator =(const AudioVector &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007038"></a>

## webrtc::AudioVector::Clear

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 37 · prototype

```
void webrtc::AudioVector::Clear()
```

Комментарий исходника

```
Deletes all values and make the vector empty.
```

<a id="sym-2007039"></a>

## webrtc::AudioVector::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 42 · prototype

```
void webrtc::AudioVector::CopyTo(AudioVector * copy_to) const
```

Комментарий исходника

```
Copies all values from this vector to `copy_to`. Any contents in `copy_to`
are deleted before the copy operation. After the operation is done,
`copy_to` will be an exact replica of this object.
```

<a id="sym-2007040"></a>

## webrtc::AudioVector::CopyTo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 45 · prototype

```
void webrtc::AudioVector::CopyTo(size_t length,size_t position,int16_t * copy_to) const
```

Комментарий исходника

```
Copies `length` values from `position` in this vector to `copy_to`.
```

<a id="sym-2007041"></a>

## webrtc::AudioVector::PushFront

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 49 · prototype

```
void webrtc::AudioVector::PushFront(const AudioVector & prepend_this)
```

Комментарий исходника

```
Prepends the contents of AudioVector `prepend_this` to this object. The
length of this object is increased with the length of `prepend_this`.
```

<a id="sym-2007042"></a>

## webrtc::AudioVector::PushFront

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 53 · prototype

```
void webrtc::AudioVector::PushFront(const int16_t * prepend_this,size_t length)
```

Комментарий исходника

```
Same as above, but with an array `prepend_this` with `length` elements as
source.
```

<a id="sym-2007043"></a>

## webrtc::AudioVector::PushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 56 · prototype

```
void webrtc::AudioVector::PushBack(const AudioVector & append_this)
```

Комментарий исходника

```
Same as PushFront but will append to the end of this object.
```

<a id="sym-2007044"></a>

## webrtc::AudioVector::PushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 60 · prototype

```
void webrtc::AudioVector::PushBack(const AudioVector & append_this,size_t length,size_t position)
```

Комментарий исходника

```
Appends a segment of `append_this` to the end of this object. The segment
starts from `position` and has `length` samples.
```

<a id="sym-2007045"></a>

## webrtc::AudioVector::PushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 65 · prototype

```
void webrtc::AudioVector::PushBack(const int16_t * append_this,size_t length)
```

Комментарий исходника

```
Same as PushFront but will append to the end of this object.
```

<a id="sym-2007046"></a>

## webrtc::AudioVector::PopFront

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 68 · prototype

```
void webrtc::AudioVector::PopFront(size_t length)
```

Комментарий исходника

```
Removes `length` elements from the beginning of this object.
```

<a id="sym-2007047"></a>

## webrtc::AudioVector::PopBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 71 · prototype

```
void webrtc::AudioVector::PopBack(size_t length)
```

Комментарий исходника

```
Removes `length` elements from the end of this object.
```

<a id="sym-2007048"></a>

## webrtc::AudioVector::Extend

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 75 · prototype

```
void webrtc::AudioVector::Extend(size_t extra_length)
```

Комментарий исходника

```
Extends this object with `extra_length` elements at the end. The new
elements are initialized to zero.
```

<a id="sym-2007049"></a>

## webrtc::AudioVector::InsertAt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 81 · prototype

```
void webrtc::AudioVector::InsertAt(const int16_t * insert_this,size_t length,size_t position)
```

Комментарий исходника

```
Inserts `length` elements taken from the array `insert_this` and insert
them at `position`. The length of the AudioVector is increased by `length`.
`position` = 0 means that the new values are prepended to the vector.
`position` = Size() means that the new values are appended to the vector.
```

<a id="sym-2007050"></a>

## webrtc::AudioVector::InsertZerosAt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 86 · prototype

```
void webrtc::AudioVector::InsertZerosAt(size_t length,size_t position)
```

Комментарий исходника

```
Like InsertAt, but inserts `length` zero elements at `position`.
```

<a id="sym-2007051"></a>

## webrtc::AudioVector::OverwriteAt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 93 · prototype

```
void webrtc::AudioVector::OverwriteAt(const AudioVector & insert_this,size_t length,size_t position)
```

Комментарий исходника

```
Overwrites `length` elements of this AudioVector starting from `position`
with first values in `AudioVector`. The definition of `position`
is the same as for InsertAt(). If `length` and `position` are selected
such that the new data extends beyond the end of the current AudioVector,
the vector is extended to accommodate the new data.
```

<a id="sym-2007052"></a>

## webrtc::AudioVector::OverwriteAt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 102 · prototype

```
void webrtc::AudioVector::OverwriteAt(const int16_t * insert_this,size_t length,size_t position)
```

Комментарий исходника

```
Overwrites `length` elements of this AudioVector with values taken from the
array `insert_this`, starting at `position`. The definition of `position`
is the same as for InsertAt(). If `length` and `position` are selected
such that the new data extends beyond the end of the current AudioVector,
the vector is extended to accommodate the new data.
```

<a id="sym-2007053"></a>

## webrtc::AudioVector::CrossFade

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 109 · prototype

```
void webrtc::AudioVector::CrossFade(const AudioVector & append_this,size_t fade_length)
```

Комментарий исходника

```
Appends `append_this` to the end of the current vector. Lets the two
vectors overlap by `fade_length` samples, and cross-fade linearly in this
region.
```

<a id="sym-2007054"></a>

## webrtc::AudioVector::Size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 112 · prototype

```
size_t webrtc::AudioVector::Size() const
```

Комментарий исходника

```
Returns the number of elements in this AudioVector.
```

<a id="sym-2007055"></a>

## webrtc::AudioVector::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 115 · prototype

```
bool webrtc::AudioVector::Empty() const
```

Комментарий исходника

```
Returns true if this AudioVector is empty.
```

<a id="sym-2007056"></a>

## webrtc::AudioVector::operator []

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 118 · function

```
const int16_t & webrtc::AudioVector::operator [](size_t index) const
```

Границы Ctags · строки 118–120

```
119 Возвращает array_[WrapIndex(index, begin_index_, capacity_)]
```

<a id="sym-2007057"></a>

## webrtc::AudioVector::operator []

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 122 · function

```
int16_t & webrtc::AudioVector::operator [](size_t index)
```

Границы Ctags · строки 122–124

```
123 Возвращает array_[WrapIndex(index, begin_index_, capacity_)]
```

<a id="sym-2007058"></a>

## webrtc::AudioVector::WrapIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 131 · function

```
size_t webrtc::AudioVector::WrapIndex(size_t index,size_t begin_index,size_t capacity)
```

AST · строки 131–143

```
134 Вызывает RTC_DCHECK_LT(index, capacity)
135 Вызывает RTC_DCHECK_LT(begin_index, capacity)
136 Объявляет — size_t ix = begin_index + index;
137 Вызывает RTC_DCHECK_GE(ix, index)
138 Если (ix >= capacity)
139   Обновляет ix операцией -= с capacity
141 Вызывает RTC_DCHECK_LT(ix, capacity)
142 Возвращает ix
```

<a id="sym-2007059"></a>

## webrtc::AudioVector::Reserve

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 145 · prototype

```
void webrtc::AudioVector::Reserve(size_t n)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007060"></a>

## webrtc::AudioVector::InsertByPushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 147 · prototype

```
void webrtc::AudioVector::InsertByPushBack(const int16_t * insert_this,size_t length,size_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007061"></a>

## webrtc::AudioVector::InsertByPushFront

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 151 · prototype

```
void webrtc::AudioVector::InsertByPushFront(const int16_t * insert_this,size_t length,size_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007062"></a>

## webrtc::AudioVector::InsertZerosByPushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 155 · prototype

```
void webrtc::AudioVector::InsertZerosByPushBack(size_t length,size_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007063"></a>

## webrtc::AudioVector::InsertZerosByPushFront

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/audio_vector.h, строка 157 · prototype

```
void webrtc::AudioVector::InsertZerosByPushFront(size_t length,size_t position)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007064"></a>

## webrtc::BackgroundNoise::BackgroundNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 33 · prototype

```
webrtc::BackgroundNoise::BackgroundNoise(size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007065"></a>

## webrtc::BackgroundNoise::~BackgroundNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 34 · prototype

```
webrtc::BackgroundNoise::~BackgroundNoise()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007066"></a>

## webrtc::BackgroundNoise::BackgroundNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 36 · prototype

```
webrtc::BackgroundNoise::BackgroundNoise(const BackgroundNoise &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007067"></a>

## webrtc::BackgroundNoise::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 37 · prototype

```
BackgroundNoise & webrtc::BackgroundNoise::operator =(const BackgroundNoise &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007068"></a>

## webrtc::BackgroundNoise::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 39 · prototype

```
void webrtc::BackgroundNoise::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007069"></a>

## webrtc::BackgroundNoise::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 44 · prototype

```
bool webrtc::BackgroundNoise::Update(const AudioMultiVector & sync_buffer,const PostDecodeVad & vad)
```

Комментарий исходника

```
Updates the parameter estimates based on the signal currently in the
`sync_buffer`, and on the latest decision in `vad` if it is running.
Returns true if the filter parameters are updated.
```

<a id="sym-2007070"></a>

## webrtc::BackgroundNoise::GenerateBackgroundNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 48 · prototype

```
void webrtc::BackgroundNoise::GenerateBackgroundNoise(rtc::ArrayView<const int16_t> random_vector,size_t channel,int mute_slope,bool too_many_expands,size_t num_noise_samples,int16_t * buffer)
```

Комментарий исходника

```
Generates background noise given a random vector and writes the output to
`buffer`.
```

<a id="sym-2007071"></a>

## webrtc::BackgroundNoise::Energy

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 56 · prototype

```
int32_t webrtc::BackgroundNoise::Energy(size_t channel) const
```

Комментарий исходника

```
Returns `energy_` for `channel`.
```

<a id="sym-2007072"></a>

## webrtc::BackgroundNoise::SetMuteFactor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 59 · prototype

```
void webrtc::BackgroundNoise::SetMuteFactor(size_t channel,int16_t value)
```

Комментарий исходника

```
Sets the value of `mute_factor_` for `channel` to `value`.
```

<a id="sym-2007073"></a>

## webrtc::BackgroundNoise::MuteFactor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 62 · prototype

```
int16_t webrtc::BackgroundNoise::MuteFactor(size_t channel) const
```

Комментарий исходника

```
Returns `mute_factor_` for `channel`.
```

<a id="sym-2007074"></a>

## webrtc::BackgroundNoise::Filter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 65 · prototype

```
const int16_t * webrtc::BackgroundNoise::Filter(size_t channel) const
```

Комментарий исходника

```
Returns a pointer to `filter_` for `channel`.
```

<a id="sym-2007075"></a>

## webrtc::BackgroundNoise::FilterState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 68 · prototype

```
const int16_t * webrtc::BackgroundNoise::FilterState(size_t channel) const
```

Комментарий исходника

```
Returns a pointer to `filter_state_` for `channel`.
```

<a id="sym-2007076"></a>

## webrtc::BackgroundNoise::SetFilterState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 72 · prototype

```
void webrtc::BackgroundNoise::SetFilterState(size_t channel,rtc::ArrayView<const int16_t> input)
```

Комментарий исходника

```
Copies `input` to the filter state. Will not copy more than `kMaxLpcOrder`
elements.
```

<a id="sym-2007077"></a>

## webrtc::BackgroundNoise::Scale

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 75 · prototype

```
int16_t webrtc::BackgroundNoise::Scale(size_t channel) const
```

Комментарий исходника

```
Returns `scale_` for `channel`.
```

<a id="sym-2007078"></a>

## webrtc::BackgroundNoise::ScaleShift

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 78 · prototype

```
int16_t webrtc::BackgroundNoise::ScaleShift(size_t channel) const
```

Комментарий исходника

```
Returns `scale_shift_` for `channel`.
```

<a id="sym-2007079"></a>

## webrtc::BackgroundNoise::initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 81 · function

```
bool webrtc::BackgroundNoise::initialized() const
```

AST · строки 81–81

```
81 Возвращает initialized_
```

<a id="sym-2007080"></a>

## webrtc::BackgroundNoise::ChannelParameters::ChannelParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 92 · function

```
webrtc::BackgroundNoise::ChannelParameters::ChannelParameters()
```

Передаёт управление Reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 92–92

```
92 Вызывает Reset()
```

<a id="sym-2007081"></a>

## webrtc::BackgroundNoise::ChannelParameters::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 94 · function

```
void webrtc::BackgroundNoise::ChannelParameters::Reset()
```

AST · строки 94–105

```
95 Записывает в energy значение 2500
96 Записывает в max_energy значение 0
97 Записывает в energy_update_threshold значение 500000
98 Записывает в low_energy_update_threshold значение 0
99 Вызывает memset(filter_state, 0, sizeof(filter_state))
100 Вызывает memset(filter, 0, sizeof(filter))
101 Записывает в filter[0] значение 4096
102 Записывает в mute_factor значение 0
103 Записывает в scale значение 20000
104 Записывает в scale_shift значение 24
```

<a id="sym-2007082"></a>

## webrtc::BackgroundNoise::CalculateAutoCorrelation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 118 · prototype

```
int32_t webrtc::BackgroundNoise::CalculateAutoCorrelation(const int16_t * signal,size_t length,int32_t * auto_correlation) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007083"></a>

## webrtc::BackgroundNoise::IncrementEnergyThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 123 · prototype

```
void webrtc::BackgroundNoise::IncrementEnergyThreshold(size_t channel,int32_t sample_energy)
```

Комментарий исходника

```
Increments the energy threshold by a factor 1 + `kThresholdIncrement`.
```

<a id="sym-2007084"></a>

## webrtc::BackgroundNoise::SaveParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/background_noise.h, строка 126 · prototype

```
void webrtc::BackgroundNoise::SaveParameters(size_t channel,const int16_t * lpc_coefficients,const int16_t * filter_state,int32_t sample_energy,int32_t residual_energy)
```

Комментарий исходника

```
Updates the filter parameters.
```

<a id="sym-2007085"></a>

## webrtc::BufferLevelFilter::BufferLevelFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 21 · prototype

```
webrtc::BufferLevelFilter::BufferLevelFilter()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007086"></a>

## webrtc::BufferLevelFilter::~BufferLevelFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 22 · function

```
webrtc::BufferLevelFilter::~BufferLevelFilter()
```

AST · строки 22–22

```
22 Пустое тело функции.
```

<a id="sym-2007087"></a>

## webrtc::BufferLevelFilter::BufferLevelFilter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 24 · prototype

```
webrtc::BufferLevelFilter::BufferLevelFilter(const BufferLevelFilter &)
```

Явное объявление · строки 24–24

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007088"></a>

## webrtc::BufferLevelFilter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 25 · prototype

```
BufferLevelFilter & webrtc::BufferLevelFilter::operator =(const BufferLevelFilter &)
```

Явное объявление · строки 25–25

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007089"></a>

## webrtc::BufferLevelFilter::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 27 · prototype

```
void webrtc::BufferLevelFilter::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007090"></a>

## webrtc::BufferLevelFilter::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 32 · prototype

```
void webrtc::BufferLevelFilter::Update(size_t buffer_size_samples,int time_stretched_samples)
```

Комментарий исходника

```
Updates the filter. Current buffer size is `buffer_size_samples`.
`time_stretched_samples` is subtracted from the filtered value (thus
bypassing the filter operation).
```

<a id="sym-2007091"></a>

## webrtc::BufferLevelFilter::SetFilteredBufferLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 37 · prototype

```
void webrtc::BufferLevelFilter::SetFilteredBufferLevel(int buffer_size_samples)
```

Комментарий исходника

```
Set the filtered buffer level to a particular value directly. This should
only be used in case of large changes in buffer size, such as buffer
flushes.
```

<a id="sym-2007092"></a>

## webrtc::BufferLevelFilter::SetTargetBufferLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 40 · prototype

```
void webrtc::BufferLevelFilter::SetTargetBufferLevel(int target_buffer_level_ms)
```

Комментарий исходника

```
The target level is used to select the appropriate filter coefficient.
```

<a id="sym-2007093"></a>

## webrtc::BufferLevelFilter::filtered_current_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/buffer_level_filter.h, строка 43 · function

```
int webrtc::BufferLevelFilter::filtered_current_level() const
```

AST · строки 43–46

```
45 Возвращает (int64_t{filtered_current_level_} + (1 << 7)) >> 8
```

<a id="sym-2007094"></a>

## webrtc::ComfortNoise::ComfortNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 34 · function

```
webrtc::ComfortNoise::ComfortNoise(int fs_hz,DecoderDatabase * decoder_database,SyncBuffer * sync_buffer)
```

AST · строки 34–41

```
37 Инициализирует — : fs_hz_(fs_hz), first_call_(true), overlap_length_(5 * fs_hz_ / 8000), decoder_database_(decoder_database), sync_buffer_(sync_buffer)
41 Пустое тело функции.
```

<a id="sym-2007095"></a>

## webrtc::ComfortNoise::ComfortNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 43 · prototype

```
webrtc::ComfortNoise::ComfortNoise(const ComfortNoise &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007096"></a>

## webrtc::ComfortNoise::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 44 · prototype

```
ComfortNoise & webrtc::ComfortNoise::operator =(const ComfortNoise &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007097"></a>

## webrtc::ComfortNoise::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 47 · prototype

```
void webrtc::ComfortNoise::Reset()
```

Комментарий исходника

```
Resets the state. Should be called before each new comfort noise period.
```

<a id="sym-2007098"></a>

## webrtc::ComfortNoise::UpdateParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 50 · prototype

```
int webrtc::ComfortNoise::UpdateParameters(const Packet & packet)
```

Комментарий исходника

```
Update the comfort noise generator with the parameters in `packet`.
```

<a id="sym-2007099"></a>

## webrtc::ComfortNoise::Generate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 56 · prototype

```
int webrtc::ComfortNoise::Generate(size_t requested_length,AudioMultiVector * output)
```

Комментарий исходника

```
Generates `requested_length` samples of comfort noise and writes to
`output`. If this is the first in call after Reset (or first after creating
the object), it will also mix in comfort noise at the end of the
SyncBuffer object provided in the constructor.
```

<a id="sym-2007100"></a>

## webrtc::ComfortNoise::internal_error_code

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/comfort_noise.h, строка 60 · function

```
int webrtc::ComfortNoise::internal_error_code()
```

AST · строки 60–60

```
60 Возвращает internal_error_code_
```

<a id="sym-2007101"></a>

## webrtc::CrossCorrelationWithAutoShift

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/cross_correlation.h, строка 42 · prototype

```
int webrtc::CrossCorrelationWithAutoShift(const int16_t * sequence_1,const int16_t * sequence_2,size_t sequence_1_length,size_t cross_correlation_length,int cross_correlation_step,int32_t * cross_correlation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007102"></a>

## webrtc::DecisionLogic::DecisionLogic

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 29 · prototype

```
webrtc::DecisionLogic::DecisionLogic(NetEqController::Config config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007103"></a>

## webrtc::DecisionLogic::DecisionLogic

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 30 · prototype

```
webrtc::DecisionLogic::DecisionLogic(NetEqController::Config config,std::unique_ptr<DelayManager> delay_manager,std::unique_ptr<BufferLevelFilter> buffer_level_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007104"></a>

## webrtc::DecisionLogic::DecisionLogic

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 36 · prototype

```
webrtc::DecisionLogic::DecisionLogic(const DecisionLogic &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007105"></a>

## webrtc::DecisionLogic::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 37 · prototype

```
DecisionLogic & webrtc::DecisionLogic::operator =(const DecisionLogic &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007106"></a>

## webrtc::DecisionLogic::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 40 · function

```
void webrtc::DecisionLogic::Reset()
```

AST · строки 40–40

```
40 Пустое тело функции.
```

<a id="sym-2007107"></a>

## webrtc::DecisionLogic::SoftReset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 43 · prototype

```
void webrtc::DecisionLogic::SoftReset()
```

Комментарий исходника

```
Resets parts of the state. Typically done when switching codecs.
```

<a id="sym-2007108"></a>

## webrtc::DecisionLogic::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 46 · prototype

```
void webrtc::DecisionLogic::SetSampleRate(int fs_hz,size_t output_size_samples)
```

Комментарий исходника

```
Sets the sample rate and the output block size.
```

<a id="sym-2007109"></a>

## webrtc::DecisionLogic::GetDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 58 · prototype

```
NetEq::Operation webrtc::DecisionLogic::GetDecision(const NetEqController::NetEqStatus & status,bool * reset_decoder)
```

Комментарий исходника

```
Given info about the latest received packet, and current jitter buffer
status, returns the operation. `target_timestamp` and `expand_mutefactor`
are provided for reference. `last_packet_samples` is the number of samples
obtained from the last decoded frame. If there is a packet available, it
should be supplied in `packet`; otherwise it should be NULL. The mode
resulting from the last call to NetEqImpl::GetAudio is supplied in
`last_mode`. If there is a DTMF event to play, `play_dtmf` should be set to
true. The output variable `reset_decoder` will be set to true if a reset is
required; otherwise it is left unchanged (i.e., it can remain true if it
was true before the call).
```

<a id="sym-2007110"></a>

## webrtc::DecisionLogic::CngRfc3389On

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 62 · function

```
bool webrtc::DecisionLogic::CngRfc3389On() const
```

Результат определяет оператор == для левого операнда cng_state_ и правого операнда kCngRfc3389On.

AST · строки 62–62

```
62 Возвращает cng_state_ == kCngRfc3389On
```

<a id="sym-2007111"></a>

## webrtc::DecisionLogic::CngOff

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 63 · function

```
bool webrtc::DecisionLogic::CngOff() const
```

Результат определяет оператор == для левого операнда cng_state_ и правого операнда kCngOff.

AST · строки 63–63

```
63 Возвращает cng_state_ == kCngOff
```

<a id="sym-2007112"></a>

## webrtc::DecisionLogic::SetCngOff

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 66 · function

```
void webrtc::DecisionLogic::SetCngOff()
```

Выполняет присваивание cng_state_ из kCngOff. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 66–66

```
66 Записывает в cng_state_ значение kCngOff
```

<a id="sym-2007113"></a>

## webrtc::DecisionLogic::ExpandDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 68 · function

```
void webrtc::DecisionLogic::ExpandDecision(NetEq::Operation operation)
```

AST · строки 68–68

```
68 Пустое тело функции.
```

<a id="sym-2007114"></a>

## webrtc::DecisionLogic::AddSampleMemory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 71 · function

```
void webrtc::DecisionLogic::AddSampleMemory(int32_t value)
```

AST · строки 71–71

```
71 Обновляет sample_memory_ операцией += с value
```

<a id="sym-2007115"></a>

## webrtc::DecisionLogic::TargetLevelMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 73 · prototype

```
int webrtc::DecisionLogic::TargetLevelMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007116"></a>

## webrtc::DecisionLogic::UnlimitedTargetLevelMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 75 · prototype

```
int webrtc::DecisionLogic::UnlimitedTargetLevelMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007117"></a>

## webrtc::DecisionLogic::PacketArrived

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 77 · prototype

```
absl::optional<int> webrtc::DecisionLogic::PacketArrived(int fs_hz,bool should_update_stats,const PacketArrivedInfo & info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007118"></a>

## webrtc::DecisionLogic::RegisterEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 81 · function

```
void webrtc::DecisionLogic::RegisterEmptyPacket()
```

AST · строки 81–81

```
81 Пустое тело функции.
```

<a id="sym-2007119"></a>

## webrtc::DecisionLogic::NotifyMutedState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 83 · prototype

```
void webrtc::DecisionLogic::NotifyMutedState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007120"></a>

## webrtc::DecisionLogic::SetMaximumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 85 · function

```
bool webrtc::DecisionLogic::SetMaximumDelay(int delay_ms)
```

Возвращает результат delay_manager_->SetMaximumDelay с аргументами delay_ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 85–87

```
86 Возвращает delay_manager_->SetMaximumDelay(delay_ms)
```

<a id="sym-2007121"></a>

## webrtc::DecisionLogic::SetMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 88 · function

```
bool webrtc::DecisionLogic::SetMinimumDelay(int delay_ms)
```

Возвращает результат delay_manager_->SetMinimumDelay с аргументами delay_ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 88–90

```
89 Возвращает delay_manager_->SetMinimumDelay(delay_ms)
```

<a id="sym-2007122"></a>

## webrtc::DecisionLogic::SetBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 91 · function

```
bool webrtc::DecisionLogic::SetBaseMinimumDelay(int delay_ms)
```

Возвращает результат delay_manager_->SetBaseMinimumDelay с аргументами delay_ms. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 91–93

```
92 Возвращает delay_manager_->SetBaseMinimumDelay(delay_ms)
```

<a id="sym-2007123"></a>

## webrtc::DecisionLogic::GetBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 94 · function

```
int webrtc::DecisionLogic::GetBaseMinimumDelay() const
```

Возвращает результат delay_manager_->GetBaseMinimumDelay без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 94–96

```
95 Возвращает delay_manager_->GetBaseMinimumDelay()
```

<a id="sym-2007124"></a>

## webrtc::DecisionLogic::PeakFound

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 97 · function

```
bool webrtc::DecisionLogic::PeakFound() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 97–97

```
97 Возвращает false
```

<a id="sym-2007125"></a>

## webrtc::DecisionLogic::GetFilteredBufferLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 99 · prototype

```
int webrtc::DecisionLogic::GetFilteredBufferLevel() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007126"></a>

## webrtc::DecisionLogic::set_sample_memory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 102 · function

```
void webrtc::DecisionLogic::set_sample_memory(int32_t value)
```

Выполняет присваивание sample_memory_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 102–102

```
102 Записывает в sample_memory_ значение value
```

<a id="sym-2007127"></a>

## webrtc::DecisionLogic::noise_fast_forward

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 103 · function

```
size_t webrtc::DecisionLogic::noise_fast_forward() const
```

AST · строки 103–103

```
103 Возвращает noise_fast_forward_
```

<a id="sym-2007128"></a>

## webrtc::DecisionLogic::packet_length_samples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 104 · function

```
size_t webrtc::DecisionLogic::packet_length_samples() const
```

AST · строки 104–106

```
105 Возвращает packet_length_samples_
```

<a id="sym-2007129"></a>

## webrtc::DecisionLogic::set_packet_length_samples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 107 · function

```
void webrtc::DecisionLogic::set_packet_length_samples(size_t value)
```

Выполняет присваивание packet_length_samples_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 107–109

```
108 Записывает в packet_length_samples_ значение value
```

<a id="sym-2007130"></a>

## webrtc::DecisionLogic::set_prev_time_scale

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 110 · function

```
void webrtc::DecisionLogic::set_prev_time_scale(bool value)
```

Выполняет присваивание prev_time_scale_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 110–110

```
110 Записывает в prev_time_scale_ значение value
```

<a id="sym-2007131"></a>

## webrtc::DecisionLogic::FilterBufferLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 120 · prototype

```
void webrtc::DecisionLogic::FilterBufferLevel(size_t buffer_size_samples)
```

Комментарий исходника

```
Updates the `buffer_level_filter_` with the current buffer level
`buffer_size_samples`.
```

<a id="sym-2007132"></a>

## webrtc::DecisionLogic::CngOperation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 124 · prototype

```
NetEq::Operation webrtc::DecisionLogic::CngOperation(NetEqController::NetEqStatus status)
```

Комментарий исходника

```
Returns the operation given that the next available packet is a comfort
noise payload (RFC 3389 only, not codec-internal).
```

<a id="sym-2007133"></a>

## webrtc::DecisionLogic::NoPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 128 · prototype

```
NetEq::Operation webrtc::DecisionLogic::NoPacket(NetEqController::NetEqStatus status)
```

Комментарий исходника

```
Returns the operation given that no packets are available (except maybe
a DTMF event, flagged by setting `play_dtmf` true).
```

<a id="sym-2007134"></a>

## webrtc::DecisionLogic::ExpectedPacketAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 131 · prototype

```
NetEq::Operation webrtc::DecisionLogic::ExpectedPacketAvailable(NetEqController::NetEqStatus status)
```

Комментарий исходника

```
Returns the operation to do given that the expected packet is available.
```

<a id="sym-2007135"></a>

## webrtc::DecisionLogic::FuturePacketAvailable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 136 · prototype

```
NetEq::Operation webrtc::DecisionLogic::FuturePacketAvailable(NetEqController::NetEqStatus status)
```

Комментарий исходника

```
Returns the operation to do given that the expected packet is not
available, but a packet further into the future is at hand.
```

<a id="sym-2007136"></a>

## webrtc::DecisionLogic::TimescaleAllowed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 141 · function

```
bool webrtc::DecisionLogic::TimescaleAllowed() const
```

AST · строки 141–143

```
142 Возвращает !timescale_countdown_ || timescale_countdown_->Finished()
```

<a id="sym-2007137"></a>

## webrtc::DecisionLogic::UnderTargetLevel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 146 · prototype

```
bool webrtc::DecisionLogic::UnderTargetLevel() const
```

Комментарий исходника

```
Checks if the current (filtered) buffer level is under the target level.
```

<a id="sym-2007138"></a>

## webrtc::DecisionLogic::ReinitAfterExpands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 150 · prototype

```
bool webrtc::DecisionLogic::ReinitAfterExpands(uint32_t timestamp_leap) const
```

Комментарий исходника

```
Checks if `timestamp_leap` is so long into the future that a reset due
to exceeding kReinitAfterExpands will be done.
```

<a id="sym-2007139"></a>

## webrtc::DecisionLogic::PacketTooEarly

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 155 · prototype

```
bool webrtc::DecisionLogic::PacketTooEarly(uint32_t timestamp_leap) const
```

Комментарий исходника

```
Checks if we still have not done enough expands to cover the distance from
the last decoded packet to the next available packet, the distance beeing
conveyed in `timestamp_leap`.
```

<a id="sym-2007140"></a>

## webrtc::DecisionLogic::MaxWaitForPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 157 · prototype

```
bool webrtc::DecisionLogic::MaxWaitForPacket() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007141"></a>

## webrtc::DecisionLogic::ShouldContinueExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 159 · prototype

```
bool webrtc::DecisionLogic::ShouldContinueExpand(NetEqController::NetEqStatus status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007142"></a>

## webrtc::DecisionLogic::GetNextPacketDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 161 · prototype

```
int webrtc::DecisionLogic::GetNextPacketDelayMs(NetEqController::NetEqStatus status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007143"></a>

## webrtc::DecisionLogic::GetPlayoutDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 162 · prototype

```
int webrtc::DecisionLogic::GetPlayoutDelayMs(NetEqController::NetEqStatus status) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007144"></a>

## webrtc::DecisionLogic::LowThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 164 · prototype

```
int webrtc::DecisionLogic::LowThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007145"></a>

## webrtc::DecisionLogic::HighThreshold

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 165 · prototype

```
int webrtc::DecisionLogic::HighThreshold() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007146"></a>

## webrtc::DecisionLogic::LowThresholdCng

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 166 · prototype

```
int webrtc::DecisionLogic::LowThresholdCng() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007147"></a>

## webrtc::DecisionLogic::HighThresholdCng

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 167 · prototype

```
int webrtc::DecisionLogic::HighThresholdCng() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007148"></a>

## webrtc::DecisionLogic::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decision_logic.h, строка 172 · prototype

```
webrtc::DecisionLogic::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007149"></a>

## webrtc::DecoderDatabase::DecoderInfo::DecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 42 · prototype

```
webrtc::DecoderDatabase::DecoderInfo::DecoderInfo(const SdpAudioFormat & audio_format,absl::optional<AudioCodecPairId> codec_pair_id,AudioDecoderFactory * factory,absl::string_view codec_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007150"></a>

## webrtc::DecoderDatabase::DecoderInfo::DecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 46 · prototype

```
webrtc::DecoderDatabase::DecoderInfo::DecoderInfo(const SdpAudioFormat & audio_format,absl::optional<AudioCodecPairId> codec_pair_id,AudioDecoderFactory * factory=nullptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007151"></a>

## webrtc::DecoderDatabase::DecoderInfo::DecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 49 · prototype

```
webrtc::DecoderDatabase::DecoderInfo::DecoderInfo(DecoderInfo &&)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007152"></a>

## webrtc::DecoderDatabase::DecoderInfo::~DecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 50 · prototype

```
webrtc::DecoderDatabase::DecoderInfo::~DecoderInfo()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007153"></a>

## webrtc::DecoderDatabase::DecoderInfo::GetDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 53 · prototype

```
AudioDecoder * webrtc::DecoderDatabase::DecoderInfo::GetDecoder() const
```

Комментарий исходника

```
Get the AudioDecoder object, creating it first if necessary.
```

<a id="sym-2007154"></a>

## webrtc::DecoderDatabase::DecoderInfo::DropDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 57 · function

```
void webrtc::DecoderDatabase::DecoderInfo::DropDecoder() const
```

Передаёт управление decoder_.reset без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 57–57

```
57 Вызывает decoder_.reset()
```

<a id="sym-2007155"></a>

## webrtc::DecoderDatabase::DecoderInfo::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 59 · function

```
int webrtc::DecoderDatabase::DecoderInfo::SampleRateHz() const
```

AST · строки 59–67

```
60 Если (IsDtmf())
62   Возвращает audio_format_.clockrate_hz
64 Объявляет — const AudioDecoder* decoder = GetDecoder();
65 Вызывает RTC_DCHECK_EQ(1, !!decoder + !!cng_decoder_)
66 Возвращает decoder ? decoder->SampleRateHz() : cng_decoder_->sample_rate_hz
```

<a id="sym-2007156"></a>

## webrtc::DecoderDatabase::DecoderInfo::GetFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 69 · function

```
const SdpAudioFormat & webrtc::DecoderDatabase::DecoderInfo::GetFormat() const
```

Границы Ctags · строки 69–69

```
69 Возвращает audio_format_
```

<a id="sym-2007157"></a>

## webrtc::DecoderDatabase::DecoderInfo::IsComfortNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 72 · function

```
bool webrtc::DecoderDatabase::DecoderInfo::IsComfortNoise() const
```

AST · строки 72–75

```
73 Вызывает RTC_DCHECK_EQ(!!cng_decoder_, subtype_ == Subtype::kComfortNoise)
74 Возвращает subtype_ == Subtype::kComfortNoise
```

<a id="sym-2007158"></a>

## webrtc::DecoderDatabase::DecoderInfo::IsDtmf

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 78 · function

```
bool webrtc::DecoderDatabase::DecoderInfo::IsDtmf() const
```

Результат определяет оператор == для левого операнда subtype_ и правого операнда Subtype::kDtmf.

AST · строки 78–78

```
78 Возвращает subtype_ == Subtype::kDtmf
```

<a id="sym-2007159"></a>

## webrtc::DecoderDatabase::DecoderInfo::IsRed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 81 · function

```
bool webrtc::DecoderDatabase::DecoderInfo::IsRed() const
```

Результат определяет оператор == для левого операнда subtype_ и правого операнда Subtype::kRed.

AST · строки 81–81

```
81 Возвращает subtype_ == Subtype::kRed
```

<a id="sym-2007160"></a>

## webrtc::DecoderDatabase::DecoderInfo::IsType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 84 · prototype

```
bool webrtc::DecoderDatabase::DecoderInfo::IsType(absl::string_view name) const
```

Комментарий исходника

```
Returns true if the decoder's format is named `name`.
```

<a id="sym-2007161"></a>

## webrtc::DecoderDatabase::DecoderInfo::get_name

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 86 · function

```
const std::string & webrtc::DecoderDatabase::DecoderInfo::get_name() const
```

Границы Ctags · строки 86–86

```
86 Возвращает name_
```

<a id="sym-2007162"></a>

## webrtc::DecoderDatabase::DecoderInfo::CngDecoder::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 101 · prototype

```
absl::optional<CngDecoder> webrtc::DecoderDatabase::DecoderInfo::CngDecoder::Create(const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007163"></a>

## webrtc::DecoderDatabase::DecoderInfo::SubtypeFromFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 108 · prototype

```
Subtype webrtc::DecoderDatabase::DecoderInfo::SubtypeFromFormat(const SdpAudioFormat & format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007164"></a>

## webrtc::DecoderDatabase::DecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 117 · prototype

```
webrtc::DecoderDatabase::DecoderDatabase(const rtc::scoped_refptr<AudioDecoderFactory> & decoder_factory,absl::optional<AudioCodecPairId> codec_pair_id)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007165"></a>

## webrtc::DecoderDatabase::~DecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 121 · prototype

```
webrtc::DecoderDatabase::~DecoderDatabase()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007166"></a>

## webrtc::DecoderDatabase::DecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 123 · prototype

```
webrtc::DecoderDatabase::DecoderDatabase(const DecoderDatabase &)
```

Явное объявление · строки 123–123

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007167"></a>

## webrtc::DecoderDatabase::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 124 · prototype

```
DecoderDatabase & webrtc::DecoderDatabase::operator =(const DecoderDatabase &)
```

Явное объявление · строки 124–124

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007168"></a>

## webrtc::DecoderDatabase::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 127 · prototype

```
bool webrtc::DecoderDatabase::Empty() const
```

Комментарий исходника

```
Returns true if the database is empty.
```

<a id="sym-2007169"></a>

## webrtc::DecoderDatabase::Size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 130 · prototype

```
int webrtc::DecoderDatabase::Size() const
```

Комментарий исходника

```
Returns the number of decoders registered in the database.
```

<a id="sym-2007170"></a>

## webrtc::DecoderDatabase::SetCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 134 · prototype

```
std::vector<int> webrtc::DecoderDatabase::SetCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Комментарий исходника

```
Replaces the existing set of decoders with the given set. Returns the
payload types that were reassigned or removed while doing so.
```

<a id="sym-2007171"></a>

## webrtc::DecoderDatabase::RegisterPayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 139 · prototype

```
int webrtc::DecoderDatabase::RegisterPayload(int rtp_payload_type,const SdpAudioFormat & audio_format)
```

Комментарий исходника

```
Registers a decoder for the given payload type. Returns kOK on success;
otherwise an error code.
```

<a id="sym-2007172"></a>

## webrtc::DecoderDatabase::Remove

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 144 · prototype

```
int webrtc::DecoderDatabase::Remove(uint8_t rtp_payload_type)
```

Комментарий исходника

```
Removes the entry for `rtp_payload_type` from the database.
Returns kDecoderNotFound or kOK depending on the outcome of the operation.
```

<a id="sym-2007173"></a>

## webrtc::DecoderDatabase::RemoveAll

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 147 · prototype

```
void webrtc::DecoderDatabase::RemoveAll()
```

Комментарий исходника

```
Remove all entries.
```

<a id="sym-2007174"></a>

## webrtc::DecoderDatabase::GetDecoderInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 151 · prototype

```
const DecoderInfo * webrtc::DecoderDatabase::GetDecoderInfo(uint8_t rtp_payload_type) const
```

Комментарий исходника

```
Returns a pointer to the DecoderInfo struct for `rtp_payload_type`. If
no decoder is registered with that `rtp_payload_type`, NULL is returned.
```

<a id="sym-2007175"></a>

## webrtc::DecoderDatabase::SetActiveDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 156 · prototype

```
int webrtc::DecoderDatabase::SetActiveDecoder(uint8_t rtp_payload_type,bool * new_decoder)
```

Комментарий исходника

```
Sets the active decoder to be `rtp_payload_type`. If this call results in a
change of active decoder, `new_decoder` is set to true. The previous active
decoder's AudioDecoder object is deleted.
```

<a id="sym-2007176"></a>

## webrtc::DecoderDatabase::GetActiveDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 159 · prototype

```
AudioDecoder * webrtc::DecoderDatabase::GetActiveDecoder() const
```

Комментарий исходника

```
Returns the current active decoder, or NULL if no active decoder exists.
```

<a id="sym-2007177"></a>

## webrtc::DecoderDatabase::SetActiveCngDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 164 · prototype

```
int webrtc::DecoderDatabase::SetActiveCngDecoder(uint8_t rtp_payload_type)
```

Комментарий исходника

```
Sets the active comfort noise decoder to be `rtp_payload_type`. If this
call results in a change of active comfort noise decoder, the previous
active decoder's AudioDecoder object is deleted.
```

<a id="sym-2007178"></a>

## webrtc::DecoderDatabase::GetActiveCngDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 168 · prototype

```
ComfortNoiseDecoder * webrtc::DecoderDatabase::GetActiveCngDecoder() const
```

Комментарий исходника

```
Returns the current active comfort noise decoder, or NULL if no active
comfort noise decoder exists.
```

<a id="sym-2007179"></a>

## webrtc::DecoderDatabase::GetDecoder

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 177 · prototype

```
AudioDecoder * webrtc::DecoderDatabase::GetDecoder(uint8_t rtp_payload_type) const
```

Комментарий исходника

```
Returns a pointer to the AudioDecoder object associated with
`rtp_payload_type`, or NULL if none is registered. If the AudioDecoder
object does not exist for that decoder, the object is created.
```

<a id="sym-2007180"></a>

## webrtc::DecoderDatabase::IsComfortNoise

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 180 · prototype

```
bool webrtc::DecoderDatabase::IsComfortNoise(uint8_t rtp_payload_type) const
```

Комментарий исходника

```
Returns true if `rtp_payload_type` is registered as comfort noise.
```

<a id="sym-2007181"></a>

## webrtc::DecoderDatabase::IsDtmf

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 183 · prototype

```
bool webrtc::DecoderDatabase::IsDtmf(uint8_t rtp_payload_type) const
```

Комментарий исходника

```
Returns true if `rtp_payload_type` is registered as DTMF.
```

<a id="sym-2007182"></a>

## webrtc::DecoderDatabase::IsRed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 186 · prototype

```
bool webrtc::DecoderDatabase::IsRed(uint8_t rtp_payload_type) const
```

Комментарий исходника

```
Returns true if `rtp_payload_type` is registered as RED.
```

<a id="sym-2007183"></a>

## webrtc::DecoderDatabase::CheckPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/decoder_database.h, строка 190 · prototype

```
int webrtc::DecoderDatabase::CheckPayloadTypes(const PacketList & packet_list) const
```

Комментарий исходника

```
Returns kOK if all packets in `packet_list` carry payload types that are
registered in the database. Otherwise, returns kDecoderNotFound.
```

<a id="sym-2007184"></a>

## webrtc::DefaultNetEqFactory::DefaultNetEqFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/default_neteq_factory.h, строка 26 · prototype

```
webrtc::DefaultNetEqFactory::DefaultNetEqFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007185"></a>

## webrtc::DefaultNetEqFactory::DefaultNetEqFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/default_neteq_factory.h, строка 28 · prototype

```
webrtc::DefaultNetEqFactory::DefaultNetEqFactory(const DefaultNetEqFactory &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007186"></a>

## webrtc::DefaultNetEqFactory::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/default_neteq_factory.h, строка 29 · prototype

```
DefaultNetEqFactory & webrtc::DefaultNetEqFactory::operator =(const DefaultNetEqFactory &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007187"></a>

## webrtc::DefaultNetEqFactory::CreateNetEq

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/default_neteq_factory.h, строка 31 · prototype

```
std::unique_ptr<NetEq> webrtc::DefaultNetEqFactory::CreateNetEq(const NetEq::Config & config,const rtc::scoped_refptr<AudioDecoderFactory> & decoder_factory,Clock * clock) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007188"></a>

## webrtc::DelayManager::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 30 · prototype

```
webrtc::DelayManager::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007189"></a>

## webrtc::DelayManager::Config::Log

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 31 · prototype

```
void webrtc::DelayManager::Config::Log()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007190"></a>

## webrtc::DelayManager::DelayManager

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 48 · prototype

```
webrtc::DelayManager::DelayManager(const Config & config,const TickTimer * tick_timer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007191"></a>

## webrtc::DelayManager::~DelayManager

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 50 · prototype

```
webrtc::DelayManager::~DelayManager()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007192"></a>

## webrtc::DelayManager::DelayManager

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 52 · prototype

```
webrtc::DelayManager::DelayManager(const DelayManager &)
```

Явное объявление · строки 52–52

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007193"></a>

## webrtc::DelayManager::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 53 · prototype

```
DelayManager & webrtc::DelayManager::operator =(const DelayManager &)
```

Явное объявление · строки 53–53

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007194"></a>

## webrtc::DelayManager::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 59 · prototype

```
void webrtc::DelayManager::Update(int arrival_delay_ms,bool reordered)
```

Комментарий исходника

```
Updates the delay manager that a new packet arrived with delay
`arrival_delay_ms`. This updates the statistics and a new target buffer
level is calculated. The `reordered` flag indicates if the packet was
reordered.
```

<a id="sym-2007195"></a>

## webrtc::DelayManager::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 62 · prototype

```
void webrtc::DelayManager::Reset()
```

Комментарий исходника

```
Resets all state.
```

<a id="sym-2007196"></a>

## webrtc::DelayManager::TargetDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 67 · prototype

```
int webrtc::DelayManager::TargetDelayMs() const
```

Комментарий исходника

```
Gets the target buffer level in milliseconds. If a minimum or maximum delay
has been set, the target delay reported here also respects the configured
min/max delay.
```

<a id="sym-2007197"></a>

## webrtc::DelayManager::UnlimitedTargetLevelMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 71 · prototype

```
int webrtc::DelayManager::UnlimitedTargetLevelMs() const
```

Комментарий исходника

```
Reports the target delay that would be used if no minimum/maximum delay
would be set.
```

<a id="sym-2007198"></a>

## webrtc::DelayManager::SetPacketAudioLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 74 · prototype

```
int webrtc::DelayManager::SetPacketAudioLength(int length_ms)
```

Комментарий исходника

```
Notifies the DelayManager of how much audio data is carried in each packet.
```

<a id="sym-2007199"></a>

## webrtc::DelayManager::SetMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 78 · prototype

```
bool webrtc::DelayManager::SetMinimumDelay(int delay_ms)
```

Комментарий исходника

```
Accessors and mutators.
Assuming `delay` is in valid range.
```

<a id="sym-2007200"></a>

## webrtc::DelayManager::SetMaximumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 79 · prototype

```
bool webrtc::DelayManager::SetMaximumDelay(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007201"></a>

## webrtc::DelayManager::SetBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 80 · prototype

```
bool webrtc::DelayManager::SetBaseMinimumDelay(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007202"></a>

## webrtc::DelayManager::GetBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 81 · prototype

```
int webrtc::DelayManager::GetBaseMinimumDelay() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007203"></a>

## webrtc::DelayManager::effective_minimum_delay_ms_for_test

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 84 · function

```
int webrtc::DelayManager::effective_minimum_delay_ms_for_test() const
```

AST · строки 84–86

```
85 Возвращает effective_minimum_delay_ms_
```

<a id="sym-2007204"></a>

## webrtc::DelayManager::MinimumDelayUpperBound

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 91 · prototype

```
int webrtc::DelayManager::MinimumDelayUpperBound() const
```

Комментарий исходника

```
Provides value which minimum delay can't exceed based on current buffer
size and given `maximum_delay_ms_`. Lower bound is a constant 0.
```

<a id="sym-2007205"></a>

## webrtc::DelayManager::UpdateEffectiveMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 96 · prototype

```
void webrtc::DelayManager::UpdateEffectiveMinimumDelay()
```

Комментарий исходника

```
Updates `effective_minimum_delay_ms_` delay based on current
`minimum_delay_ms_`, `base_minimum_delay_ms_` and `maximum_delay_ms_`
and buffer size.
```

<a id="sym-2007206"></a>

## webrtc::DelayManager::IsValidMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 101 · prototype

```
bool webrtc::DelayManager::IsValidMinimumDelay(int delay_ms) const
```

Комментарий исходника

```
Makes sure that `delay_ms` is less than maximum delay, if any maximum
is set. Also, if possible check `delay_ms` to be less than 75% of
`max_packets_in_buffer_`.
```

<a id="sym-2007207"></a>

## webrtc::DelayManager::IsValidBaseMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/delay_manager.h, строка 103 · prototype

```
bool webrtc::DelayManager::IsValidBaseMinimumDelay(int delay_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007208"></a>

## webrtc::DspHelper::RampSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 56 · prototype

```
int webrtc::DspHelper::RampSignal(const int16_t * input,size_t length,int factor,int increment,int16_t * output)
```

Комментарий исходника

```
Multiplies the signal with a gradually changing factor.
The first sample is multiplied with `factor` (in Q14). For each sample,
`factor` is increased (additive) by the `increment` (in Q20), which can
be negative. Returns the scale factor after the last increment.
```

<a id="sym-2007209"></a>

## webrtc::DspHelper::RampSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 63 · prototype

```
int webrtc::DspHelper::RampSignal(int16_t * signal,size_t length,int factor,int increment)
```

Комментарий исходника

```
Same as above, but with the samples of `signal` being modified in-place.
```

<a id="sym-2007210"></a>

## webrtc::DspHelper::RampSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 70 · prototype

```
int webrtc::DspHelper::RampSignal(AudioVector * signal,size_t start_index,size_t length,int factor,int increment)
```

Комментарий исходника

```
Same as above, but processes `length` samples from `signal`, starting at
`start_index`.
```

<a id="sym-2007211"></a>

## webrtc::DspHelper::RampSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 77 · prototype

```
int webrtc::DspHelper::RampSignal(AudioMultiVector * signal,size_t start_index,size_t length,int factor,int increment)
```

Комментарий исходника

```
Same as above, but for an AudioMultiVector.
```

<a id="sym-2007212"></a>

## webrtc::DspHelper::PeakDetection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 88 · prototype

```
void webrtc::DspHelper::PeakDetection(int16_t * data,size_t data_length,size_t num_peaks,int fs_mult,size_t * peak_index,int16_t * peak_value)
```

Комментарий исходника

```
Peak detection with parabolic fit. Looks for `num_peaks` maxima in `data`,
having length `data_length` and sample rate multiplier `fs_mult`. The peak
locations and values are written to the arrays `peak_index` and
`peak_value`, respectively. Both arrays must hold at least `num_peaks`
elements.
```

<a id="sym-2007213"></a>

## webrtc::DspHelper::ParabolicFit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 101 · prototype

```
void webrtc::DspHelper::ParabolicFit(int16_t * signal_points,int fs_mult,size_t * peak_index,int16_t * peak_value)
```

Комментарий исходника

```
Estimates the height and location of a maximum. The three values in the
array `signal_points` are used as basis for a parabolic fit, which is then
used to find the maximum in an interpolated signal. The `signal_points` are
assumed to be from a 4 kHz signal, while the maximum, written to
`peak_index` and `peak_value` is given in the full sample rate, as
indicated by the sample rate multiplier `fs_mult`.
```

<a id="sym-2007214"></a>

## webrtc::DspHelper::MinDistortion

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 110 · prototype

```
size_t webrtc::DspHelper::MinDistortion(const int16_t * signal,size_t min_lag,size_t max_lag,size_t length,int32_t * distortion_value)
```

Комментарий исходника

```
Calculates the sum-abs-diff for `signal` when compared to a displaced
version of itself. Returns the displacement lag that results in the minimum
distortion. The resulting distortion is written to `distortion_value`.
The values of `min_lag` and `max_lag` are boundaries for the search.
```

<a id="sym-2007215"></a>

## webrtc::DspHelper::CrossFade

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 120 · prototype

```
void webrtc::DspHelper::CrossFade(const int16_t * input1,const int16_t * input2,size_t length,int16_t * mix_factor,int16_t factor_decrement,int16_t * output)
```

Комментарий исходника

```
Mixes `length` samples from `input1` and `input2` together and writes the
result to `output`. The gain for `input1` starts at `mix_factor` (Q14) and
is decreased by `factor_decrement` (Q14) for each sample. The gain for
`input2` is the complement 16384 - mix_factor.
```

<a id="sym-2007216"></a>

## webrtc::DspHelper::UnmuteSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 130 · prototype

```
void webrtc::DspHelper::UnmuteSignal(const int16_t * input,size_t length,int16_t * factor,int increment,int16_t * output)
```

Комментарий исходника

```
Scales `input` with an increasing gain. Applies `factor` (Q14) to the first
sample and increases the gain by `increment` (Q20) for each sample. The
result is written to `output`. `length` samples are processed.
```

<a id="sym-2007217"></a>

## webrtc::DspHelper::MuteSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 138 · prototype

```
void webrtc::DspHelper::MuteSignal(int16_t * signal,int mute_slope,size_t length)
```

Комментарий исходника

```
Starts at unity gain and gradually fades out `signal`. For each sample,
the gain is reduced by `mute_slope` (Q14). `length` samples are processed.
```

<a id="sym-2007218"></a>

## webrtc::DspHelper::DownsampleTo4kHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 145 · prototype

```
int webrtc::DspHelper::DownsampleTo4kHz(const int16_t * input,size_t input_length,size_t output_length,int input_rate_hz,bool compensate_delay,int16_t * output)
```

Комментарий исходника

```
Downsamples `input` from `sample_rate_hz` to 4 kHz sample rate. The input
has `input_length` samples, and the method will write `output_length`
samples to `output`. Compensates for the phase delay of the downsampling
filters if `compensate_delay` is true. Returns -1 if the input is too short
to produce `output_length` samples, otherwise 0.
```

<a id="sym-2007219"></a>

## webrtc::DspHelper::DspHelper

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 152 · prototype

```
webrtc::DspHelper::DspHelper(const DspHelper &)
```

Явное объявление · строки 152–152

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007220"></a>

## webrtc::DspHelper::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dsp_helper.h, строка 153 · prototype

```
DspHelper & webrtc::DspHelper::operator =(const DspHelper &)
```

Явное объявление · строки 153–153

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007221"></a>

## webrtc::DtmfEvent::DtmfEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 29 · function

```
webrtc::DtmfEvent::DtmfEvent()
```

AST · строки 29–30

```
30 Инициализирует — : timestamp(0), event_no(0), volume(0), duration(0), end_bit(false)
30 Пустое тело функции.
```

<a id="sym-2007222"></a>

## webrtc::DtmfEvent::DtmfEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 31 · function

```
webrtc::DtmfEvent::DtmfEvent(uint32_t ts,int ev,int vol,int dur,bool end)
```

AST · строки 31–32

```
32 Инициализирует — : timestamp(ts), event_no(ev), volume(vol), duration(dur), end_bit(end)
32 Пустое тело функции.
```

<a id="sym-2007223"></a>

## webrtc::DtmfBuffer::DtmfBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 47 · prototype

```
webrtc::DtmfBuffer::DtmfBuffer(int fs_hz)
```

Комментарий исходника

```
Set up the buffer for use at sample rate `fs_hz`.
```

<a id="sym-2007224"></a>

## webrtc::DtmfBuffer::~DtmfBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 49 · prototype

```
webrtc::DtmfBuffer::~DtmfBuffer()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007225"></a>

## webrtc::DtmfBuffer::DtmfBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 51 · prototype

```
webrtc::DtmfBuffer::DtmfBuffer(const DtmfBuffer &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007226"></a>

## webrtc::DtmfBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 52 · prototype

```
DtmfBuffer & webrtc::DtmfBuffer::operator =(const DtmfBuffer &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007227"></a>

## webrtc::DtmfBuffer::Flush

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 55 · prototype

```
void webrtc::DtmfBuffer::Flush()
```

Комментарий исходника

```
Flushes the buffer.
```

<a id="sym-2007228"></a>

## webrtc::DtmfBuffer::ParseEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 60 · prototype

```
int webrtc::DtmfBuffer::ParseEvent(uint32_t rtp_timestamp,const uint8_t * payload,size_t payload_length_bytes,DtmfEvent * event)
```

Комментарий исходника

```
Static method to parse 4 bytes from `payload` as a DTMF event (RFC 4733)
and write the parsed information into the struct `event`. Input variable
`rtp_timestamp` is simply copied into the struct.
```

<a id="sym-2007229"></a>

## webrtc::DtmfBuffer::InsertEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 67 · prototype

```
int webrtc::DtmfBuffer::InsertEvent(const DtmfEvent & event)
```

Комментарий исходника

```
Inserts `event` into the buffer. The method looks for a matching event and
merges the two if a match is found.
```

<a id="sym-2007230"></a>

## webrtc::DtmfBuffer::GetEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 72 · prototype

```
bool webrtc::DtmfBuffer::GetEvent(uint32_t current_timestamp,DtmfEvent * event)
```

Комментарий исходника

```
Checks if a DTMF event should be played at time `current_timestamp`. If so,
the method returns true; otherwise false. The parameters of the event to
play will be written to `event`.
```

<a id="sym-2007231"></a>

## webrtc::DtmfBuffer::Length

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 75 · prototype

```
size_t webrtc::DtmfBuffer::Length() const
```

Комментарий исходника

```
Number of events in the buffer.
```

<a id="sym-2007232"></a>

## webrtc::DtmfBuffer::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 77 · prototype

```
bool webrtc::DtmfBuffer::Empty() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007233"></a>

## webrtc::DtmfBuffer::SetSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 80 · prototype

```
int webrtc::DtmfBuffer::SetSampleRate(int fs_hz)
```

Комментарий исходника

```
Set a new sample rate.
```

<a id="sym-2007234"></a>

## webrtc::DtmfBuffer::SameEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 89 · prototype

```
bool webrtc::DtmfBuffer::SameEvent(const DtmfEvent & a,const DtmfEvent & b)
```

Комментарий исходника

```
Compares two events and returns true if they are the same.
```

<a id="sym-2007235"></a>

## webrtc::DtmfBuffer::MergeEvents

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 95 · prototype

```
bool webrtc::DtmfBuffer::MergeEvents(DtmfList::iterator it,const DtmfEvent & event)
```

Комментарий исходника

```
Merges `event` to the event pointed out by `it`. The method checks that
the two events are the same (using the SameEvent method), and merges them
if that was the case, returning true. If the events are not the same, false
is returned.
```

<a id="sym-2007236"></a>

## webrtc::DtmfBuffer::CompareEvents

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_buffer.h, строка 98 · prototype

```
bool webrtc::DtmfBuffer::CompareEvents(const DtmfEvent & a,const DtmfEvent & b)
```

Комментарий исходника

```
Method used by the sort algorithm to rank events in the buffer.
```

<a id="sym-2007237"></a>

## webrtc::DtmfToneGenerator::DtmfToneGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 29 · prototype

```
webrtc::DtmfToneGenerator::DtmfToneGenerator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007238"></a>

## webrtc::DtmfToneGenerator::~DtmfToneGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 30 · function

```
webrtc::DtmfToneGenerator::~DtmfToneGenerator()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2007239"></a>

## webrtc::DtmfToneGenerator::DtmfToneGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 32 · prototype

```
webrtc::DtmfToneGenerator::DtmfToneGenerator(const DtmfToneGenerator &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007240"></a>

## webrtc::DtmfToneGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 33 · prototype

```
DtmfToneGenerator & webrtc::DtmfToneGenerator::operator =(const DtmfToneGenerator &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007241"></a>

## webrtc::DtmfToneGenerator::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 35 · prototype

```
int webrtc::DtmfToneGenerator::Init(int fs,int event,int attenuation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007242"></a>

## webrtc::DtmfToneGenerator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 36 · prototype

```
void webrtc::DtmfToneGenerator::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007243"></a>

## webrtc::DtmfToneGenerator::Generate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 37 · prototype

```
int webrtc::DtmfToneGenerator::Generate(size_t num_samples,AudioMultiVector * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007244"></a>

## webrtc::DtmfToneGenerator::initialized

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/dtmf_tone_generator.h, строка 38 · prototype

```
bool webrtc::DtmfToneGenerator::initialized() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007245"></a>

## webrtc::Expand::Expand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 34 · prototype

```
webrtc::Expand::Expand(BackgroundNoise * background_noise,SyncBuffer * sync_buffer,RandomVector * random_vector,StatisticsCalculator * statistics,int fs,size_t num_channels)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007246"></a>

## webrtc::Expand::~Expand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 41 · prototype

```
webrtc::Expand::~Expand()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007247"></a>

## webrtc::Expand::Expand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 43 · prototype

```
webrtc::Expand::Expand(const Expand &)
```

Явное объявление · строки 43–43

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007248"></a>

## webrtc::Expand::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 44 · prototype

```
Expand & webrtc::Expand::operator =(const Expand &)
```

Явное объявление · строки 44–44

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007249"></a>

## webrtc::Expand::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 47 · prototype

```
void webrtc::Expand::Reset()
```

Комментарий исходника

```
Resets the object.
```

<a id="sym-2007250"></a>

## webrtc::Expand::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 51 · prototype

```
int webrtc::Expand::Process(AudioMultiVector * output)
```

Комментарий исходника

```
The main method to produce concealment data. The data is appended to the
end of `output`.
```

<a id="sym-2007251"></a>

## webrtc::Expand::SetParametersForNormalAfterExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 55 · prototype

```
void webrtc::Expand::SetParametersForNormalAfterExpand()
```

Комментарий исходника

```
Prepare the object to do extra expansion during normal operation following
a period of expands.
```

<a id="sym-2007252"></a>

## webrtc::Expand::SetParametersForMergeAfterExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 59 · prototype

```
void webrtc::Expand::SetParametersForMergeAfterExpand()
```

Комментарий исходника

```
Prepare the object to do extra expansion during merge operation following
a period of expands.
```

<a id="sym-2007253"></a>

## webrtc::Expand::MuteFactor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 62 · function

```
int16_t webrtc::Expand::MuteFactor(size_t channel) const
```

AST · строки 62–65

```
63 Вызывает RTC_DCHECK_LT(channel, num_channels_)
64 Возвращает channel_parameters_[channel].mute_factor
```

<a id="sym-2007254"></a>

## webrtc::Expand::Muted

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 69 · prototype

```
bool webrtc::Expand::Muted() const
```

Комментарий исходника

```
Returns true if expansion has been faded down to zero amplitude (for all
channels); false otherwise.
```

<a id="sym-2007255"></a>

## webrtc::Expand::overlap_length

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 72 · prototype

```
size_t webrtc::Expand::overlap_length() const
```

Комментарий исходника

```
Accessors and mutators.
```

<a id="sym-2007256"></a>

## webrtc::Expand::max_lag

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 73 · function

```
size_t webrtc::Expand::max_lag() const
```

AST · строки 73–73

```
73 Возвращает max_lag_
```

<a id="sym-2007257"></a>

## webrtc::Expand::GenerateRandomVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 77 · prototype

```
void webrtc::Expand::GenerateRandomVector(int16_t seed_increment,size_t length,int16_t * random_vector)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007258"></a>

## webrtc::Expand::InitializeForAnExpandPeriod

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 82 · prototype

```
void webrtc::Expand::InitializeForAnExpandPeriod()
```

Комментарий исходника

```
Initializes member variables at the beginning of an expand period.
```

<a id="sym-2007259"></a>

## webrtc::Expand::TooManyExpands

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 84 · prototype

```
bool webrtc::Expand::TooManyExpands()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007260"></a>

## webrtc::Expand::AnalyzeSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 88 · prototype

```
void webrtc::Expand::AnalyzeSignal(int16_t * random_vector)
```

Комментарий исходника

```
Analyzes the signal history in `sync_buffer_`, and set up all parameters
necessary to produce concealment data.
```

<a id="sym-2007261"></a>

## webrtc::Expand::ChannelParameters::ChannelParameters

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 106 · prototype

```
webrtc::Expand::ChannelParameters::ChannelParameters()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007262"></a>

## webrtc::Expand::Correlation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 123 · prototype

```
void webrtc::Expand::Correlation(const int16_t * input,size_t input_length,int16_t * output) const
```

Комментарий исходника

```
Calculate the auto-correlation of `input`, with length `input_length`
samples. The correlation is calculated from a downsampled version of
`input`, and is written to `output`.
```

<a id="sym-2007263"></a>

## webrtc::Expand::UpdateLagIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 127 · prototype

```
void webrtc::Expand::UpdateLagIndex()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007264"></a>

## webrtc::ExpandFactory::ExpandFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 142 · function

```
webrtc::ExpandFactory::ExpandFactory()
```

AST · строки 142–142

```
142 Пустое тело функции.
```

<a id="sym-2007265"></a>

## webrtc::ExpandFactory::~ExpandFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 143 · function

```
webrtc::ExpandFactory::~ExpandFactory()
```

AST · строки 143–143

```
143 Пустое тело функции.
```

<a id="sym-2007266"></a>

## webrtc::ExpandFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand.h, строка 145 · prototype

```
Expand * webrtc::ExpandFactory::Create(BackgroundNoise * background_noise,SyncBuffer * sync_buffer,RandomVector * random_vector,StatisticsCalculator * statistics,int fs,size_t num_channels) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007267"></a>

## webrtc::ExpandUmaLogger::ExpandUmaLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand_uma_logger.h, строка 33 · prototype

```
webrtc::ExpandUmaLogger::ExpandUmaLogger(absl::string_view uma_name,int logging_period_s,const TickTimer * tick_timer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007268"></a>

## webrtc::ExpandUmaLogger::~ExpandUmaLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand_uma_logger.h, строка 37 · prototype

```
webrtc::ExpandUmaLogger::~ExpandUmaLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007269"></a>

## webrtc::ExpandUmaLogger::ExpandUmaLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand_uma_logger.h, строка 39 · prototype

```
webrtc::ExpandUmaLogger::ExpandUmaLogger(const ExpandUmaLogger &)
```

Явное объявление · строки 39–39

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007270"></a>

## webrtc::ExpandUmaLogger::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand_uma_logger.h, строка 40 · prototype

```
ExpandUmaLogger & webrtc::ExpandUmaLogger::operator =(const ExpandUmaLogger &)
```

Явное объявление · строки 40–40

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007271"></a>

## webrtc::ExpandUmaLogger::UpdateSampleCounter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/expand_uma_logger.h, строка 44 · prototype

```
void webrtc::ExpandUmaLogger::UpdateSampleCounter(uint64_t value,int sample_rate_hz)
```

Комментарий исходника

```
In this call, value should be an incremental sample counter. The sample
rate must be strictly positive.
```

<a id="sym-2007272"></a>

## webrtc::Histogram::Histogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 25 · prototype

```
webrtc::Histogram::Histogram(size_t num_buckets,int forget_factor,absl::optional<double> start_forget_weight=absl::nullopt)
```

Комментарий исходника

```
Creates histogram with capacity `num_buckets` and `forget_factor` in Q15.
```

<a id="sym-2007273"></a>

## webrtc::Histogram::~Histogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 29 · prototype

```
webrtc::Histogram::~Histogram()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007274"></a>

## webrtc::Histogram::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 32 · prototype

```
void webrtc::Histogram::Reset()
```

Комментарий исходника

```
Resets the histogram to the default start distribution.
```

<a id="sym-2007275"></a>

## webrtc::Histogram::Add

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 35 · prototype

```
void webrtc::Histogram::Add(int index)
```

Комментарий исходника

```
Add entry in bucket `index`.
```

<a id="sym-2007276"></a>

## webrtc::Histogram::Quantile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 39 · prototype

```
int webrtc::Histogram::Quantile(int probability)
```

Комментарий исходника

```
Calculates the quantile at `probability` (in Q30) of the histogram
distribution.
```

<a id="sym-2007277"></a>

## webrtc::Histogram::NumBuckets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 42 · prototype

```
int webrtc::Histogram::NumBuckets() const
```

Комментарий исходника

```
Returns the number of buckets in the histogram.
```

<a id="sym-2007278"></a>

## webrtc::Histogram::buckets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 45 · function

```
const std::vector<int> & webrtc::Histogram::buckets() const
```

Границы Ctags · строки 45–45

```
45 Возвращает buckets_
```

<a id="sym-2007279"></a>

## webrtc::Histogram::base_forget_factor_for_testing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 48 · function

```
int webrtc::Histogram::base_forget_factor_for_testing() const
```

AST · строки 48–48

```
48 Возвращает base_forget_factor_
```

<a id="sym-2007280"></a>

## webrtc::Histogram::forget_factor_for_testing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 49 · function

```
int webrtc::Histogram::forget_factor_for_testing() const
```

AST · строки 49–49

```
49 Возвращает forget_factor_
```

<a id="sym-2007281"></a>

## webrtc::Histogram::start_forget_weight_for_testing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/histogram.h, строка 50 · function

```
absl::optional<double> webrtc::Histogram::start_forget_weight_for_testing() const
```

AST · строки 50–52

```
51 Возвращает start_forget_weight_
```

<a id="sym-2007282"></a>

## webrtc::Merge::Merge

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 32 · prototype

```
webrtc::Merge::Merge(int fs_hz,size_t num_channels,Expand * expand,SyncBuffer * sync_buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007283"></a>

## webrtc::Merge::~Merge

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 36 · prototype

```
webrtc::Merge::~Merge()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007284"></a>

## webrtc::Merge::Merge

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 38 · prototype

```
webrtc::Merge::Merge(const Merge &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007285"></a>

## webrtc::Merge::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 39 · prototype

```
Merge & webrtc::Merge::operator =(const Merge &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007286"></a>

## webrtc::Merge::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 46 · prototype

```
size_t webrtc::Merge::Process(int16_t * input,size_t input_length,AudioMultiVector * output)
```

Комментарий исходника

```
The main method to produce the audio data. The decoded data is supplied in
`input`, having `input_length` samples in total for all channels
(interleaved). The result is written to `output`. The number of channels
allocated in `output` defines the number of channels that will be used when
de-interleaving `input`.
```

<a id="sym-2007287"></a>

## webrtc::Merge::RequiredFutureSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 50 · prototype

```
size_t webrtc::Merge::RequiredFutureSamples()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007288"></a>

## webrtc::Merge::GetExpandedSignal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 67 · prototype

```
size_t webrtc::Merge::GetExpandedSignal(size_t * old_length,size_t * expand_period)
```

Комментарий исходника

```
Calls `expand_` to get more expansion data to merge with. The data is
written to `expanded_signal_`. Returns the length of the expanded data,
while `expand_period` will be the number of samples in one expansion period
(typically one pitch period). The value of `old_length` will be the number
of samples that were taken from the `sync_buffer_`.
```

<a id="sym-2007289"></a>

## webrtc::Merge::SignalScaling

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 71 · prototype

```
int16_t webrtc::Merge::SignalScaling(const int16_t * input,size_t input_length,const int16_t * expanded_signal) const
```

Комментарий исходника

```
Analyzes `input` and `expanded_signal` and returns muting factor (Q14) to
be used on the new data.
```

<a id="sym-2007290"></a>

## webrtc::Merge::Downsample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 78 · prototype

```
void webrtc::Merge::Downsample(const int16_t * input,size_t input_length,const int16_t * expanded_signal,size_t expanded_length)
```

Комментарий исходника

```
Downsamples `input` (`input_length` samples) and `expanded_signal` to
4 kHz sample rate. The downsampled signals are written to
`input_downsampled_` and `expanded_downsampled_`, respectively.
```

<a id="sym-2007291"></a>

## webrtc::Merge::CorrelateAndPeakSearch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/merge.h, строка 86 · prototype

```
size_t webrtc::Merge::CorrelateAndPeakSearch(size_t start_position,size_t input_length,size_t expand_period) const
```

Комментарий исходника

```
Calculates cross-correlation between `input_downsampled_` and
`expanded_downsampled_`, and finds the correlation maximum. The maximizing
lag is returned.
```

<a id="sym-2007292"></a>

## webrtc::MockDecoderDatabase::MockDecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_decoder_database.h, строка 23 · function

```
webrtc::MockDecoderDatabase::MockDecoderDatabase(rtc::scoped_refptr<AudioDecoderFactory> factory=nullptr)
```

AST · строки 23–25

```
25 Инициализирует — : DecoderDatabase(factory, absl::nullopt)
25 Пустое тело функции.
```

<a id="sym-2007293"></a>

## webrtc::MockDecoderDatabase::~MockDecoderDatabase

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_decoder_database.h, строка 26 · function

```
webrtc::MockDecoderDatabase::~MockDecoderDatabase()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–26

```
26 Вызывает Die()
```

<a id="sym-2007294"></a>

## webrtc::MockDelayManager::MockDelayManager

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_delay_manager.h, строка 22 · function

```
webrtc::MockDelayManager::MockDelayManager(const MockDelayManager::Config & config,const TickTimer * tick_timer)
```

AST · строки 22–24

```
24 Инициализирует — : DelayManager(config, tick_timer)
24 Пустое тело функции.
```

<a id="sym-2007295"></a>

## webrtc::MockDtmfBuffer::MockDtmfBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_dtmf_buffer.h, строка 21 · function

```
webrtc::MockDtmfBuffer::MockDtmfBuffer(int fs)
```

AST · строки 21–21

```
21 Инициализирует — : DtmfBuffer(fs)
21 Пустое тело функции.
```

<a id="sym-2007296"></a>

## webrtc::MockDtmfBuffer::~MockDtmfBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_dtmf_buffer.h, строка 22 · function

```
webrtc::MockDtmfBuffer::~MockDtmfBuffer()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает Die()
```

<a id="sym-2007297"></a>

## webrtc::MockDtmfToneGenerator::~MockDtmfToneGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_dtmf_tone_generator.h, строка 21 · function

```
webrtc::MockDtmfToneGenerator::~MockDtmfToneGenerator()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 21–21

```
21 Вызывает Die()
```

<a id="sym-2007298"></a>

## webrtc::MockExpand::MockExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_expand.h, строка 21 · function

```
webrtc::MockExpand::MockExpand(BackgroundNoise * background_noise,SyncBuffer * sync_buffer,RandomVector * random_vector,StatisticsCalculator * statistics,int fs,size_t num_channels)
```

AST · строки 21–32

```
27 Инициализирует — : Expand(background_noise, sync_buffer, random_vector, statistics, fs, num_channels)
32 Пустое тело функции.
```

<a id="sym-2007299"></a>

## webrtc::MockExpand::~MockExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_expand.h, строка 33 · function

```
webrtc::MockExpand::~MockExpand()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 33–33

```
33 Вызывает Die()
```

<a id="sym-2007300"></a>

## webrtc::MockHistogram::MockHistogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_histogram.h, строка 21 · function

```
webrtc::MockHistogram::MockHistogram(size_t num_buckets,int forget_factor)
```

AST · строки 21–22

```
22 Инициализирует — : Histogram(num_buckets, forget_factor)
22 Пустое тело функции.
```

<a id="sym-2007301"></a>

## webrtc::MockHistogram::~MockHistogram

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_histogram.h, строка 23 · function

```
webrtc::MockHistogram::~MockHistogram()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-2007302"></a>

## webrtc::MockNetEqController::MockNetEqController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_neteq_controller.h, строка 21 · prototype

```
webrtc::MockNetEqController::MockNetEqController()
```

Явное объявление · строки 21–21

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007303"></a>

## webrtc::MockNetEqController::~MockNetEqController

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_neteq_controller.h, строка 22 · function

```
webrtc::MockNetEqController::~MockNetEqController()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 22–22

```
22 Вызывает Die()
```

<a id="sym-2007304"></a>

## webrtc::MockPacketBuffer::MockPacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_packet_buffer.h, строка 21 · function

```
webrtc::MockPacketBuffer::MockPacketBuffer(size_t max_number_of_packets,const TickTimer * tick_timer)
```

AST · строки 21–22

```
22 Инициализирует — : PacketBuffer(max_number_of_packets, tick_timer)
22 Пустое тело функции.
```

<a id="sym-2007305"></a>

## webrtc::MockPacketBuffer::~MockPacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/mock/mock_packet_buffer.h, строка 23 · function

```
webrtc::MockPacketBuffer::~MockPacketBuffer()
```

Передаёт управление Die без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Die()
```

<a id="sym-2007306"></a>

## webrtc::NackTracker::NackTracker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 57 · prototype

```
webrtc::NackTracker::NackTracker()
```

Комментарий исходника

```
packets.
```

<a id="sym-2007307"></a>

## webrtc::NackTracker::~NackTracker

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 58 · prototype

```
webrtc::NackTracker::~NackTracker()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007308"></a>

## webrtc::NackTracker::SetMaxNackListSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 65 · prototype

```
void webrtc::NackTracker::SetMaxNackListSize(size_t max_nack_list_size)
```

Комментарий исходника

```
Set a maximum for the size of the NACK list. If the last received packet
has sequence number of N, then NACK list will not contain any element
with sequence number earlier than N - `max_nack_list_size`.

The largest maximum size is defined by `kNackListSizeLimit`
```

<a id="sym-2007309"></a>

## webrtc::NackTracker::UpdateSampleRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 73 · prototype

```
void webrtc::NackTracker::UpdateSampleRate(int sample_rate_hz)
```

Комментарий исходника

```
Set the sampling rate.

If associated sampling rate of the received packets is changed, call this
function to update sampling rate. Note that if there is any change in
received codec then NetEq will flush its buffer and NACK has to be reset.
After Reset() is called sampling rate has to be set.
```

<a id="sym-2007310"></a>

## webrtc::NackTracker::UpdateLastDecodedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 77 · prototype

```
void webrtc::NackTracker::UpdateLastDecodedPacket(uint16_t sequence_number,uint32_t timestamp)
```

Комментарий исходника

```
Update the sequence number and the timestamp of the last decoded RTP. This
API should be called every time 10 ms audio is pulled from NetEq.
```

<a id="sym-2007311"></a>

## webrtc::NackTracker::UpdateLastReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 81 · prototype

```
void webrtc::NackTracker::UpdateLastReceivedPacket(uint16_t sequence_number,uint32_t timestamp)
```

Комментарий исходника

```
Update the sequence number and the timestamp of the last received RTP. This
API should be called every time a packet pushed into ACM.
```

<a id="sym-2007312"></a>

## webrtc::NackTracker::GetNackList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 88 · prototype

```
std::vector<uint16_t> webrtc::NackTracker::GetNackList(int64_t round_trip_time_ms)
```

Комментарий исходника

```
Get a list of "missing" packets which have expected time-to-play larger
than the given round-trip-time (in milliseconds).
Note: Late packets are not included.
Calling this method multiple times may give different results, since the
internal nack list may get flushed if never_nack_multiple_times_ is true.
```

<a id="sym-2007313"></a>

## webrtc::NackTracker::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 92 · prototype

```
void webrtc::NackTracker::Reset()
```

Комментарий исходника

```
Reset to default values. The NACK list is cleared.
`max_nack_list_size_` preserves its value.
```

<a id="sym-2007314"></a>

## webrtc::NackTracker::GetPacketLossRateForTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 95 · function

```
uint32_t webrtc::NackTracker::GetPacketLossRateForTest()
```

AST · строки 95–95

```
95 Возвращает packet_loss_rate_
```

<a id="sym-2007315"></a>

## webrtc::NackTracker::FRIEND_TEST_ALL_PREFIXES

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 99 · prototype

```
webrtc::NackTracker::FRIEND_TEST_ALL_PREFIXES(NackTrackerTest,EstimateTimestampAndTimeToPlay)
```

[Одноимённые определения макроса](macros.md#macro-561)

Комментарий исходника

```
This test need to access the private method GetNackList().
```

<a id="sym-2007316"></a>

## webrtc::NackTracker::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 103 · prototype

```
webrtc::NackTracker::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007317"></a>

## webrtc::NackTracker::NackElement::NackElement

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 121 · function

```
webrtc::NackTracker::NackElement::NackElement(int64_t initial_time_to_play_ms,uint32_t initial_timestamp)
```

AST · строки 121–123

```
122 Инициализирует — : time_to_play_ms(initial_time_to_play_ms), estimated_timestamp(initial_timestamp)
123 Пустое тело функции.
```

<a id="sym-2007318"></a>

## webrtc::NackTracker::NackListCompare::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 140 · function

```
bool webrtc::NackTracker::NackListCompare::operator ()(uint16_t sequence_number_old,uint16_t sequence_number_new) const
```

Возвращает результат IsNewerSequenceNumber с аргументами sequence_number_new, sequence_number_old. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 140–143

```
142 Возвращает IsNewerSequenceNumber(sequence_number_new, sequence_number_old)
```

<a id="sym-2007319"></a>

## webrtc::NackTracker::GetNackList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 150 · prototype

```
NackList webrtc::NackTracker::GetNackList() const
```

Комментарий исходника

```
This API is used only for testing to assess whether time-to-play is
computed correctly.
```

<a id="sym-2007320"></a>

## webrtc::NackTracker::UpdateEstimatedPlayoutTimeBy10ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 154 · prototype

```
void webrtc::NackTracker::UpdateEstimatedPlayoutTimeBy10ms()
```

Комментарий исходника

```
This function subtracts 10 ms of time-to-play for all packets in NACK list.
This is called when 10 ms elapsed with no new RTP packet decoded.
```

<a id="sym-2007321"></a>

## webrtc::NackTracker::GetSamplesPerPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 158 · prototype

```
absl::optional<int> webrtc::NackTracker::GetSamplesPerPacket(uint16_t sequence_number_current_received_rtp,uint32_t timestamp_current_received_rtp) const
```

Комментарий исходника

```
Returns a valid number of samples per packet given the current received
sequence number and timestamp or nullopt of none could be computed.
```

<a id="sym-2007322"></a>

## webrtc::NackTracker::UpdateList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 165 · prototype

```
void webrtc::NackTracker::UpdateList(uint16_t sequence_number_current_received_rtp,uint32_t timestamp_current_received_rtp)
```

Комментарий исходника

```
Given the `sequence_number_current_received_rtp` of currently received RTP
update the list. Packets that are older than the received packet are added
to the nack list.
```

<a id="sym-2007323"></a>

## webrtc::NackTracker::LimitNackListSize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 171 · prototype

```
void webrtc::NackTracker::LimitNackListSize()
```

Комментарий исходника

```
Packets which have sequence number older that
`sequence_num_last_received_rtp_` - `max_nack_list_size_` are removed
from the NACK list.
```

<a id="sym-2007324"></a>

## webrtc::NackTracker::EstimateTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 174 · prototype

```
uint32_t webrtc::NackTracker::EstimateTimestamp(uint16_t sequence_number,int samples_per_packet)
```

Комментарий исходника

```
Estimate timestamp of a missing packet given its sequence number.
```

<a id="sym-2007325"></a>

## webrtc::NackTracker::TimeToPlay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 177 · prototype

```
int64_t webrtc::NackTracker::TimeToPlay(uint32_t timestamp) const
```

Комментарий исходника

```
Compute time-to-play given a timestamp.
```

<a id="sym-2007326"></a>

## webrtc::NackTracker::UpdatePacketLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/nack_tracker.h, строка 180 · prototype

```
void webrtc::NackTracker::UpdatePacketLossRate(int packets_lost)
```

Комментарий исходника

```
Updates the estimated packet lost rate.
```

<a id="sym-2007327"></a>

## webrtc::NetEqImpl::Dependencies::Dependencies

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 98 · prototype

```
webrtc::NetEqImpl::Dependencies::Dependencies(const NetEq::Config & config,Clock * clock,const rtc::scoped_refptr<AudioDecoderFactory> & decoder_factory,const NetEqControllerFactory & controller_factory)
```

Комментарий исходника

```
The constructor populates the Dependencies struct with the default
implementations of the objects. They can all be replaced by the user
before sending the struct to the NetEqImpl constructor. However, there
are dependencies between some of the classes inside the struct, so
swapping out one may make it necessary to re-create another one.
```

<a id="sym-2007328"></a>

## webrtc::NetEqImpl::Dependencies::~Dependencies

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 102 · prototype

```
webrtc::NetEqImpl::Dependencies::~Dependencies()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007329"></a>

## webrtc::NetEqImpl::NetEqImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 120 · prototype

```
webrtc::NetEqImpl::NetEqImpl(const NetEq::Config & config,Dependencies && deps,bool create_components=true)
```

Комментарий исходника

```
Creates a new NetEqImpl object.
```

<a id="sym-2007330"></a>

## webrtc::NetEqImpl::NetEqImpl

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 126 · prototype

```
webrtc::NetEqImpl::NetEqImpl(const NetEqImpl &)
```

Явное объявление · строки 126–126

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007331"></a>

## webrtc::NetEqImpl::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 127 · prototype

```
NetEqImpl & webrtc::NetEqImpl::operator =(const NetEqImpl &)
```

Явное объявление · строки 127–127

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007332"></a>

## webrtc::NetEqImpl::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 130 · prototype

```
int webrtc::NetEqImpl::InsertPacket(const RTPHeader & rtp_header,rtc::ArrayView<const uint8_t> payload)
```

Комментарий исходника

```
Inserts a new packet into NetEq. Returns 0 on success, -1 on failure.
```

<a id="sym-2007333"></a>

## webrtc::NetEqImpl::InsertEmptyPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 133 · prototype

```
void webrtc::NetEqImpl::InsertEmptyPacket(const RTPHeader & rtp_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007334"></a>

## webrtc::NetEqImpl::GetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 135 · prototype

```
int webrtc::NetEqImpl::GetAudio(AudioFrame * audio_frame,bool * muted,int * current_sample_rate_hz=nullptr,absl::optional<Operation> action_override=absl::nullopt)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007335"></a>

## webrtc::NetEqImpl::SetCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 141 · prototype

```
void webrtc::NetEqImpl::SetCodecs(const std::map<int,SdpAudioFormat> & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007336"></a>

## webrtc::NetEqImpl::RegisterPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 143 · prototype

```
bool webrtc::NetEqImpl::RegisterPayloadType(int rtp_payload_type,const SdpAudioFormat & audio_format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007337"></a>

## webrtc::NetEqImpl::RemovePayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 148 · prototype

```
int webrtc::NetEqImpl::RemovePayloadType(uint8_t rtp_payload_type)
```

Комментарий исходника

```
Removes `rtp_payload_type` from the codec database. Returns 0 on success,
-1 on failure.
```

<a id="sym-2007338"></a>

## webrtc::NetEqImpl::RemoveAllPayloadTypes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 150 · prototype

```
void webrtc::NetEqImpl::RemoveAllPayloadTypes()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007339"></a>

## webrtc::NetEqImpl::SetMinimumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 152 · prototype

```
bool webrtc::NetEqImpl::SetMinimumDelay(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007340"></a>

## webrtc::NetEqImpl::SetMaximumDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 154 · prototype

```
bool webrtc::NetEqImpl::SetMaximumDelay(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007341"></a>

## webrtc::NetEqImpl::SetBaseMinimumDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 156 · prototype

```
bool webrtc::NetEqImpl::SetBaseMinimumDelayMs(int delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007342"></a>

## webrtc::NetEqImpl::GetBaseMinimumDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 158 · prototype

```
int webrtc::NetEqImpl::GetBaseMinimumDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007343"></a>

## webrtc::NetEqImpl::TargetDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 160 · prototype

```
int webrtc::NetEqImpl::TargetDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007344"></a>

## webrtc::NetEqImpl::FilteredCurrentDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 162 · prototype

```
int webrtc::NetEqImpl::FilteredCurrentDelayMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007345"></a>

## webrtc::NetEqImpl::NetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 166 · prototype

```
int webrtc::NetEqImpl::NetworkStatistics(NetEqNetworkStatistics * stats)
```

Комментарий исходника

```
Writes the current network statistics to `stats`. The statistics are reset
after the call.
```

<a id="sym-2007346"></a>

## webrtc::NetEqImpl::CurrentNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 168 · prototype

```
NetEqNetworkStatistics webrtc::NetEqImpl::CurrentNetworkStatistics() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007347"></a>

## webrtc::NetEqImpl::GetLifetimeStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 170 · prototype

```
NetEqLifetimeStatistics webrtc::NetEqImpl::GetLifetimeStatistics() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007348"></a>

## webrtc::NetEqImpl::GetOperationsAndState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 172 · prototype

```
NetEqOperationsAndState webrtc::NetEqImpl::GetOperationsAndState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007349"></a>

## webrtc::NetEqImpl::EnableVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 176 · prototype

```
void webrtc::NetEqImpl::EnableVad()
```

Комментарий исходника

```
Enables post-decode VAD. When enabled, GetAudio() will return
kOutputVADPassive when the signal contains no speech.
```

<a id="sym-2007350"></a>

## webrtc::NetEqImpl::DisableVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 179 · prototype

```
void webrtc::NetEqImpl::DisableVad()
```

Комментарий исходника

```
Disables post-decode VAD.
```

<a id="sym-2007351"></a>

## webrtc::NetEqImpl::GetPlayoutTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 181 · prototype

```
absl::optional<uint32_t> webrtc::NetEqImpl::GetPlayoutTimestamp() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007352"></a>

## webrtc::NetEqImpl::last_output_sample_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 183 · prototype

```
int webrtc::NetEqImpl::last_output_sample_rate_hz() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007353"></a>

## webrtc::NetEqImpl::GetDecoderFormat

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 185 · prototype

```
absl::optional<DecoderFormat> webrtc::NetEqImpl::GetDecoderFormat(int payload_type) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007354"></a>

## webrtc::NetEqImpl::FlushBuffers

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 189 · prototype

```
void webrtc::NetEqImpl::FlushBuffers()
```

Комментарий исходника

```
Flushes both the packet buffer and the sync buffer.
```

<a id="sym-2007355"></a>

## webrtc::NetEqImpl::EnableNack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 191 · prototype

```
void webrtc::NetEqImpl::EnableNack(size_t max_nack_list_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007356"></a>

## webrtc::NetEqImpl::DisableNack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 193 · prototype

```
void webrtc::NetEqImpl::DisableNack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007357"></a>

## webrtc::NetEqImpl::GetNackList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 195 · prototype

```
std::vector<uint16_t> webrtc::NetEqImpl::GetNackList(int64_t round_trip_time_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007358"></a>

## webrtc::NetEqImpl::SyncBufferSizeMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 197 · prototype

```
int webrtc::NetEqImpl::SyncBufferSizeMs() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007359"></a>

## webrtc::NetEqImpl::sync_buffer_for_test

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 200 · prototype

```
const SyncBuffer * webrtc::NetEqImpl::sync_buffer_for_test() const
```

Комментарий исходника

```
This accessor method is only intended for testing purposes.
```

<a id="sym-2007360"></a>

## webrtc::NetEqImpl::last_operation_for_test

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 201 · prototype

```
Operation webrtc::NetEqImpl::last_operation_for_test() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007361"></a>

## webrtc::NetEqImpl::InsertPacketInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 214 · prototype

```
int webrtc::NetEqImpl::InsertPacketInternal(const RTPHeader & rtp_header,rtc::ArrayView<const uint8_t> payload)
```

Комментарий исходника

```
Inserts a new packet into NetEq. This is used by the InsertPacket method
above. Returns 0 on success, otherwise an error code.
TODO(hlundin): Merge this with InsertPacket above?
```

<a id="sym-2007362"></a>

## webrtc::NetEqImpl::GetAudioInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 220 · prototype

```
int webrtc::NetEqImpl::GetAudioInternal(AudioFrame * audio_frame,bool * muted,absl::optional<Operation> action_override)
```

Комментарий исходника

```
Delivers 10 ms of audio data. The data is written to `audio_frame`.
Returns 0 on success, otherwise an error code.
```

<a id="sym-2007363"></a>

## webrtc::NetEqImpl::GetDecision

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 230 · prototype

```
int webrtc::NetEqImpl::GetDecision(Operation * operation,PacketList * packet_list,DtmfEvent * dtmf_event,bool * play_dtmf,absl::optional<Operation> action_override)
```

Комментарий исходника

```
Provides a decision to the GetAudioInternal method. The decision what to
do is written to `operation`. Packets to decode are written to
`packet_list`, and a DTMF event to play is written to `dtmf_event`. When
DTMF should be played, `play_dtmf` is set to true by the method.
Returns 0 on success, otherwise an error code.
```

<a id="sym-2007364"></a>

## webrtc::NetEqImpl::Decode

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 243 · prototype

```
int webrtc::NetEqImpl::Decode(PacketList * packet_list,Operation * operation,int * decoded_length,AudioDecoder::SpeechType * speech_type)
```

Комментарий исходника

```
Decodes the speech packets in `packet_list`, and writes the results to
`decoded_buffer`, which is allocated to hold `decoded_buffer_length`
elements. The length of the decoded data is written to `decoded_length`.
The speech type -- speech or (codec-internal) comfort noise -- is written
to `speech_type`. If `packet_list` contains any SID frames for RFC 3389
comfort noise, those are not decoded.
```

<a id="sym-2007365"></a>

## webrtc::NetEqImpl::DecodeCng

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 250 · prototype

```
int webrtc::NetEqImpl::DecodeCng(AudioDecoder * decoder,int * decoded_length,AudioDecoder::SpeechType * speech_type)
```

Комментарий исходника

```
Sub-method to Decode(). Performs codec internal CNG.
```

<a id="sym-2007366"></a>

## webrtc::NetEqImpl::DecodeLoop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 256 · prototype

```
int webrtc::NetEqImpl::DecodeLoop(PacketList * packet_list,const Operation & operation,AudioDecoder * decoder,int * decoded_length,AudioDecoder::SpeechType * speech_type)
```

Комментарий исходника

```
Sub-method to Decode(). Performs the actual decoding.
```

<a id="sym-2007367"></a>

## webrtc::NetEqImpl::DoNormal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 264 · prototype

```
void webrtc::NetEqImpl::DoNormal(const int16_t * decoded_buffer,size_t decoded_length,AudioDecoder::SpeechType speech_type,bool play_dtmf)
```

Комментарий исходника

```
Sub-method which calls the Normal class to perform the normal operation.
```

<a id="sym-2007368"></a>

## webrtc::NetEqImpl::DoMerge

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 270 · prototype

```
void webrtc::NetEqImpl::DoMerge(int16_t * decoded_buffer,size_t decoded_length,AudioDecoder::SpeechType speech_type,bool play_dtmf)
```

Комментарий исходника

```
Sub-method which calls the Merge class to perform the merge operation.
```

<a id="sym-2007369"></a>

## webrtc::NetEqImpl::DoCodecPlc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 275 · prototype

```
bool webrtc::NetEqImpl::DoCodecPlc()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007370"></a>

## webrtc::NetEqImpl::DoExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 278 · prototype

```
int webrtc::NetEqImpl::DoExpand(bool play_dtmf)
```

Комментарий исходника

```
Sub-method which calls the Expand class to perform the expand operation.
```

<a id="sym-2007371"></a>

## webrtc::NetEqImpl::DoAccelerate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 282 · prototype

```
int webrtc::NetEqImpl::DoAccelerate(int16_t * decoded_buffer,size_t decoded_length,AudioDecoder::SpeechType speech_type,bool play_dtmf,bool fast_accelerate)
```

Комментарий исходника

```
Sub-method which calls the Accelerate class to perform the accelerate
operation.
```

<a id="sym-2007372"></a>

## webrtc::NetEqImpl::DoPreemptiveExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 290 · prototype

```
int webrtc::NetEqImpl::DoPreemptiveExpand(int16_t * decoded_buffer,size_t decoded_length,AudioDecoder::SpeechType speech_type,bool play_dtmf)
```

Комментарий исходника

```
Sub-method which calls the PreemptiveExpand class to perform the
preemtive expand operation.
```

<a id="sym-2007373"></a>

## webrtc::NetEqImpl::DoRfc3389Cng

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 299 · prototype

```
int webrtc::NetEqImpl::DoRfc3389Cng(PacketList * packet_list,bool play_dtmf)
```

Комментарий исходника

```
Sub-method which calls the ComfortNoise class to generate RFC 3389 comfort
noise. `packet_list` can either contain one SID frame to update the
noise parameters, or no payload at all, in which case the previously
received parameters are used.
```

<a id="sym-2007374"></a>

## webrtc::NetEqImpl::DoCodecInternalCng

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 304 · prototype

```
void webrtc::NetEqImpl::DoCodecInternalCng(const int16_t * decoded_buffer,size_t decoded_length)
```

Комментарий исходника

```
Calls the audio decoder to generate codec-internal comfort noise when
no packet was received.
```

<a id="sym-2007375"></a>

## webrtc::NetEqImpl::DoDtmf

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 308 · prototype

```
int webrtc::NetEqImpl::DoDtmf(const DtmfEvent & dtmf_event,bool * play_dtmf)
```

Комментарий исходника

```
Calls the DtmfToneGenerator class to generate DTMF tones.
```

<a id="sym-2007376"></a>

## webrtc::NetEqImpl::DtmfOverdub

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 312 · prototype

```
int webrtc::NetEqImpl::DtmfOverdub(const DtmfEvent & dtmf_event,size_t num_channels,int16_t * output) const
```

Комментарий исходника

```
Overdub DTMF on top of `output`.
```

<a id="sym-2007377"></a>

## webrtc::NetEqImpl::ExtractPackets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 320 · prototype

```
int webrtc::NetEqImpl::ExtractPackets(size_t required_samples,PacketList * packet_list)
```

Комментарий исходника

```
Extracts packets from `packet_buffer_` to produce at least
`required_samples` samples. The packets are inserted into `packet_list`.
Returns the number of samples that the packets in the list will produce, or
-1 in case of an error.
```

<a id="sym-2007378"></a>

## webrtc::NetEqImpl::SetSampleRateAndChannels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 325 · prototype

```
void webrtc::NetEqImpl::SetSampleRateAndChannels(int fs_hz,size_t channels)
```

Комментарий исходника

```
Resets various variables and objects to new values based on the sample rate
`fs_hz` and `channels` number audio channels.
```

<a id="sym-2007379"></a>

## webrtc::NetEqImpl::LastOutputType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 330 · prototype

```
OutputType webrtc::NetEqImpl::LastOutputType()
```

Комментарий исходника

```
Returns the output type for the audio produced by the latest call to
GetAudio().
```

<a id="sym-2007380"></a>

## webrtc::NetEqImpl::UpdatePlcComponents

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 333 · prototype

```
void webrtc::NetEqImpl::UpdatePlcComponents(int fs_hz,size_t channels)
```

Комментарий исходника

```
Updates Expand and Merge.
```

<a id="sym-2007381"></a>

## webrtc::NetEqImpl::CurrentNetworkStatisticsInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 336 · prototype

```
NetEqNetworkStatistics webrtc::NetEqImpl::CurrentNetworkStatisticsInternal() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007382"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 342 · prototype

```
const std::unique_ptr<TickTimer> tick_timer_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007383"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 344 · prototype

```
const std::unique_ptr<DecoderDatabase> decoder_database_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007384"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 345 · prototype

```
const std::unique_ptr<DtmfBuffer> dtmf_buffer_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007385"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 347 · prototype

```
const std::unique_ptr<DtmfToneGenerator> dtmf_tone_generator_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007386"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 348 · prototype

```
const std::unique_ptr<PacketBuffer> packet_buffer_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007387"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 350 · prototype

```
const std::unique_ptr<RedPayloadSplitter> red_payload_splitter_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007388"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 352 · prototype

```
const std::unique_ptr<TimestampScaler> timestamp_scaler_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007389"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 353 · prototype

```
const std::unique_ptr<PostDecodeVad> vad_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007390"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 354 · prototype

```
const std::unique_ptr<ExpandFactory> expand_factory_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007391"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 356 · prototype

```
const std::unique_ptr<AccelerateFactory> accelerate_factory_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007392"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 358 · prototype

```
const std::unique_ptr<PreemptiveExpandFactory> preemptive_expand_factory_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007393"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 359 · prototype

```
const std::unique_ptr<StatisticsCalculator> stats_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007394"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 361 · prototype

```
std::unique_ptr<BackgroundNoise> background_noise_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007395"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 362 · prototype

```
std::unique_ptr<NetEqController> controller_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007396"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 363 · prototype

```
std::unique_ptr<AudioMultiVector> algorithm_buffer_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007397"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 364 · prototype

```
std::unique_ptr<SyncBuffer> sync_buffer_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007398"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 365 · prototype

```
std::unique_ptr<Expand> expand_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007399"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 366 · prototype

```
std::unique_ptr<Normal> normal_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007400"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 367 · prototype

```
std::unique_ptr<Merge> merge_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007401"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 368 · prototype

```
std::unique_ptr<Accelerate> accelerate_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007402"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 369 · prototype

```
std::unique_ptr<PreemptiveExpand> preemptive_expand_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007403"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 370 · prototype

```
RandomVector random_vector_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007404"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 371 · prototype

```
std::unique_ptr<ComfortNoise> comfort_noise_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007405"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 372 · prototype

```
int fs_hz_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007406"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 373 · prototype

```
int fs_mult_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007407"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 374 · prototype

```
int last_output_sample_rate_hz_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007408"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 375 · prototype

```
size_t output_size_samples_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007409"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 376 · prototype

```
size_t decoder_frame_length_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007410"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 377 · prototype

```
Mode last_mode_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007411"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 378 · prototype

```
Operation last_operation_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007412"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 379 · prototype

```
size_t decoded_buffer_length_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007413"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 380 · prototype

```
std::unique_ptr<int16_t[]> decoded_buffer_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007414"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 381 · prototype

```
uint32_t playout_timestamp_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007415"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 382 · prototype

```
bool new_codec_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007416"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 383 · prototype

```
uint32_t timestamp_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007417"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 384 · prototype

```
bool reset_decoder_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007418"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 385 · prototype

```
absl::optional<uint8_t> current_rtp_payload_type_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007419"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 386 · prototype

```
absl::optional<uint8_t> current_cng_rtp_payload_type_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007420"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 387 · prototype

```
bool first_packet_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007421"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 388 · prototype

```
bool enable_fast_accelerate_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007422"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 389 · prototype

```
std::unique_ptr<NackTracker> nack_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007423"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 390 · prototype

```
bool nack_enabled_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007424"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 391 · prototype

```
const bool enable_muted_state_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007425"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 392 · prototype

```
AudioFrame::VADActivity last_vad_activity_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007426"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 395 · prototype

```
std::unique_ptr<TickTimer::Stopwatch> generated_noise_stopwatch_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007427"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 396 · prototype

```
std::vector<RtpPacketInfo> last_decoded_packet_infos_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007428"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 397 · prototype

```
ExpandUmaLogger expand_uma_logger_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007429"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 398 · prototype

```
ExpandUmaLogger speech_expand_uma_logger_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007430"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 399 · prototype

```
bool no_time_stretching_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007431"></a>

## webrtc::NetEqImpl::RTC_GUARDED_BY

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/neteq_impl.h, строка 400 · prototype

```
rtc::BufferT<int16_t> concealment_audio_ webrtc::NetEqImpl::RTC_GUARDED_BY(mutex_)
```

[Одноимённые определения макроса](macros.md#macro-1752)

<a id="sym-2007432"></a>

## webrtc::Normal::Normal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/normal.h, строка 35 · function

```
webrtc::Normal::Normal(int fs_hz,DecoderDatabase * decoder_database,const BackgroundNoise & background_noise,Expand * expand,StatisticsCalculator * statistics)
```

AST · строки 35–47

```
40 Инициализирует — : fs_hz_(fs_hz), decoder_database_(decoder_database), background_noise_(background_noise), expand_(expand), samples_per_ms_(rtc::CheckedDivExact(fs_hz_, 1000)), default_win_slope_Q14_( rtc::dchecked_cast<uint16_t>((1 << 14) / samples_per_ms_)), statistics_(statistics)
47 Пустое тело функции.
```

<a id="sym-2007433"></a>

## webrtc::Normal::~Normal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/normal.h, строка 49 · function

```
webrtc::Normal::~Normal()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-2007434"></a>

## webrtc::Normal::Normal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/normal.h, строка 51 · prototype

```
webrtc::Normal::Normal(const Normal &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007435"></a>

## webrtc::Normal::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/normal.h, строка 52 · prototype

```
Normal & webrtc::Normal::operator =(const Normal &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007436"></a>

## webrtc::Normal::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/normal.h, строка 60 · prototype

```
int webrtc::Normal::Process(const int16_t * input,size_t length,NetEq::Mode last_mode,AudioMultiVector * output)
```

Комментарий исходника

```
Performs the "Normal" operation. The decoder data is supplied in `input`,
having `length` samples in total for all channels (interleaved). The
result is written to `output`. The number of channels allocated in
`output` defines the number of channels that will be used when
de-interleaving `input`. `last_mode` contains the mode used in the previous
GetAudio call (i.e., not the current one).
```

<a id="sym-2007437"></a>

## webrtc::Packet::Priority::Priority

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 30 · function

```
webrtc::Packet::Priority::Priority()
```

AST · строки 30–30

```
30 Инициализирует — : codec_level(0), red_level(0)
30 Пустое тело функции.
```

<a id="sym-2007438"></a>

## webrtc::Packet::Priority::Priority

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 31 · function

```
webrtc::Packet::Priority::Priority(int codec_level,int red_level)
```

AST · строки 31–34

```
32 Инициализирует — : codec_level(codec_level), red_level(red_level)
33 Вызывает CheckInvariant()
```

<a id="sym-2007439"></a>

## webrtc::Packet::Priority::operator <

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 46 · function

```
bool webrtc::Packet::Priority::operator <(const Priority & b) const
```

AST · строки 46–53

```
47 Вызывает CheckInvariant()
48 Вызывает b.CheckInvariant()
49 Если (codec_level == b.codec_level)
50   Возвращает red_level < b.red_level
52 Возвращает codec_level < b.codec_level
```

<a id="sym-2007440"></a>

## webrtc::Packet::Priority::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 54 · function

```
bool webrtc::Packet::Priority::operator ==(const Priority & b) const
```

AST · строки 54–58

```
55 Вызывает CheckInvariant()
56 Вызывает b.CheckInvariant()
57 Возвращает codec_level == b.codec_level && red_level == b.red_level
```

<a id="sym-2007441"></a>

## webrtc::Packet::Priority::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 59 · function

```
bool webrtc::Packet::Priority::operator !=(const Priority & b) const
```

AST · строки 59–59

```
59 Возвращает !(*this == b)
```

<a id="sym-2007442"></a>

## webrtc::Packet::Priority::operator >

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 60 · function

```
bool webrtc::Packet::Priority::operator >(const Priority & b) const
```

AST · строки 60–60

```
60 Возвращает b < *this
```

<a id="sym-2007443"></a>

## webrtc::Packet::Priority::operator <=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 61 · function

```
bool webrtc::Packet::Priority::operator <=(const Priority & b) const
```

AST · строки 61–61

```
61 Возвращает !(b > *this)
```

<a id="sym-2007444"></a>

## webrtc::Packet::Priority::operator >=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 62 · function

```
bool webrtc::Packet::Priority::operator >=(const Priority & b) const
```

AST · строки 62–62

```
62 Возвращает !(b < *this)
```

<a id="sym-2007445"></a>

## webrtc::Packet::Priority::CheckInvariant

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 65 · function

```
void webrtc::Packet::Priority::CheckInvariant() const
```

AST · строки 65–68

```
66 Вызывает RTC_DCHECK_GE(codec_level, 0)
67 Вызывает RTC_DCHECK_GE(red_level, 0)
```

<a id="sym-2007446"></a>

## webrtc::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 81 · prototype

```
webrtc::Packet::Packet()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007447"></a>

## webrtc::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 82 · prototype

```
webrtc::Packet::Packet(Packet && b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007448"></a>

## webrtc::Packet::~Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 83 · prototype

```
webrtc::Packet::~Packet()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007449"></a>

## webrtc::Packet::Clone

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 89 · prototype

```
Packet webrtc::Packet::Clone() const
```

Комментарий исходника

```
Packets should generally be moved around but sometimes it's useful to make
a copy, for example for testing purposes. NOTE: Will only work for
un-parsed packets, i.e. `frame` must be unset. The payload will, however,
be copied. `waiting_time` will also not be copied.
```

<a id="sym-2007450"></a>

## webrtc::Packet::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 91 · prototype

```
Packet & webrtc::Packet::operator =(Packet && b)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007451"></a>

## webrtc::Packet::operator ==

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 98 · function

```
bool webrtc::Packet::operator ==(const Packet & rhs) const
```

AST · строки 98–102

```
99 Возвращает (this->timestamp == rhs.timestamp && this->sequence_number == rhs.sequence_number && this->priority == rhs.priority)
```

<a id="sym-2007452"></a>

## webrtc::Packet::operator !=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 103 · function

```
bool webrtc::Packet::operator !=(const Packet & rhs) const
```

AST · строки 103–103

```
103 Возвращает !operator==(rhs)
```

<a id="sym-2007453"></a>

## webrtc::Packet::operator <

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 104 · function

```
bool webrtc::Packet::operator <(const Packet & rhs) const
```

AST · строки 104–116

```
105 Если (this->timestamp == rhs.timestamp)
106   Если (this->sequence_number == rhs.sequence_number)
109     Возвращает this->priority < rhs.priority
111   Возвращает (static_cast<uint16_t>(rhs.sequence_number - this->sequence_number) < 0xFFFF / 2)
114 Возвращает (static_cast<uint32_t>(rhs.timestamp - this->timestamp) < 0xFFFFFFFF / 2)
```

<a id="sym-2007454"></a>

## webrtc::Packet::operator >

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 117 · function

```
bool webrtc::Packet::operator >(const Packet & rhs) const
```

AST с фрагментами · строки 117–117

```
117 Возвращает rhs.operator<(*this)
```

<a id="sym-2007455"></a>

## webrtc::Packet::operator <=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 118 · function

```
bool webrtc::Packet::operator <=(const Packet & rhs) const
```

AST · строки 118–118

```
118 Возвращает !operator>(rhs)
```

<a id="sym-2007456"></a>

## webrtc::Packet::operator >=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 119 · function

```
bool webrtc::Packet::operator >=(const Packet & rhs) const
```

AST · строки 119–119

```
119 Возвращает !operator<(rhs)
```

<a id="sym-2007457"></a>

## webrtc::Packet::empty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet.h, строка 121 · function

```
bool webrtc::Packet::empty() const
```

AST · строки 121–121

```
121 Возвращает !frame && payload.empty()
```

<a id="sym-2007458"></a>

## webrtc::PacketArrivalHistory::PacketArrivalHistory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 28 · prototype

```
webrtc::PacketArrivalHistory::PacketArrivalHistory(int window_size_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007459"></a>

## webrtc::PacketArrivalHistory::Insert

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 31 · prototype

```
void webrtc::PacketArrivalHistory::Insert(uint32_t rtp_timestamp,int64_t arrival_time_ms)
```

Комментарий исходника

```
Insert packet with `rtp_timestamp` and `arrival_time_ms` into the history.
```

<a id="sym-2007460"></a>

## webrtc::PacketArrivalHistory::GetDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 37 · prototype

```
int webrtc::PacketArrivalHistory::GetDelayMs(uint32_t rtp_timestamp,int64_t time_ms) const
```

Комментарий исходника

```
The delay for `rtp_timestamp` at `time_ms` is calculated as
`(time_ms - p.arrival_time_ms) - (rtp_timestamp - p.rtp_timestamp)`
where `p` is chosen as the packet arrival in the history that maximizes the
delay.
```

<a id="sym-2007461"></a>

## webrtc::PacketArrivalHistory::GetMaxDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 40 · prototype

```
int webrtc::PacketArrivalHistory::GetMaxDelayMs() const
```

Комментарий исходника

```
Get the maximum packet arrival delay observed in the history.
```

<a id="sym-2007462"></a>

## webrtc::PacketArrivalHistory::IsNewestRtpTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 42 · prototype

```
bool webrtc::PacketArrivalHistory::IsNewestRtpTimestamp(uint32_t rtp_timestamp) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007463"></a>

## webrtc::PacketArrivalHistory::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 44 · prototype

```
void webrtc::PacketArrivalHistory::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007464"></a>

## webrtc::PacketArrivalHistory::set_sample_rate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 46 · function

```
void webrtc::PacketArrivalHistory::set_sample_rate(int sample_rate)
```

AST · строки 46–48

```
47 Записывает в sample_rate_khz_ значение sample_rate / 1000
```

<a id="sym-2007465"></a>

## webrtc::PacketArrivalHistory::size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 50 · function

```
size_t webrtc::PacketArrivalHistory::size() const
```

Возвращает результат history_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 50–50

```
50 Возвращает history_.size()
```

<a id="sym-2007466"></a>

## webrtc::PacketArrivalHistory::PacketArrival::PacketArrival

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 54 · function

```
webrtc::PacketArrivalHistory::PacketArrival::PacketArrival(int64_t rtp_timestamp_ms,int64_t arrival_time_ms)
```

AST · строки 54–56

```
55 Инициализирует — : rtp_timestamp_ms(rtp_timestamp_ms), arrival_time_ms(arrival_time_ms)
56 Пустое тело функции.
```

<a id="sym-2007467"></a>

## webrtc::PacketArrivalHistory::PacketArrival::operator <=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 59 · function

```
bool webrtc::PacketArrivalHistory::PacketArrival::operator <=(const PacketArrival & other) const
```

AST · строки 59–62

```
60 Возвращает arrival_time_ms - rtp_timestamp_ms <= other.arrival_time_ms - other.rtp_timestamp_ms
```

<a id="sym-2007468"></a>

## webrtc::PacketArrivalHistory::PacketArrival::operator >=

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 63 · function

```
bool webrtc::PacketArrivalHistory::PacketArrival::operator >=(const PacketArrival & other) const
```

AST · строки 63–66

```
64 Возвращает arrival_time_ms - rtp_timestamp_ms >= other.arrival_time_ms - other.rtp_timestamp_ms
```

<a id="sym-2007469"></a>

## webrtc::PacketArrivalHistory::GetPacketArrivalDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 69 · prototype

```
int webrtc::PacketArrivalHistory::GetPacketArrivalDelayMs(const PacketArrival & packet_arrival) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007470"></a>

## webrtc::PacketArrivalHistory::MaybeUpdateCachedArrivals

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_arrival_history.h, строка 71 · prototype

```
void webrtc::PacketArrivalHistory::MaybeUpdateCachedArrivals(const PacketArrival & packet)
```

Комментарий исходника

```
Updates `min_packet_arrival_` and `max_packet_arrival_`.
```

<a id="sym-2007471"></a>

## webrtc::PacketBuffer::PacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 48 · prototype

```
webrtc::PacketBuffer::PacketBuffer(size_t max_number_of_packets,const TickTimer * tick_timer)
```

Комментарий исходника

```
Constructor creates a buffer which can hold a maximum of
`max_number_of_packets` packets.
```

<a id="sym-2007472"></a>

## webrtc::PacketBuffer::~PacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 51 · prototype

```
webrtc::PacketBuffer::~PacketBuffer()
```

Комментарий исходника

```
Deletes all packets in the buffer before destroying the buffer.
```

<a id="sym-2007473"></a>

## webrtc::PacketBuffer::PacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 53 · prototype

```
webrtc::PacketBuffer::PacketBuffer(const PacketBuffer &)
```

Явное объявление · строки 53–53

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007474"></a>

## webrtc::PacketBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 54 · prototype

```
PacketBuffer & webrtc::PacketBuffer::operator =(const PacketBuffer &)
```

Явное объявление · строки 54–54

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007475"></a>

## webrtc::PacketBuffer::Flush

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 57 · prototype

```
void webrtc::PacketBuffer::Flush(StatisticsCalculator * stats)
```

Комментарий исходника

```
Flushes the buffer and deletes all packets in it.
```

<a id="sym-2007476"></a>

## webrtc::PacketBuffer::PartialFlush

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 60 · prototype

```
void webrtc::PacketBuffer::PartialFlush(int target_level_ms,size_t sample_rate,size_t last_decoded_length,StatisticsCalculator * stats)
```

Комментарий исходника

```
Partial flush. Flush packets but leave some packets behind.
```

<a id="sym-2007477"></a>

## webrtc::PacketBuffer::Empty

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 66 · prototype

```
bool webrtc::PacketBuffer::Empty() const
```

Комментарий исходника

```
Returns true for an empty buffer.
```

<a id="sym-2007478"></a>

## webrtc::PacketBuffer::InsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 72 · prototype

```
int webrtc::PacketBuffer::InsertPacket(Packet && packet,StatisticsCalculator * stats,size_t last_decoded_length,size_t sample_rate,int target_level_ms,const DecoderDatabase & decoder_database)
```

Комментарий исходника

```
Inserts `packet` into the buffer. The buffer will take over ownership of
the packet object.
Returns PacketBuffer::kOK on success, PacketBuffer::kFlushed if the buffer
was flushed due to overfilling.
```

<a id="sym-2007479"></a>

## webrtc::PacketBuffer::InsertPacketList

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 87 · prototype

```
int webrtc::PacketBuffer::InsertPacketList(PacketList * packet_list,const DecoderDatabase & decoder_database,absl::optional<uint8_t> * current_rtp_payload_type,absl::optional<uint8_t> * current_cng_rtp_payload_type,StatisticsCalculator * stats,size_t last_decoded_length,size_t sample_rate,int target_level_ms)
```

Комментарий исходника

```
Inserts a list of packets into the buffer. The buffer will take over
ownership of the packet objects.
Returns PacketBuffer::kOK if all packets were inserted successfully.
If the buffer was flushed due to overfilling, only a subset of the list is
inserted, and PacketBuffer::kFlushed is returned.
The last three parameters are included for legacy compatibility.
TODO(hlundin): Redesign to not use current_*_payload_type and
decoder_database.
```

<a id="sym-2007480"></a>

## webrtc::PacketBuffer::NextTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 101 · prototype

```
int webrtc::PacketBuffer::NextTimestamp(uint32_t * next_timestamp) const
```

Комментарий исходника

```
Gets the timestamp for the first packet in the buffer and writes it to the
output variable `next_timestamp`.
Returns PacketBuffer::kBufferEmpty if the buffer is empty,
PacketBuffer::kOK otherwise.
```

<a id="sym-2007481"></a>

## webrtc::PacketBuffer::NextHigherTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 108 · prototype

```
int webrtc::PacketBuffer::NextHigherTimestamp(uint32_t timestamp,uint32_t * next_timestamp) const
```

Комментарий исходника

```
Gets the timestamp for the first packet in the buffer with a timestamp no
lower than the input limit `timestamp`. The result is written to the output
variable `next_timestamp`.
Returns PacketBuffer::kBufferEmpty if the buffer is empty,
PacketBuffer::kOK otherwise.
```

<a id="sym-2007482"></a>

## webrtc::PacketBuffer::PeekNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 113 · prototype

```
const Packet * webrtc::PacketBuffer::PeekNextPacket() const
```

Комментарий исходника

```
Returns a (constant) pointer to the first packet in the buffer. Returns
NULL if the buffer is empty.
```

<a id="sym-2007483"></a>

## webrtc::PacketBuffer::GetNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 117 · prototype

```
absl::optional<Packet> webrtc::PacketBuffer::GetNextPacket()
```

Комментарий исходника

```
Extracts the first packet in the buffer and returns it.
Returns an empty optional if the buffer is empty.
```

<a id="sym-2007484"></a>

## webrtc::PacketBuffer::DiscardNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 122 · prototype

```
int webrtc::PacketBuffer::DiscardNextPacket(StatisticsCalculator * stats)
```

Комментарий исходника

```
Discards the first packet in the buffer. The packet is deleted.
Returns PacketBuffer::kBufferEmpty if the buffer is empty,
PacketBuffer::kOK otherwise.
```

<a id="sym-2007485"></a>

## webrtc::PacketBuffer::DiscardOldPackets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 129 · prototype

```
void webrtc::PacketBuffer::DiscardOldPackets(uint32_t timestamp_limit,uint32_t horizon_samples,StatisticsCalculator * stats)
```

Комментарий исходника

```
Discards all packets that are (strictly) older than timestamp_limit,
but newer than timestamp_limit - horizon_samples. Setting horizon_samples
to zero implies that the horizon is set to half the timestamp range. That
is, if a packet is more than 2^31 timestamps into the future compared with
timestamp_limit (including wrap-around), it is considered old.
```

<a id="sym-2007486"></a>

## webrtc::PacketBuffer::DiscardAllOldPackets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 134 · prototype

```
void webrtc::PacketBuffer::DiscardAllOldPackets(uint32_t timestamp_limit,StatisticsCalculator * stats)
```

Комментарий исходника

```
Discards all packets that are (strictly) older than timestamp_limit.
```

<a id="sym-2007487"></a>

## webrtc::PacketBuffer::DiscardPacketsWithPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 138 · prototype

```
void webrtc::PacketBuffer::DiscardPacketsWithPayloadType(uint8_t payload_type,StatisticsCalculator * stats)
```

Комментарий исходника

```
Removes all packets with a specific payload type from the buffer.
```

<a id="sym-2007488"></a>

## webrtc::PacketBuffer::NumPacketsInBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 143 · prototype

```
size_t webrtc::PacketBuffer::NumPacketsInBuffer() const
```

Комментарий исходника

```
Returns the number of packets in the buffer, including duplicates and
redundant packets.
```

<a id="sym-2007489"></a>

## webrtc::PacketBuffer::NumSamplesInBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 147 · prototype

```
size_t webrtc::PacketBuffer::NumSamplesInBuffer(size_t last_decoded_length) const
```

Комментарий исходника

```
Returns the number of samples in the buffer, including samples carried in
duplicate and redundant packets.
```

<a id="sym-2007490"></a>

## webrtc::PacketBuffer::GetSpanSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 151 · prototype

```
size_t webrtc::PacketBuffer::GetSpanSamples(size_t last_decoded_length,size_t sample_rate,bool count_dtx_waiting_time) const
```

Комментарий исходника

```
Returns the total duration in samples that the packets in the buffer spans
across.
```

<a id="sym-2007491"></a>

## webrtc::PacketBuffer::ContainsDtxOrCngPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 156 · prototype

```
bool webrtc::PacketBuffer::ContainsDtxOrCngPacket(const DecoderDatabase * decoder_database) const
```

Комментарий исходника

```
Returns true if the packet buffer contains any DTX or CNG packets.
```

<a id="sym-2007492"></a>

## webrtc::PacketBuffer::IsObsoleteTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/packet_buffer.h, строка 165 · function

```
bool webrtc::PacketBuffer::IsObsoleteTimestamp(uint32_t timestamp,uint32_t timestamp_limit,uint32_t horizon_samples)
```

AST · строки 165–171

```
168 Возвращает IsNewerTimestamp(timestamp_limit, timestamp) && (horizon_samples == 0 || IsNewerTimestamp(timestamp, timestamp_limit - horizon_samples))
```

<a id="sym-2007493"></a>

## webrtc::PostDecodeVad::PostDecodeVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 24 · function

```
webrtc::PostDecodeVad::PostDecodeVad()
```

AST · строки 24–29

```
25 Инициализирует — : enabled_(false), running_(false), active_speech_(true), sid_interval_counter_(0), vad_instance_(NULL)
29 Пустое тело функции.
```

<a id="sym-2007494"></a>

## webrtc::PostDecodeVad::~PostDecodeVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 31 · prototype

```
webrtc::PostDecodeVad::~PostDecodeVad()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007495"></a>

## webrtc::PostDecodeVad::PostDecodeVad

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 33 · prototype

```
webrtc::PostDecodeVad::PostDecodeVad(const PostDecodeVad &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007496"></a>

## webrtc::PostDecodeVad::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 34 · prototype

```
PostDecodeVad & webrtc::PostDecodeVad::operator =(const PostDecodeVad &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007497"></a>

## webrtc::PostDecodeVad::Enable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 37 · prototype

```
void webrtc::PostDecodeVad::Enable()
```

Комментарий исходника

```
Enables post-decode VAD.
```

<a id="sym-2007498"></a>

## webrtc::PostDecodeVad::Disable

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 40 · prototype

```
void webrtc::PostDecodeVad::Disable()
```

Комментарий исходника

```
Disables post-decode VAD.
```

<a id="sym-2007499"></a>

## webrtc::PostDecodeVad::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 43 · prototype

```
void webrtc::PostDecodeVad::Init()
```

Комментарий исходника

```
Initializes post-decode VAD.
```

<a id="sym-2007500"></a>

## webrtc::PostDecodeVad::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 47 · prototype

```
void webrtc::PostDecodeVad::Update(int16_t * signal,size_t length,AudioDecoder::SpeechType speech_type,bool sid_frame,int fs_hz)
```

Комментарий исходника

```
Updates post-decode VAD with the audio data in `signal` having `length`
samples. The data is of type `speech_type`, at the sample rate `fs_hz`.
```

<a id="sym-2007501"></a>

## webrtc::PostDecodeVad::enabled

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 54 · function

```
bool webrtc::PostDecodeVad::enabled() const
```

AST · строки 54–54

```
54 Возвращает enabled_
```

<a id="sym-2007502"></a>

## webrtc::PostDecodeVad::running

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 55 · function

```
bool webrtc::PostDecodeVad::running() const
```

AST · строки 55–55

```
55 Возвращает running_
```

<a id="sym-2007503"></a>

## webrtc::PostDecodeVad::active_speech

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/post_decode_vad.h, строка 56 · function

```
bool webrtc::PostDecodeVad::active_speech() const
```

AST · строки 56–56

```
56 Возвращает active_speech_
```

<a id="sym-2007504"></a>

## webrtc::PreemptiveExpand::PreemptiveExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 30 · function

```
webrtc::PreemptiveExpand::PreemptiveExpand(int sample_rate_hz,size_t num_channels,const BackgroundNoise & background_noise,size_t overlap_samples)
```

AST · строки 30–36

```
34 Инициализирует — : TimeStretch(sample_rate_hz, num_channels, background_noise), old_data_length_per_channel_(0), overlap_samples_(overlap_samples)
36 Пустое тело функции.
```

<a id="sym-2007505"></a>

## webrtc::PreemptiveExpand::PreemptiveExpand

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 38 · prototype

```
webrtc::PreemptiveExpand::PreemptiveExpand(const PreemptiveExpand &)
```

Явное объявление · строки 38–38

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007506"></a>

## webrtc::PreemptiveExpand::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 39 · prototype

```
PreemptiveExpand & webrtc::PreemptiveExpand::operator =(const PreemptiveExpand &)
```

Явное объявление · строки 39–39

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007507"></a>

## webrtc::PreemptiveExpand::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 46 · prototype

```
ReturnCodes webrtc::PreemptiveExpand::Process(const int16_t * pw16_decoded,size_t len,size_t old_data_len,AudioMultiVector * output,size_t * length_change_samples)
```

Комментарий исходника

```
This method performs the actual PreemptiveExpand operation. The samples are
read from `input`, of length `input_length` elements, and are written to
`output`. The number of samples added through time-stretching is
is provided in the output `length_change_samples`. The method returns
the outcome of the operation as an enumerator value.
```

<a id="sym-2007508"></a>

## webrtc::PreemptiveExpand::SetParametersForPassiveSpeech

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 55 · prototype

```
void webrtc::PreemptiveExpand::SetParametersForPassiveSpeech(size_t input_length,int16_t * best_correlation,size_t * peak_index) const
```

Комментарий исходника

```
Sets the parameters `best_correlation` and `peak_index` to suitable
values when the signal contains no active speech.
```

<a id="sym-2007509"></a>

## webrtc::PreemptiveExpand::CheckCriteriaAndStretch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 61 · prototype

```
ReturnCodes webrtc::PreemptiveExpand::CheckCriteriaAndStretch(const int16_t * input,size_t input_length,size_t peak_index,int16_t best_correlation,bool active_speech,bool,AudioMultiVector * output) const
```

Комментарий исходника

```
Checks the criteria for performing the time-stretching operation and,
if possible, performs the time-stretching.
```

<a id="sym-2007510"></a>

## webrtc::PreemptiveExpandFactory::PreemptiveExpandFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 75 · function

```
webrtc::PreemptiveExpandFactory::PreemptiveExpandFactory()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-2007511"></a>

## webrtc::PreemptiveExpandFactory::~PreemptiveExpandFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 76 · function

```
webrtc::PreemptiveExpandFactory::~PreemptiveExpandFactory()
```

AST · строки 76–76

```
76 Пустое тело функции.
```

<a id="sym-2007512"></a>

## webrtc::PreemptiveExpandFactory::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/preemptive_expand.h, строка 78 · prototype

```
PreemptiveExpand * webrtc::PreemptiveExpandFactory::Create(int sample_rate_hz,size_t num_channels,const BackgroundNoise & background_noise,size_t overlap_samples) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007513"></a>

## webrtc::RandomVector::RandomVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 25 · function

```
webrtc::RandomVector::RandomVector()
```

AST · строки 25–25

```
25 Инициализирует — : seed_(777), seed_increment_(1)
25 Пустое тело функции.
```

<a id="sym-2007514"></a>

## webrtc::RandomVector::RandomVector

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 27 · prototype

```
webrtc::RandomVector::RandomVector(const RandomVector &)
```

Явное объявление · строки 27–27

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007515"></a>

## webrtc::RandomVector::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 28 · prototype

```
RandomVector & webrtc::RandomVector::operator =(const RandomVector &)
```

Явное объявление · строки 28–28

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007516"></a>

## webrtc::RandomVector::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 30 · prototype

```
void webrtc::RandomVector::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007517"></a>

## webrtc::RandomVector::Generate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 32 · prototype

```
void webrtc::RandomVector::Generate(size_t length,int16_t * output)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007518"></a>

## webrtc::RandomVector::IncreaseSeedIncrement

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 34 · prototype

```
void webrtc::RandomVector::IncreaseSeedIncrement(int16_t increase_by)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007519"></a>

## webrtc::RandomVector::seed_increment

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 37 · function

```
int16_t webrtc::RandomVector::seed_increment()
```

AST · строки 37–37

```
37 Возвращает seed_increment_
```

<a id="sym-2007520"></a>

## webrtc::RandomVector::set_seed_increment

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/random_vector.h, строка 38 · function

```
void webrtc::RandomVector::set_seed_increment(int16_t value)
```

Выполняет присваивание seed_increment_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 38–38

```
38 Записывает в seed_increment_ значение value
```

<a id="sym-2007521"></a>

## webrtc::RedPayloadSplitter::RedPayloadSplitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/red_payload_splitter.h, строка 28 · function

```
webrtc::RedPayloadSplitter::RedPayloadSplitter()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-2007522"></a>

## webrtc::RedPayloadSplitter::~RedPayloadSplitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/red_payload_splitter.h, строка 30 · function

```
webrtc::RedPayloadSplitter::~RedPayloadSplitter()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2007523"></a>

## webrtc::RedPayloadSplitter::RedPayloadSplitter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/red_payload_splitter.h, строка 32 · prototype

```
webrtc::RedPayloadSplitter::RedPayloadSplitter(const RedPayloadSplitter &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007524"></a>

## webrtc::RedPayloadSplitter::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/red_payload_splitter.h, строка 33 · prototype

```
RedPayloadSplitter & webrtc::RedPayloadSplitter::operator =(const RedPayloadSplitter &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007525"></a>

## webrtc::RedPayloadSplitter::SplitRed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/red_payload_splitter.h, строка 41 · prototype

```
bool webrtc::RedPayloadSplitter::SplitRed(PacketList * packet_list)
```

Комментарий исходника

```
Splits each packet in `packet_list` into its separate RED payloads. Each
RED payload is packetized into a Packet. The original elements in
`packet_list` are properly deleted, and replaced by the new packets.
Note that all packets in `packet_list` must be RED payloads, i.e., have
RED headers according to RFC 2198 at the very beginning of the payload.
Returns kOK or an error.
```

<a id="sym-2007526"></a>

## webrtc::RedPayloadSplitter::CheckRedPayloads

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/red_payload_splitter.h, строка 46 · prototype

```
void webrtc::RedPayloadSplitter::CheckRedPayloads(PacketList * packet_list,const DecoderDatabase & decoder_database)
```

Комментарий исходника

```
Checks all packets in `packet_list`. Packets that are DTMF events or
comfort noise payloads are kept. Except that, only one single payload type
is accepted. Any packet with another payload type is discarded.
```

<a id="sym-2007527"></a>

## webrtc::ReorderOptimizer::ReorderOptimizer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/reorder_optimizer.h, строка 24 · prototype

```
webrtc::ReorderOptimizer::ReorderOptimizer(int forget_factor,int ms_per_loss_percent,absl::optional<int> start_forget_weight)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007528"></a>

## webrtc::ReorderOptimizer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/reorder_optimizer.h, строка 28 · prototype

```
void webrtc::ReorderOptimizer::Update(int relative_delay_ms,bool reordered,int base_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007529"></a>

## webrtc::ReorderOptimizer::GetOptimalDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/reorder_optimizer.h, строка 30 · function

```
absl::optional<int> webrtc::ReorderOptimizer::GetOptimalDelayMs() const
```

AST · строки 30–30

```
30 Возвращает optimal_delay_ms_
```

<a id="sym-2007530"></a>

## webrtc::ReorderOptimizer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/reorder_optimizer.h, строка 32 · prototype

```
void webrtc::ReorderOptimizer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007531"></a>

## webrtc::ReorderOptimizer::MinimizeCostFunction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/reorder_optimizer.h, строка 35 · prototype

```
int webrtc::ReorderOptimizer::MinimizeCostFunction(int base_delay_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007532"></a>

## webrtc::StatisticsCalculator::StatisticsCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 27 · prototype

```
webrtc::StatisticsCalculator::StatisticsCalculator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007533"></a>

## webrtc::StatisticsCalculator::~StatisticsCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 29 · prototype

```
webrtc::StatisticsCalculator::~StatisticsCalculator()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007534"></a>

## webrtc::StatisticsCalculator::StatisticsCalculator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 31 · prototype

```
webrtc::StatisticsCalculator::StatisticsCalculator(const StatisticsCalculator &)
```

Явное объявление · строки 31–31

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007535"></a>

## webrtc::StatisticsCalculator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 32 · prototype

```
StatisticsCalculator & webrtc::StatisticsCalculator::operator =(const StatisticsCalculator &)
```

Явное объявление · строки 32–32

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007536"></a>

## webrtc::StatisticsCalculator::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 35 · prototype

```
void webrtc::StatisticsCalculator::Reset()
```

Комментарий исходника

```
Resets most of the counters.
```

<a id="sym-2007537"></a>

## webrtc::StatisticsCalculator::ResetMcu

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 38 · prototype

```
void webrtc::StatisticsCalculator::ResetMcu()
```

Комментарий исходника

```
Resets the counters that are not handled by Reset().
```

<a id="sym-2007538"></a>

## webrtc::StatisticsCalculator::ExpandedVoiceSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 42 · prototype

```
void webrtc::StatisticsCalculator::ExpandedVoiceSamples(size_t num_samples,bool is_new_concealment_event)
```

Комментарий исходника

```
Reports that `num_samples` samples were produced through expansion, and
that the expansion produced other than just noise samples.
```

<a id="sym-2007539"></a>

## webrtc::StatisticsCalculator::ExpandedNoiseSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 46 · prototype

```
void webrtc::StatisticsCalculator::ExpandedNoiseSamples(size_t num_samples,bool is_new_concealment_event)
```

Комментарий исходника

```
Reports that `num_samples` samples were produced through expansion, and
that the expansion produced only noise samples.
```

<a id="sym-2007540"></a>

## webrtc::StatisticsCalculator::ExpandedVoiceSamplesCorrection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 51 · prototype

```
void webrtc::StatisticsCalculator::ExpandedVoiceSamplesCorrection(int num_samples)
```

Комментарий исходника

```
Corrects the statistics for number of samples produced through non-noise
expansion by adding `num_samples` (negative or positive) to the current
value. The result is capped to zero to avoid negative values.
```

<a id="sym-2007541"></a>

## webrtc::StatisticsCalculator::ExpandedNoiseSamplesCorrection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 54 · prototype

```
void webrtc::StatisticsCalculator::ExpandedNoiseSamplesCorrection(int num_samples)
```

Комментарий исходника

```
Same as ExpandedVoiceSamplesCorrection but for noise samples.
```

<a id="sym-2007542"></a>

## webrtc::StatisticsCalculator::DecodedOutputPlayed

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 56 · prototype

```
void webrtc::StatisticsCalculator::DecodedOutputPlayed()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007543"></a>

## webrtc::StatisticsCalculator::EndExpandEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 59 · prototype

```
void webrtc::StatisticsCalculator::EndExpandEvent(int fs_hz)
```

Комментарий исходника

```
Mark end of expand event; triggers some stats to be reported.
```

<a id="sym-2007544"></a>

## webrtc::StatisticsCalculator::PreemptiveExpandedSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 63 · prototype

```
void webrtc::StatisticsCalculator::PreemptiveExpandedSamples(size_t num_samples)
```

Комментарий исходника

```
Reports that `num_samples` samples were produced through preemptive
expansion.
```

<a id="sym-2007545"></a>

## webrtc::StatisticsCalculator::AcceleratedSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 66 · prototype

```
void webrtc::StatisticsCalculator::AcceleratedSamples(size_t num_samples)
```

Комментарий исходника

```
Reports that `num_samples` samples were removed through accelerate.
```

<a id="sym-2007546"></a>

## webrtc::StatisticsCalculator::GeneratedNoiseSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 69 · prototype

```
void webrtc::StatisticsCalculator::GeneratedNoiseSamples(size_t num_samples)
```

Комментарий исходника

```
Reports that `num_samples` comfort noise samples were generated.
```

<a id="sym-2007547"></a>

## webrtc::StatisticsCalculator::PacketsDiscarded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 72 · prototype

```
void webrtc::StatisticsCalculator::PacketsDiscarded(size_t num_packets)
```

Комментарий исходника

```
Reports that `num_packets` packets were discarded.
```

<a id="sym-2007548"></a>

## webrtc::StatisticsCalculator::SecondaryPacketsDiscarded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 75 · prototype

```
void webrtc::StatisticsCalculator::SecondaryPacketsDiscarded(size_t num_packets)
```

Комментарий исходника

```
Reports that `num_packets` secondary (FEC) packets were discarded.
```

<a id="sym-2007549"></a>

## webrtc::StatisticsCalculator::SecondaryPacketsReceived

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 78 · prototype

```
void webrtc::StatisticsCalculator::SecondaryPacketsReceived(size_t num_packets)
```

Комментарий исходника

```
Reports that `num_packets` secondary (FEC) packets were received.
```

<a id="sym-2007550"></a>

## webrtc::StatisticsCalculator::IncreaseCounter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 83 · prototype

```
void webrtc::StatisticsCalculator::IncreaseCounter(size_t num_samples,int fs_hz)
```

Комментарий исходника

```
Increases the report interval counter with `num_samples` at a sample rate
of `fs_hz`. This is how the StatisticsCalculator gets notified that current
time is increasing.
```

<a id="sym-2007551"></a>

## webrtc::StatisticsCalculator::JitterBufferDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 86 · prototype

```
void webrtc::StatisticsCalculator::JitterBufferDelay(size_t num_samples,uint64_t waiting_time_ms,uint64_t target_delay_ms,uint64_t unlimited_target_delay_ms)
```

Комментарий исходника

```
Update jitter buffer delay counter.
```

<a id="sym-2007552"></a>

## webrtc::StatisticsCalculator::StoreWaitingTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 92 · prototype

```
void webrtc::StatisticsCalculator::StoreWaitingTime(int waiting_time_ms)
```

Комментарий исходника

```
Stores new packet waiting time in waiting time statistics.
```

<a id="sym-2007553"></a>

## webrtc::StatisticsCalculator::SecondaryDecodedSamples

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 95 · prototype

```
void webrtc::StatisticsCalculator::SecondaryDecodedSamples(int num_samples)
```

Комментарий исходника

```
Reports that `num_samples` samples were decoded from secondary packets.
```

<a id="sym-2007554"></a>

## webrtc::StatisticsCalculator::FlushedPacketBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 98 · prototype

```
void webrtc::StatisticsCalculator::FlushedPacketBuffer()
```

Комментарий исходника

```
Reports that the packet buffer was flushed.
```

<a id="sym-2007555"></a>

## webrtc::StatisticsCalculator::ReceivedPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 101 · prototype

```
void webrtc::StatisticsCalculator::ReceivedPacket()
```

Комментарий исходника

```
Reports that the jitter buffer received a packet.
```

<a id="sym-2007556"></a>

## webrtc::StatisticsCalculator::RelativePacketArrivalDelay

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 104 · prototype

```
void webrtc::StatisticsCalculator::RelativePacketArrivalDelay(size_t delay_ms)
```

Комментарий исходника

```
Reports that a received packet was delayed by `delay_ms` milliseconds.
```

<a id="sym-2007557"></a>

## webrtc::StatisticsCalculator::LogDelayedPacketOutageEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 109 · prototype

```
void webrtc::StatisticsCalculator::LogDelayedPacketOutageEvent(int num_samples,int fs_hz)
```

Комментарий исходника

```
Logs a delayed packet outage event of `num_samples` expanded at a sample
rate of `fs_hz`. A delayed packet outage event is defined as an expand
period caused not by an actual packet loss, but by a delayed packet.
```

<a id="sym-2007558"></a>

## webrtc::StatisticsCalculator::GetNetworkStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 115 · prototype

```
void webrtc::StatisticsCalculator::GetNetworkStatistics(size_t samples_per_packet,NetEqNetworkStatistics * stats)
```

Комментарий исходника

```
Returns the current network statistics in `stats`. The number of samples
per packet is `samples_per_packet`. The method does not populate
`preferred_buffer_size_ms`, `jitter_peaks_found` or `clockdrift_ppm`; use
the PopulateDelayManagerStats method for those.
```

<a id="sym-2007559"></a>

## webrtc::StatisticsCalculator::GetLifetimeStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 120 · prototype

```
NetEqLifetimeStatistics webrtc::StatisticsCalculator::GetLifetimeStatistics() const
```

Комментарий исходника

```
Returns a copy of this class's lifetime statistics. These statistics are
never reset.
```

<a id="sym-2007560"></a>

## webrtc::StatisticsCalculator::GetOperationsAndState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 122 · prototype

```
NetEqOperationsAndState webrtc::StatisticsCalculator::GetOperationsAndState() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007561"></a>

## webrtc::StatisticsCalculator::PeriodicUmaLogger::PeriodicUmaLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 130 · prototype

```
webrtc::StatisticsCalculator::PeriodicUmaLogger::PeriodicUmaLogger(absl::string_view uma_name,int report_interval_ms,int max_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007562"></a>

## webrtc::StatisticsCalculator::PeriodicUmaLogger::~PeriodicUmaLogger

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 133 · prototype

```
webrtc::StatisticsCalculator::PeriodicUmaLogger::~PeriodicUmaLogger()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007563"></a>

## webrtc::StatisticsCalculator::PeriodicUmaLogger::AdvanceClock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 134 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaLogger::AdvanceClock(int step_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007564"></a>

## webrtc::StatisticsCalculator::PeriodicUmaLogger::LogToUma

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 137 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaLogger::LogToUma(int value) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007565"></a>

## webrtc::StatisticsCalculator::PeriodicUmaLogger::Metric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 138 · prototype

```
int webrtc::StatisticsCalculator::PeriodicUmaLogger::Metric() const
```

Явное объявление · строки 138–138

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007566"></a>

## webrtc::StatisticsCalculator::PeriodicUmaLogger::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 139 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaLogger::Reset()
```

Явное объявление · строки 139–139

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007567"></a>

## webrtc::StatisticsCalculator::PeriodicUmaCount::PeriodicUmaCount

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 149 · prototype

```
webrtc::StatisticsCalculator::PeriodicUmaCount::PeriodicUmaCount(absl::string_view uma_name,int report_interval_ms,int max_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007568"></a>

## webrtc::StatisticsCalculator::PeriodicUmaCount::RegisterSample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 153 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaCount::RegisterSample()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007569"></a>

## webrtc::StatisticsCalculator::PeriodicUmaCount::Metric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 156 · prototype

```
int webrtc::StatisticsCalculator::PeriodicUmaCount::Metric() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007570"></a>

## webrtc::StatisticsCalculator::PeriodicUmaCount::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 157 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaCount::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007571"></a>

## webrtc::StatisticsCalculator::PeriodicUmaAverage::PeriodicUmaAverage

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 165 · prototype

```
webrtc::StatisticsCalculator::PeriodicUmaAverage::PeriodicUmaAverage(absl::string_view uma_name,int report_interval_ms,int max_value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007572"></a>

## webrtc::StatisticsCalculator::PeriodicUmaAverage::RegisterSample

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 169 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaAverage::RegisterSample(int value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007573"></a>

## webrtc::StatisticsCalculator::PeriodicUmaAverage::Metric

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 172 · prototype

```
int webrtc::StatisticsCalculator::PeriodicUmaAverage::Metric() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007574"></a>

## webrtc::StatisticsCalculator::PeriodicUmaAverage::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 173 · prototype

```
void webrtc::StatisticsCalculator::PeriodicUmaAverage::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007575"></a>

## webrtc::StatisticsCalculator::ConcealedSamplesCorrection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 185 · prototype

```
void webrtc::StatisticsCalculator::ConcealedSamplesCorrection(int num_samples,bool is_voice)
```

Комментарий исходника

```
Corrects the concealed samples counter in lifetime_stats_. The value of
num_samples_ is added directly to the stat if the correction is positive.
If the correction is negative, it is cached and will be subtracted against
future additions to the counter. This is meant to be called from
Expanded{Voice,Noise}Samples{Correction}.
```

<a id="sym-2007576"></a>

## webrtc::StatisticsCalculator::CalculateQ14Ratio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/statistics_calculator.h, строка 188 · prototype

```
uint16_t webrtc::StatisticsCalculator::CalculateQ14Ratio(size_t numerator,uint32_t denominator)
```

Комментарий исходника

```
Calculates numerator / denominator, and returns the value in Q14.
```

<a id="sym-2007577"></a>

## webrtc::SyncBuffer::SyncBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 28 · function

```
webrtc::SyncBuffer::SyncBuffer(size_t channels,size_t length)
```

AST · строки 28–32

```
29 Инициализирует — : AudioMultiVector(channels, length), next_index_(length), end_timestamp_(0), dtmf_index_(0)
32 Пустое тело функции.
```

<a id="sym-2007578"></a>

## webrtc::SyncBuffer::SyncBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 34 · prototype

```
webrtc::SyncBuffer::SyncBuffer(const SyncBuffer &)
```

Явное объявление · строки 34–34

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007579"></a>

## webrtc::SyncBuffer::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 35 · prototype

```
SyncBuffer & webrtc::SyncBuffer::operator =(const SyncBuffer &)
```

Явное объявление · строки 35–35

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007580"></a>

## webrtc::SyncBuffer::FutureLength

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 38 · prototype

```
size_t webrtc::SyncBuffer::FutureLength() const
```

Комментарий исходника

```
Returns the number of samples yet to play out from the buffer.
```

<a id="sym-2007581"></a>

## webrtc::SyncBuffer::PushBack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 44 · prototype

```
void webrtc::SyncBuffer::PushBack(const AudioMultiVector & append_this)
```

Комментарий исходника

```
Adds the contents of `append_this` to the back of the SyncBuffer. Removes
the same number of samples from the beginning of the SyncBuffer, to
maintain a constant buffer size. The `next_index_` is updated to reflect
the move of the beginning of "future" data.
```

<a id="sym-2007582"></a>

## webrtc::SyncBuffer::PushBackInterleaved

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 47 · prototype

```
void webrtc::SyncBuffer::PushBackInterleaved(const rtc::BufferT<int16_t> & append_this)
```

Комментарий исходника

```
Like PushBack, but reads the samples channel-interleaved from the input.
```

<a id="sym-2007583"></a>

## webrtc::SyncBuffer::PushFrontZeros

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 55 · prototype

```
void webrtc::SyncBuffer::PushFrontZeros(size_t length)
```

Комментарий исходника

```
Adds `length` zeros to the beginning of each channel. Removes
the same number of samples from the end of the SyncBuffer, to
maintain a constant buffer size. The `next_index_` is updated to reflect
the move of the beginning of "future" data.
Note that this operation may delete future samples that are waiting to
be played.
```

<a id="sym-2007584"></a>

## webrtc::SyncBuffer::InsertZerosAtIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 60 · prototype

```
void webrtc::SyncBuffer::InsertZerosAtIndex(size_t length,size_t position)
```

Комментарий исходника

```
Inserts `length` zeros into each channel at index `position`. The size of
the SyncBuffer is kept constant, which means that the last `length`
elements in each channel will be purged.
```

<a id="sym-2007585"></a>

## webrtc::SyncBuffer::ReplaceAtIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 69 · prototype

```
void webrtc::SyncBuffer::ReplaceAtIndex(const AudioMultiVector & insert_this,size_t length,size_t position)
```

Комментарий исходника

```
Overwrites each channel in this SyncBuffer with values taken from
`insert_this`. The values are taken from the beginning of `insert_this` and
are inserted starting at `position`. `length` values are written into each
channel. The size of the SyncBuffer is kept constant. That is, if `length`
and `position` are selected such that the new data would extend beyond the
end of the current SyncBuffer, the buffer is not extended.
The `next_index_` is not updated.
```

<a id="sym-2007586"></a>

## webrtc::SyncBuffer::ReplaceAtIndex

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 75 · prototype

```
void webrtc::SyncBuffer::ReplaceAtIndex(const AudioMultiVector & insert_this,size_t position)
```

Комментарий исходника

```
Same as the above method, but where all of `insert_this` is written (with
the same constraints as above, that the SyncBuffer is not extended).
```

<a id="sym-2007587"></a>

## webrtc::SyncBuffer::GetNextAudioInterleaved

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 82 · prototype

```
void webrtc::SyncBuffer::GetNextAudioInterleaved(size_t requested_len,AudioFrame * output)
```

Комментарий исходника

```
Reads `requested_len` samples from each channel and writes them interleaved
into `output`. The `next_index_` is updated to point to the sample to read
next time. The AudioFrame `output` is first reset, and the `data_`,
`num_channels_`, and `samples_per_channel_` fields are updated.
```

<a id="sym-2007588"></a>

## webrtc::SyncBuffer::IncreaseEndTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 85 · prototype

```
void webrtc::SyncBuffer::IncreaseEndTimestamp(uint32_t increment)
```

Комментарий исходника

```
Adds `increment` to `end_timestamp_`.
```

<a id="sym-2007589"></a>

## webrtc::SyncBuffer::Flush

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 90 · prototype

```
void webrtc::SyncBuffer::Flush()
```

Комментарий исходника

```
Flushes the buffer. The buffer will contain only zeros after the flush, and
`next_index_` will point to the end, like when the buffer was first
created.
```

<a id="sym-2007590"></a>

## webrtc::SyncBuffer::Channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 92 · function

```
const AudioVector & webrtc::SyncBuffer::Channel(size_t n) const
```

Границы Ctags · строки 92–92

```
92 Возвращает *channels_[n]
```

<a id="sym-2007591"></a>

## webrtc::SyncBuffer::Channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 93 · function

```
AudioVector & webrtc::SyncBuffer::Channel(size_t n)
```

Границы Ctags · строки 93–93

```
93 Возвращает *channels_[n]
```

<a id="sym-2007592"></a>

## webrtc::SyncBuffer::next_index

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 96 · function

```
size_t webrtc::SyncBuffer::next_index() const
```

AST · строки 96–96

```
96 Возвращает next_index_
```

<a id="sym-2007593"></a>

## webrtc::SyncBuffer::set_next_index

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 97 · prototype

```
void webrtc::SyncBuffer::set_next_index(size_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007594"></a>

## webrtc::SyncBuffer::end_timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 98 · function

```
uint32_t webrtc::SyncBuffer::end_timestamp() const
```

AST · строки 98–98

```
98 Возвращает end_timestamp_
```

<a id="sym-2007595"></a>

## webrtc::SyncBuffer::set_end_timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 99 · function

```
void webrtc::SyncBuffer::set_end_timestamp(uint32_t value)
```

Выполняет присваивание end_timestamp_ из value. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 99–99

```
99 Записывает в end_timestamp_ значение value
```

<a id="sym-2007596"></a>

## webrtc::SyncBuffer::dtmf_index

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 100 · function

```
size_t webrtc::SyncBuffer::dtmf_index() const
```

AST · строки 100–100

```
100 Возвращает dtmf_index_
```

<a id="sym-2007597"></a>

## webrtc::SyncBuffer::set_dtmf_index

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/sync_buffer.h, строка 101 · prototype

```
void webrtc::SyncBuffer::set_dtmf_index(size_t value)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007598"></a>

## webrtc::NetEqDecodingTest::NetEqDecodingTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 40 · prototype

```
webrtc::NetEqDecodingTest::NetEqDecodingTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007599"></a>

## webrtc::NetEqDecodingTest::SetUp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 41 · prototype

```
void webrtc::NetEqDecodingTest::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007600"></a>

## webrtc::NetEqDecodingTest::TearDown

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 42 · prototype

```
void webrtc::NetEqDecodingTest::TearDown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007601"></a>

## webrtc::NetEqDecodingTest::OpenInputFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 43 · prototype

```
void webrtc::NetEqDecodingTest::OpenInputFile(absl::string_view rtp_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007602"></a>

## webrtc::NetEqDecodingTest::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 44 · prototype

```
void webrtc::NetEqDecodingTest::Process()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007603"></a>

## webrtc::NetEqDecodingTest::DecodeAndCompare

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 46 · prototype

```
void webrtc::NetEqDecodingTest::DecodeAndCompare(absl::string_view rtp_file,absl::string_view output_checksum,absl::string_view network_stats_checksum,bool gen_ref)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007604"></a>

## webrtc::NetEqDecodingTest::PopulateRtpInfo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 51 · prototype

```
void webrtc::NetEqDecodingTest::PopulateRtpInfo(int frame_index,int timestamp,RTPHeader * rtp_info)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007605"></a>

## webrtc::NetEqDecodingTest::PopulateCng

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 54 · prototype

```
void webrtc::NetEqDecodingTest::PopulateCng(int frame_index,int timestamp,RTPHeader * rtp_info,uint8_t * payload,size_t * payload_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007606"></a>

## webrtc::NetEqDecodingTest::WrapTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 60 · prototype

```
void webrtc::NetEqDecodingTest::WrapTest(uint16_t start_seq_no,uint32_t start_timestamp,const std::set<uint16_t> & drop_seq_numbers,bool expect_seq_no_wrap,bool expect_timestamp_wrap)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007607"></a>

## webrtc::NetEqDecodingTest::LongCngWithClockDrift

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 66 · prototype

```
void webrtc::NetEqDecodingTest::LongCngWithClockDrift(double drift_factor,double network_freeze_ms,bool pull_audio_during_freeze,int delay_tolerance_ms,int max_time_to_speech_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007608"></a>

## webrtc::NetEqDecodingTestTwoInstances::NetEqDecodingTestTwoInstances

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 84 · function

```
webrtc::NetEqDecodingTestTwoInstances::NetEqDecodingTestTwoInstances()
```

AST · строки 84–84

```
84 Инициализирует — : NetEqDecodingTest()
84 Пустое тело функции.
```

<a id="sym-2007609"></a>

## webrtc::NetEqDecodingTestTwoInstances::SetUp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 86 · prototype

```
void webrtc::NetEqDecodingTestTwoInstances::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007610"></a>

## webrtc::NetEqDecodingTestTwoInstances::CreateSecondInstance

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/neteq_decoding_test.h, строка 88 · prototype

```
void webrtc::NetEqDecodingTestTwoInstances::CreateSecondInstance()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007611"></a>

## webrtc::ResultSink::ResultSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/result_sink.h, строка 26 · prototype

```
webrtc::ResultSink::ResultSink(absl::string_view output_file)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007612"></a>

## webrtc::ResultSink::~ResultSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/result_sink.h, строка 27 · prototype

```
webrtc::ResultSink::~ResultSink()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007613"></a>

## webrtc::ResultSink::AddResult

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/result_sink.h, строка 30 · prototype

```
void webrtc::ResultSink::AddResult(const T * test_results,size_t length)
```

[Разбор связанной реализации](symbols-2008.md#sym-2007616)

<a id="sym-2007614"></a>

## webrtc::ResultSink::AddResult

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/result_sink.h, строка 32 · prototype

```
void webrtc::ResultSink::AddResult(const NetEqNetworkStatistics & stats)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007615"></a>

## webrtc::ResultSink::VerifyChecksum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/result_sink.h, строка 34 · prototype

```
void webrtc::ResultSink::VerifyChecksum(absl::string_view ref_check_sum)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007616"></a>

## webrtc::ResultSink::AddResult

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/test/result_sink.h, строка 42 · function

```
void webrtc::ResultSink::AddResult(const T * test_results,size_t length)
```

AST · строки 42–47

```
43 Если (output_fp_)
44   Вызывает ASSERT_EQ(length, fwrite(test_results, sizeof(T), length, output_fp_))
46 Вызывает digest_->Update(test_results, sizeof(T) * length)
```

<a id="sym-2007617"></a>

## webrtc::TimeStretch::TimeStretch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 35 · function

```
webrtc::TimeStretch::TimeStretch(int sample_rate_hz,size_t num_channels,const BackgroundNoise & background_noise)
```

AST · строки 35–47

```
38 Инициализирует — : sample_rate_hz_(sample_rate_hz), fs_mult_(sample_rate_hz / 8000), num_channels_(num_channels), background_noise_(background_noise), max_input_value_(0)
43 Вызывает RTC_DCHECK(sample_rate_hz_ == 8000 || sample_rate_hz_ == 16000 || sample_rate_hz_ == 32000 || sample_rate_hz_ == 48000)
45 Вызывает RTC_DCHECK_GT(num_channels_, 0)
46 Вызывает memset(auto_correlation_, 0, sizeof(auto_correlation_))
```

<a id="sym-2007618"></a>

## webrtc::TimeStretch::~TimeStretch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 49 · function

```
webrtc::TimeStretch::~TimeStretch()
```

AST · строки 49–49

```
49 Пустое тело функции.
```

<a id="sym-2007619"></a>

## webrtc::TimeStretch::TimeStretch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 51 · prototype

```
webrtc::TimeStretch::TimeStretch(const TimeStretch &)
```

Явное объявление · строки 51–51

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007620"></a>

## webrtc::TimeStretch::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 52 · prototype

```
TimeStretch & webrtc::TimeStretch::operator =(const TimeStretch &)
```

Явное объявление · строки 52–52

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007621"></a>

## webrtc::TimeStretch::Process

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 56 · prototype

```
ReturnCodes webrtc::TimeStretch::Process(const int16_t * input,size_t input_len,bool fast_mode,AudioMultiVector * output,size_t * length_change_samples)
```

Комментарий исходника

```
This method performs the processing common to both Accelerate and
PreemptiveExpand.
```

<a id="sym-2007622"></a>

## webrtc::TimeStretch::SetParametersForPassiveSpeech

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 66 · prototype

```
void webrtc::TimeStretch::SetParametersForPassiveSpeech(size_t input_length,int16_t * best_correlation,size_t * peak_index) const
```

Явное объявление · строки 66–66

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007623"></a>

## webrtc::TimeStretch::CheckCriteriaAndStretch

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 73 · prototype

```
ReturnCodes webrtc::TimeStretch::CheckCriteriaAndStretch(const int16_t * input,size_t input_length,size_t peak_index,int16_t best_correlation,bool active_speech,bool fast_mode,AudioMultiVector * output) const
```

Явное объявление · строки 73–73

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007624"></a>

## webrtc::TimeStretch::AutoCorrelation

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 103 · prototype

```
void webrtc::TimeStretch::AutoCorrelation()
```

Комментарий исходника

```
Calculates the auto-correlation of `downsampled_input_` and writes the
result to `auto_correlation_`.
```

<a id="sym-2007625"></a>

## webrtc::TimeStretch::SpeechDetection

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/time_stretch.h, строка 106 · prototype

```
bool webrtc::TimeStretch::SpeechDetection(int32_t vec1_energy,int32_t vec2_energy,size_t peak_index,int scaling) const
```

Комментарий исходника

```
Performs a simple voice-activity detection based on the input parameters.
```

<a id="sym-2007626"></a>

## webrtc::TimestampScaler::TimestampScaler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 26 · function

```
webrtc::TimestampScaler::TimestampScaler(const DecoderDatabase & decoder_database)
```

AST · строки 26–32

```
27 Инициализирует — : first_packet_received_(false), numerator_(1), denominator_(1), external_ref_(0), internal_ref_(0), decoder_database_(decoder_database)
32 Пустое тело функции.
```

<a id="sym-2007627"></a>

## webrtc::TimestampScaler::~TimestampScaler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 34 · function

```
webrtc::TimestampScaler::~TimestampScaler()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2007628"></a>

## webrtc::TimestampScaler::TimestampScaler

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 36 · prototype

```
webrtc::TimestampScaler::TimestampScaler(const TimestampScaler &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007629"></a>

## webrtc::TimestampScaler::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 37 · prototype

```
TimestampScaler & webrtc::TimestampScaler::operator =(const TimestampScaler &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007630"></a>

## webrtc::TimestampScaler::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 40 · prototype

```
void webrtc::TimestampScaler::Reset()
```

Комментарий исходника

```
Start over.
```

<a id="sym-2007631"></a>

## webrtc::TimestampScaler::ToInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 43 · prototype

```
void webrtc::TimestampScaler::ToInternal(Packet * packet)
```

Комментарий исходника

```
Scale the timestamp in `packet` from external to internal.
```

<a id="sym-2007632"></a>

## webrtc::TimestampScaler::ToInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 47 · prototype

```
void webrtc::TimestampScaler::ToInternal(PacketList * packet_list)
```

Комментарий исходника

```
Scale the timestamp for all packets in `packet_list` from external to
internal.
```

<a id="sym-2007633"></a>

## webrtc::TimestampScaler::ToInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 51 · prototype

```
uint32_t webrtc::TimestampScaler::ToInternal(uint32_t external_timestamp,uint8_t rtp_payload_type)
```

Комментарий исходника

```
Returns the internal equivalent of `external_timestamp`, given the
RTP payload type `rtp_payload_type`.
```

<a id="sym-2007634"></a>

## webrtc::TimestampScaler::ToExternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/timestamp_scaler.h, строка 55 · prototype

```
uint32_t webrtc::TimestampScaler::ToExternal(uint32_t internal_timestamp) const
```

Комментарий исходника

```
Scales back to external timestamp. This is the inverse of ToInternal().
```

<a id="sym-2007635"></a>

## webrtc::test::AudioChecksum::AudioChecksum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_checksum.h, строка 28 · function

```
webrtc::test::AudioChecksum::AudioChecksum()
```

AST · строки 28–31

```
29 Инициализирует — : checksum_(rtc::MessageDigestFactory::Create(rtc::DIGEST_MD5)), checksum_result_(checksum_->Size()), finished_(false)
31 Пустое тело функции.
```

<a id="sym-2007636"></a>

## webrtc::test::AudioChecksum::AudioChecksum

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_checksum.h, строка 33 · prototype

```
webrtc::test::AudioChecksum::AudioChecksum(const AudioChecksum &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007637"></a>

## webrtc::test::AudioChecksum::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_checksum.h, строка 34 · prototype

```
AudioChecksum & webrtc::test::AudioChecksum::operator =(const AudioChecksum &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007638"></a>

## webrtc::test::AudioChecksum::WriteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_checksum.h, строка 36 · function

```
bool webrtc::test::AudioChecksum::WriteArray(const int16_t * audio,size_t num_samples)
```

AST · строки 36–45

```
37 Если (finished_)
38   Возвращает false
40 Ветка препроцессора — #ifndef WEBRTC_ARCH_LITTLE_ENDIAN
41   Операция — #error "Big-endian gives a different checksum"
43 Вызывает checksum_->Update(audio, num_samples * sizeof(*audio))
44 Возвращает true
```

<a id="sym-2007639"></a>

## webrtc::test::AudioChecksum::Finish

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_checksum.h, строка 48 · function

```
std::string webrtc::test::AudioChecksum::Finish()
```

AST · строки 48–54

```
49 Если (!finished_)
50   Записывает в finished_ значение true
51   Вызывает checksum_->Finish(checksum_result_.data(), checksum_result_.size())
53 Возвращает rtc::hex_encode(checksum_result_)
```

<a id="sym-2007640"></a>

## webrtc::test::AudioLoop::AudioLoop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_loop.h, строка 27 · function

```
webrtc::test::AudioLoop::AudioLoop()
```

AST · строки 27–28

```
28 Инициализирует — : next_index_(0), loop_length_samples_(0), block_length_samples_(0)
28 Пустое тело функции.
```

<a id="sym-2007641"></a>

## webrtc::test::AudioLoop::~AudioLoop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_loop.h, строка 30 · function

```
webrtc::test::AudioLoop::~AudioLoop()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-2007642"></a>

## webrtc::test::AudioLoop::AudioLoop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_loop.h, строка 32 · prototype

```
webrtc::test::AudioLoop::AudioLoop(const AudioLoop &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007643"></a>

## webrtc::test::AudioLoop::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_loop.h, строка 33 · prototype

```
AudioLoop & webrtc::test::AudioLoop::operator =(const AudioLoop &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007644"></a>

## webrtc::test::AudioLoop::Init

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_loop.h, строка 40 · prototype

```
bool webrtc::test::AudioLoop::Init(absl::string_view file_name,size_t max_loop_length_samples,size_t block_length_samples)
```

Комментарий исходника

```
Initializes the AudioLoop by reading from `file_name`. The loop will be no
longer than `max_loop_length_samples`, if the length of the file is
greater. Otherwise, the loop length is the same as the file length.
The audio will be delivered in blocks of `block_length_samples`.
Returns false if the initialization failed, otherwise true.
```

<a id="sym-2007645"></a>

## webrtc::test::AudioLoop::GetNextBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_loop.h, строка 46 · prototype

```
rtc::ArrayView<const int16_t> webrtc::test::AudioLoop::GetNextBlock()
```

Комментарий исходника

```
Returns a (pointer,size) pair for the next block of audio. The size is
equal to the `block_length_samples` Init() argument.
```

<a id="sym-2007646"></a>

## webrtc::test::AudioSink::AudioSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 23 · function

```
webrtc::test::AudioSink::AudioSink()
```

AST · строки 23–23

```
23 Пустое тело функции.
```

<a id="sym-2007647"></a>

## webrtc::test::AudioSink::~AudioSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 24 · function

```
webrtc::test::AudioSink::~AudioSink()
```

AST · строки 24–24

```
24 Пустое тело функции.
```

<a id="sym-2007648"></a>

## webrtc::test::AudioSink::AudioSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 26 · prototype

```
webrtc::test::AudioSink::AudioSink(const AudioSink &)
```

Явное объявление · строки 26–26

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007649"></a>

## webrtc::test::AudioSink::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 27 · prototype

```
AudioSink & webrtc::test::AudioSink::operator =(const AudioSink &)
```

Явное объявление · строки 27–27

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007650"></a>

## webrtc::test::AudioSink::WriteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 31 · prototype

```
bool webrtc::test::AudioSink::WriteArray(const int16_t * audio,size_t num_samples)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007651"></a>

## webrtc::test::AudioSink::WriteAudioFrame

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 35 · function

```
bool webrtc::test::AudioSink::WriteAudioFrame(const AudioFrame & audio_frame)
```

AST · строки 35–38

```
36 Возвращает WriteArray(audio_frame.data(), audio_frame.samples_per_channel_ * audio_frame.num_channels_)
```

<a id="sym-2007652"></a>

## webrtc::test::AudioSinkFork::AudioSinkFork

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 44 · function

```
webrtc::test::AudioSinkFork::AudioSinkFork(AudioSink * left,AudioSink * right)
```

AST · строки 44–45

```
45 Инициализирует — : left_sink_(left), right_sink_(right)
45 Пустое тело функции.
```

<a id="sym-2007653"></a>

## webrtc::test::AudioSinkFork::AudioSinkFork

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 47 · prototype

```
webrtc::test::AudioSinkFork::AudioSinkFork(const AudioSinkFork &)
```

Явное объявление · строки 47–47

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007654"></a>

## webrtc::test::AudioSinkFork::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 48 · prototype

```
AudioSinkFork & webrtc::test::AudioSinkFork::operator =(const AudioSinkFork &)
```

Явное объявление · строки 48–48

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007655"></a>

## webrtc::test::AudioSinkFork::WriteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 50 · prototype

```
bool webrtc::test::AudioSinkFork::WriteArray(const int16_t * audio,size_t num_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007656"></a>

## webrtc::test::VoidAudioSink::VoidAudioSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 60 · prototype

```
webrtc::test::VoidAudioSink::VoidAudioSink()
```

Явное объявление · строки 60–60

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007657"></a>

## webrtc::test::VoidAudioSink::VoidAudioSink

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 62 · prototype

```
webrtc::test::VoidAudioSink::VoidAudioSink(const VoidAudioSink &)
```

Явное объявление · строки 62–62

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007658"></a>

## webrtc::test::VoidAudioSink::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 63 · prototype

```
VoidAudioSink & webrtc::test::VoidAudioSink::operator =(const VoidAudioSink &)
```

Явное объявление · строки 63–63

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007659"></a>

## webrtc::test::VoidAudioSink::WriteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/audio_sink.h, строка 65 · prototype

```
bool webrtc::test::VoidAudioSink::WriteArray(const int16_t * audio,size_t num_samples)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007660"></a>

## webrtc::test::ConstantPcmPacketSource::ConstantPcmPacketSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/constant_pcm_packet_source.h, строка 28 · prototype

```
webrtc::test::ConstantPcmPacketSource::ConstantPcmPacketSource(size_t payload_len_samples,int16_t sample_value,int sample_rate_hz,int payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007661"></a>

## webrtc::test::ConstantPcmPacketSource::ConstantPcmPacketSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/constant_pcm_packet_source.h, строка 33 · prototype

```
webrtc::test::ConstantPcmPacketSource::ConstantPcmPacketSource(const ConstantPcmPacketSource &)
```

Явное объявление · строки 33–33

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007662"></a>

## webrtc::test::ConstantPcmPacketSource::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/constant_pcm_packet_source.h, строка 34 · prototype

```
ConstantPcmPacketSource & webrtc::test::ConstantPcmPacketSource::operator =(const ConstantPcmPacketSource &)
```

Явное объявление · строки 34–34

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007663"></a>

## webrtc::test::ConstantPcmPacketSource::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/constant_pcm_packet_source.h, строка 36 · prototype

```
std::unique_ptr<Packet> webrtc::test::ConstantPcmPacketSource::NextPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007664"></a>

## webrtc::test::ConstantPcmPacketSource::WriteHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/constant_pcm_packet_source.h, строка 39 · prototype

```
void webrtc::test::ConstantPcmPacketSource::WriteHeader(uint8_t * packet_memory)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007665"></a>

## webrtc::test::EncodeNetEqInput::Generator::~Generator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 29 · prototype

```
webrtc::test::EncodeNetEqInput::Generator::~Generator()
```

Явное объявление · строки 29–29

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007666"></a>

## webrtc::test::EncodeNetEqInput::Generator::Generate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 31 · prototype

```
rtc::ArrayView<const int16_t> webrtc::test::EncodeNetEqInput::Generator::Generate(size_t num_samples)
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007667"></a>

## webrtc::test::EncodeNetEqInput::EncodeNetEqInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 35 · prototype

```
webrtc::test::EncodeNetEqInput::EncodeNetEqInput(std::unique_ptr<Generator> generator,std::unique_ptr<AudioEncoder> encoder,int64_t input_duration_ms)
```

Комментарий исходника

```
The source will end after the given input duration.
```

<a id="sym-2007668"></a>

## webrtc::test::EncodeNetEqInput::NextPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 40 · prototype

```
absl::optional<int64_t> webrtc::test::EncodeNetEqInput::NextPacketTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007669"></a>

## webrtc::test::EncodeNetEqInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 42 · prototype

```
absl::optional<int64_t> webrtc::test::EncodeNetEqInput::NextOutputEventTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007670"></a>

## webrtc::test::EncodeNetEqInput::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 44 · prototype

```
std::unique_ptr<PacketData> webrtc::test::EncodeNetEqInput::PopPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007671"></a>

## webrtc::test::EncodeNetEqInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 46 · prototype

```
void webrtc::test::EncodeNetEqInput::AdvanceOutputEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007672"></a>

## webrtc::test::EncodeNetEqInput::ended

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 48 · prototype

```
bool webrtc::test::EncodeNetEqInput::ended() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007673"></a>

## webrtc::test::EncodeNetEqInput::NextHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 50 · prototype

```
absl::optional<RTPHeader> webrtc::test::EncodeNetEqInput::NextHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007674"></a>

## webrtc::test::EncodeNetEqInput::CreatePacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/encode_neteq_input.h, строка 55 · prototype

```
void webrtc::test::EncodeNetEqInput::CreatePacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007675"></a>

## webrtc::test::FakeDecodeFromFile::FakeDecodeFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 31 · function

```
webrtc::test::FakeDecodeFromFile::FakeDecodeFromFile(std::unique_ptr<InputAudioFile> input,int sample_rate_hz,bool stereo)
```

AST · строки 31–36

```
34 Инициализирует — : input_(std::move(input)), sample_rate_hz_(sample_rate_hz), stereo_(stereo)
36 Пустое тело функции.
```

<a id="sym-2007676"></a>

## webrtc::test::FakeDecodeFromFile::~FakeDecodeFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 38 · prototype

```
webrtc::test::FakeDecodeFromFile::~FakeDecodeFromFile()
```

Явное объявление · строки 38–38

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007677"></a>

## webrtc::test::FakeDecodeFromFile::ParsePayload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 40 · prototype

```
std::vector<ParseResult> webrtc::test::FakeDecodeFromFile::ParsePayload(rtc::Buffer && payload,uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007678"></a>

## webrtc::test::FakeDecodeFromFile::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 43 · function

```
void webrtc::test::FakeDecodeFromFile::Reset()
```

AST · строки 43–43

```
43 Пустое тело функции.
```

<a id="sym-2007679"></a>

## webrtc::test::FakeDecodeFromFile::SampleRateHz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 45 · function

```
int webrtc::test::FakeDecodeFromFile::SampleRateHz() const
```

AST · строки 45–45

```
45 Возвращает sample_rate_hz_
```

<a id="sym-2007680"></a>

## webrtc::test::FakeDecodeFromFile::Channels

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 47 · function

```
size_t webrtc::test::FakeDecodeFromFile::Channels() const
```

Выбирает возвращаемое выражение по условию stereo_. При истинном условии вычисляется 2, при ложном — 1.

AST · строки 47–47

```
47 Возвращает stereo_ ? 2 : 1
```

<a id="sym-2007681"></a>

## webrtc::test::FakeDecodeFromFile::DecodeInternal

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 49 · prototype

```
int webrtc::test::FakeDecodeFromFile::DecodeInternal(const uint8_t * encoded,size_t encoded_len,int sample_rate_hz,int16_t * decoded,SpeechType * speech_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007682"></a>

## webrtc::test::FakeDecodeFromFile::PacketDuration

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 55 · prototype

```
int webrtc::test::FakeDecodeFromFile::PacketDuration(const uint8_t * encoded,size_t encoded_len) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007683"></a>

## webrtc::test::FakeDecodeFromFile::PrepareEncoded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/fake_decode_from_file.h, строка 61 · prototype

```
void webrtc::test::FakeDecodeFromFile::PrepareEncoded(uint32_t timestamp,size_t samples,size_t original_payload_size_bytes,rtc::ArrayView<uint8_t> encoded)
```

Комментарий исходника

```
Helper method. Writes `timestamp`, `samples` and
`original_payload_size_bytes` to `encoded` in a format that the
FakeDecodeFromFile decoder will understand. `encoded` must be at least 12
bytes long.
```

<a id="sym-2007684"></a>

## webrtc::test::InitialPacketInserterNetEqInput::InitialPacketInserterNetEqInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 27 · prototype

```
webrtc::test::InitialPacketInserterNetEqInput::InitialPacketInserterNetEqInput(std::unique_ptr<NetEqInput> source,int number_of_initial_packets,int sample_rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007685"></a>

## webrtc::test::InitialPacketInserterNetEqInput::NextPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 30 · prototype

```
absl::optional<int64_t> webrtc::test::InitialPacketInserterNetEqInput::NextPacketTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007686"></a>

## webrtc::test::InitialPacketInserterNetEqInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 31 · prototype

```
absl::optional<int64_t> webrtc::test::InitialPacketInserterNetEqInput::NextOutputEventTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007687"></a>

## webrtc::test::InitialPacketInserterNetEqInput::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 32 · prototype

```
std::unique_ptr<PacketData> webrtc::test::InitialPacketInserterNetEqInput::PopPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007688"></a>

## webrtc::test::InitialPacketInserterNetEqInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 33 · prototype

```
void webrtc::test::InitialPacketInserterNetEqInput::AdvanceOutputEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007689"></a>

## webrtc::test::InitialPacketInserterNetEqInput::ended

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 34 · prototype

```
bool webrtc::test::InitialPacketInserterNetEqInput::ended() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007690"></a>

## webrtc::test::InitialPacketInserterNetEqInput::NextHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/initial_packet_inserter_neteq_input.h, строка 35 · prototype

```
absl::optional<RTPHeader> webrtc::test::InitialPacketInserterNetEqInput::NextHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007691"></a>

## webrtc::test::InputAudioFile::InputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 26 · prototype

```
webrtc::test::InputAudioFile::InputAudioFile(absl::string_view file_name,bool loop_at_end=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007692"></a>

## webrtc::test::InputAudioFile::~InputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 28 · prototype

```
webrtc::test::InputAudioFile::~InputAudioFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007693"></a>

## webrtc::test::InputAudioFile::InputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 30 · prototype

```
webrtc::test::InputAudioFile::InputAudioFile(const InputAudioFile &)
```

Явное объявление · строки 30–30

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007694"></a>

## webrtc::test::InputAudioFile::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 31 · prototype

```
InputAudioFile & webrtc::test::InputAudioFile::operator =(const InputAudioFile &)
```

Явное объявление · строки 31–31

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007695"></a>

## webrtc::test::InputAudioFile::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 37 · prototype

```
bool webrtc::test::InputAudioFile::Read(size_t samples,int16_t * destination)
```

Комментарий исходника

```
Reads `samples` elements from source file to `destination`. Returns true
if the read was successful, otherwise false. If the file end is reached,
the file is rewound and reading continues from the beginning.
The output `destination` must have the capacity to hold `samples` elements.
```

<a id="sym-2007696"></a>

## webrtc::test::InputAudioFile::Seek

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 43 · prototype

```
bool webrtc::test::InputAudioFile::Seek(int samples)
```

Комментарий исходника

```
Fast-forwards (`samples` > 0) or -backwards (`samples` < 0) the file by the
indicated number of samples. Just like Read(), Seek() starts over at the
beginning of the file if the end is reached. However, seeking backwards
past the beginning of the file is not possible.
```

<a id="sym-2007697"></a>

## webrtc::test::InputAudioFile::DuplicateInterleaved

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/input_audio_file.h, строка 50 · prototype

```
void webrtc::test::InputAudioFile::DuplicateInterleaved(const int16_t * source,size_t samples,size_t channels,int16_t * destination)
```

Комментарий исходника

```
Creates a multi-channel signal from a mono signal. Each sample is repeated
`channels` times to create an interleaved multi-channel signal where all
channels are identical. The output `destination` must have the capacity to
hold samples * channels elements. Note that `source` and `destination` can
be the same array (i.e., point to the same address).
```

<a id="sym-2007698"></a>

## webrtc::test::NetEqDelayAnalyzer::AfterInsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 30 · prototype

```
void webrtc::test::NetEqDelayAnalyzer::AfterInsertPacket(const test::NetEqInput::PacketData & packet,NetEq * neteq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007699"></a>

## webrtc::test::NetEqDelayAnalyzer::BeforeGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 33 · prototype

```
void webrtc::test::NetEqDelayAnalyzer::BeforeGetAudio(NetEq * neteq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007700"></a>

## webrtc::test::NetEqDelayAnalyzer::AfterGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 35 · prototype

```
void webrtc::test::NetEqDelayAnalyzer::AfterGetAudio(int64_t time_now_ms,const AudioFrame & audio_frame,bool muted,NetEq * neteq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007701"></a>

## webrtc::test::NetEqDelayAnalyzer::CreateGraphs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 41 · prototype

```
void webrtc::test::NetEqDelayAnalyzer::CreateGraphs(Delays * arrival_delay_ms,Delays * corrected_arrival_delay_ms,Delays * playout_delay_ms,Delays * target_delay_ms) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007702"></a>

## webrtc::test::NetEqDelayAnalyzer::CreateMatlabScript

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 49 · prototype

```
void webrtc::test::NetEqDelayAnalyzer::CreateMatlabScript(absl::string_view script_name) const
```

Комментарий исходника

```
Creates a matlab script with file name script_name. When executed in
Matlab, the script will generate graphs with the same timing information
as provided by CreateGraphs.
```

<a id="sym-2007703"></a>

## webrtc::test::NetEqDelayAnalyzer::CreatePythonScript

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 54 · prototype

```
void webrtc::test::NetEqDelayAnalyzer::CreatePythonScript(absl::string_view script_name) const
```

Комментарий исходника

```
Creates a python script with file name `script_name`. When executed in
Python, the script will generate graphs with the same timing information
as provided by CreateGraphs.
```

<a id="sym-2007704"></a>

## webrtc::test::NetEqDelayAnalyzer::TimingData::TimingData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_delay_analyzer.h, строка 58 · function

```
webrtc::test::NetEqDelayAnalyzer::TimingData::TimingData(int64_t at)
```

AST · строки 58–58

```
58 Инициализирует — : arrival_time_ms(at)
58 Пустое тело функции.
```

<a id="sym-2007705"></a>

## webrtc::test::NetEqEventLogInput::CreateFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_event_log_input.h, строка 31 · prototype

```
NetEqEventLogInput * webrtc::test::NetEqEventLogInput::CreateFromFile(absl::string_view file_name,absl::optional<uint32_t> ssrc_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007706"></a>

## webrtc::test::NetEqEventLogInput::CreateFromString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_event_log_input.h, строка 34 · prototype

```
NetEqEventLogInput * webrtc::test::NetEqEventLogInput::CreateFromString(absl::string_view file_contents,absl::optional<uint32_t> ssrc_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007707"></a>

## webrtc::test::NetEqEventLogInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_event_log_input.h, строка 38 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqEventLogInput::NextOutputEventTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007708"></a>

## webrtc::test::NetEqEventLogInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_event_log_input.h, строка 39 · prototype

```
void webrtc::test::NetEqEventLogInput::AdvanceOutputEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007709"></a>

## webrtc::test::NetEqEventLogInput::source

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_event_log_input.h, строка 42 · prototype

```
PacketSource * webrtc::test::NetEqEventLogInput::source()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007710"></a>

## webrtc::test::NetEqEventLogInput::NetEqEventLogInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_event_log_input.h, строка 45 · prototype

```
webrtc::test::NetEqEventLogInput::NetEqEventLogInput(std::unique_ptr<RtcEventLogSource> source)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007711"></a>

## webrtc::test::NetEqInput::PacketData::PacketData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 30 · prototype

```
webrtc::test::NetEqInput::PacketData::PacketData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007712"></a>

## webrtc::test::NetEqInput::PacketData::~PacketData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 31 · prototype

```
webrtc::test::NetEqInput::PacketData::~PacketData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007713"></a>

## webrtc::test::NetEqInput::PacketData::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 32 · prototype

```
std::string webrtc::test::NetEqInput::PacketData::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007714"></a>

## webrtc::test::NetEqInput::~NetEqInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 39 · prototype

```
webrtc::test::NetEqInput::~NetEqInput()
```

Явное объявление · строки 39–39

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007715"></a>

## webrtc::test::NetEqInput::NextPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 43 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqInput::NextPacketTime() const
```

Явное объявление · строки 43–43

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007716"></a>

## webrtc::test::NetEqInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 47 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqInput::NextOutputEventTime() const
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007717"></a>

## webrtc::test::NetEqInput::NextEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 51 · function

```
absl::optional<int64_t> webrtc::test::NetEqInput::NextEventTime() const
```

AST · строки 51–59

```
52 Объявляет — const auto a = NextPacketTime();
53 Объявляет — const auto b = NextOutputEventTime();
55 Если (a)
56   Возвращает b ? std::min(*a, *b) : a
58 Возвращает b ? b : absl::nullopt
```

<a id="sym-2007718"></a>

## webrtc::test::NetEqInput::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 65 · prototype

```
std::unique_ptr<PacketData> webrtc::test::NetEqInput::PopPacket()
```

Явное объявление · строки 65–65

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007719"></a>

## webrtc::test::NetEqInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 70 · prototype

```
void webrtc::test::NetEqInput::AdvanceOutputEvent()
```

Явное объявление · строки 70–70

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007720"></a>

## webrtc::test::NetEqInput::ended

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 75 · prototype

```
bool webrtc::test::NetEqInput::ended() const
```

Явное объявление · строки 75–75

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007721"></a>

## webrtc::test::NetEqInput::NextHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 79 · prototype

```
absl::optional<RTPHeader> webrtc::test::NetEqInput::NextHeader() const
```

Явное объявление · строки 79–79

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007722"></a>

## webrtc::test::TimeLimitedNetEqInput::TimeLimitedNetEqInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 87 · prototype

```
webrtc::test::TimeLimitedNetEqInput::TimeLimitedNetEqInput(std::unique_ptr<NetEqInput> input,int64_t duration_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007723"></a>

## webrtc::test::TimeLimitedNetEqInput::NextPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 89 · prototype

```
absl::optional<int64_t> webrtc::test::TimeLimitedNetEqInput::NextPacketTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007724"></a>

## webrtc::test::TimeLimitedNetEqInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 90 · prototype

```
absl::optional<int64_t> webrtc::test::TimeLimitedNetEqInput::NextOutputEventTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007725"></a>

## webrtc::test::TimeLimitedNetEqInput::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 91 · prototype

```
std::unique_ptr<PacketData> webrtc::test::TimeLimitedNetEqInput::PopPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007726"></a>

## webrtc::test::TimeLimitedNetEqInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 92 · prototype

```
void webrtc::test::TimeLimitedNetEqInput::AdvanceOutputEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007727"></a>

## webrtc::test::TimeLimitedNetEqInput::ended

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 93 · prototype

```
bool webrtc::test::TimeLimitedNetEqInput::ended() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007728"></a>

## webrtc::test::TimeLimitedNetEqInput::NextHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 94 · prototype

```
absl::optional<RTPHeader> webrtc::test::TimeLimitedNetEqInput::NextHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007729"></a>

## webrtc::test::TimeLimitedNetEqInput::MaybeSetEnded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_input.h, строка 97 · prototype

```
void webrtc::test::TimeLimitedNetEqInput::MaybeSetEnded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007730"></a>

## webrtc::test::NetEqPacketSourceInput::NetEqPacketSourceInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 33 · prototype

```
webrtc::test::NetEqPacketSourceInput::NetEqPacketSourceInput()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007731"></a>

## webrtc::test::NetEqPacketSourceInput::NextPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 34 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqPacketSourceInput::NextPacketTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007732"></a>

## webrtc::test::NetEqPacketSourceInput::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 35 · prototype

```
std::unique_ptr<PacketData> webrtc::test::NetEqPacketSourceInput::PopPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007733"></a>

## webrtc::test::NetEqPacketSourceInput::NextHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 36 · prototype

```
absl::optional<RTPHeader> webrtc::test::NetEqPacketSourceInput::NextHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007734"></a>

## webrtc::test::NetEqPacketSourceInput::ended

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 37 · function

```
bool webrtc::test::NetEqPacketSourceInput::ended() const
```

Возвращает результат применения оператора ! к next_output_event_ms_.

AST · строки 37–37

```
37 Возвращает !next_output_event_ms_
```

<a id="sym-2007735"></a>

## webrtc::test::NetEqPacketSourceInput::source

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 40 · prototype

```
PacketSource * webrtc::test::NetEqPacketSourceInput::source()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007736"></a>

## webrtc::test::NetEqPacketSourceInput::LoadNextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 41 · prototype

```
void webrtc::test::NetEqPacketSourceInput::LoadNextPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007737"></a>

## webrtc::test::NetEqRtpDumpInput::NetEqRtpDumpInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 52 · prototype

```
webrtc::test::NetEqRtpDumpInput::NetEqRtpDumpInput(absl::string_view file_name,const RtpHeaderExtensionMap & hdr_ext_map,absl::optional<uint32_t> ssrc_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007738"></a>

## webrtc::test::NetEqRtpDumpInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 56 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqRtpDumpInput::NextOutputEventTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007739"></a>

## webrtc::test::NetEqRtpDumpInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 57 · prototype

```
void webrtc::test::NetEqRtpDumpInput::AdvanceOutputEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007740"></a>

## webrtc::test::NetEqRtpDumpInput::source

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_packet_source_input.h, строка 60 · prototype

```
PacketSource * webrtc::test::NetEqRtpDumpInput::source()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007741"></a>

## webrtc::test::NetEqPerformanceTest::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_performance_test.h, строка 26 · prototype

```
int64_t webrtc::test::NetEqPerformanceTest::Run(int runtime_ms,int lossrate,double drift_factor)
```

Комментарий исходника

```
Runs a performance test with parameters as follows:
`runtime_ms`: the simulation time, i.e., the duration of the audio data.
`lossrate`: drop one out of `lossrate` packets, e.g., one out of 10.
`drift_factor`: clock drift in [0, 1].
Returns the runtime in ms.
```

<a id="sym-2007742"></a>

## webrtc::test::LossModel::~LossModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 38 · function

```
webrtc::test::LossModel::~LossModel()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-2007743"></a>

## webrtc::test::LossModel::Lost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 39 · prototype

```
bool webrtc::test::LossModel::Lost(int now_ms)
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007744"></a>

## webrtc::test::NoLoss::Lost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 44 · prototype

```
bool webrtc::test::NoLoss::Lost(int now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007745"></a>

## webrtc::test::UniformLoss::UniformLoss

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 49 · prototype

```
webrtc::test::UniformLoss::UniformLoss(double loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007746"></a>

## webrtc::test::UniformLoss::Lost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 50 · prototype

```
bool webrtc::test::UniformLoss::Lost(int now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007747"></a>

## webrtc::test::UniformLoss::set_loss_rate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 51 · function

```
void webrtc::test::UniformLoss::set_loss_rate(double loss_rate)
```

Выполняет присваивание loss_rate_ из loss_rate. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 51–51

```
51 Записывает в loss_rate_ значение loss_rate
```

<a id="sym-2007748"></a>

## webrtc::test::GilbertElliotLoss::GilbertElliotLoss

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 59 · prototype

```
webrtc::test::GilbertElliotLoss::GilbertElliotLoss(double prob_trans_11,double prob_trans_01)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007749"></a>

## webrtc::test::GilbertElliotLoss::Lost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 61 · prototype

```
bool webrtc::test::GilbertElliotLoss::Lost(int now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007750"></a>

## webrtc::test::FixedLossEvent::FixedLossEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 75 · function

```
webrtc::test::FixedLossEvent::FixedLossEvent(int start_ms,int duration_ms)
```

AST · строки 75–76

```
76 Инициализирует — : start_ms(start_ms), duration_ms(duration_ms)
76 Пустое тело функции.
```

<a id="sym-2007751"></a>

## webrtc::test::FixedLossEventCmp::operator ()

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 80 · function

```
bool webrtc::test::FixedLossEventCmp::operator ()(const FixedLossEvent & l_event,const FixedLossEvent & r_event) const
```

Результат определяет оператор < для левого операнда l_event.start_ms и правого операнда r_event.start_ms.

AST · строки 80–83

```
82 Возвращает l_event.start_ms < r_event.start_ms
```

<a id="sym-2007752"></a>

## webrtc::test::FixedLossModel::FixedLossModel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 88 · prototype

```
webrtc::test::FixedLossModel::FixedLossModel(std::set<FixedLossEvent,FixedLossEventCmp> loss_events)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007753"></a>

## webrtc::test::FixedLossModel::Lost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 90 · prototype

```
bool webrtc::test::FixedLossModel::Lost(int now_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007754"></a>

## webrtc::test::NetEqQualityTest::NetEqQualityTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 99 · prototype

```
webrtc::test::NetEqQualityTest::NetEqQualityTest(int block_duration_ms,int in_sampling_khz,int out_sampling_khz,const SdpAudioFormat & format,const rtc::scoped_refptr<AudioDecoderFactory> & decoder_factory=webrtc::CreateBuiltinAudioDecoderFactory ())
```

Реализация для этой записи пока не установлена.

<a id="sym-2007755"></a>

## webrtc::test::NetEqQualityTest::SetUp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 108 · prototype

```
void webrtc::test::NetEqQualityTest::SetUp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007756"></a>

## webrtc::test::NetEqQualityTest::EncodeBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 115 · prototype

```
int webrtc::test::NetEqQualityTest::EncodeBlock(int16_t * in_data,size_t block_size_samples,rtc::Buffer * payload,size_t max_bytes)
```

Явное объявление · строки 115–115

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007757"></a>

## webrtc::test::NetEqQualityTest::PacketLost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 122 · prototype

```
bool webrtc::test::NetEqQualityTest::PacketLost()
```

Комментарий исходника

```
PacketLost(...) determines weather a packet sent at an indicated time gets
lost or not.
```

<a id="sym-2007758"></a>

## webrtc::test::NetEqQualityTest::DecodeBlock

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 127 · prototype

```
int webrtc::test::NetEqQualityTest::DecodeBlock()
```

Комментарий исходника

```
DecodeBlock() decodes a block of audio using the payload stored in
`payload_` with the length of `payload_size_bytes_` (bytes). The decoded
audio is to be stored in `out_data_`.
```

<a id="sym-2007759"></a>

## webrtc::test::NetEqQualityTest::Transmit

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 131 · prototype

```
int webrtc::test::NetEqQualityTest::Transmit()
```

Комментарий исходника

```
Transmit() uses `rtp_generator_` to generate a packet and passes it to
`neteq_`.
```

<a id="sym-2007760"></a>

## webrtc::test::NetEqQualityTest::Simulate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 134 · prototype

```
void webrtc::test::NetEqQualityTest::Simulate()
```

Комментарий исходника

```
Runs encoding / transmitting / decoding.
```

<a id="sym-2007761"></a>

## webrtc::test::NetEqQualityTest::Log

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_quality_test.h, строка 137 · prototype

```
std::ofstream & webrtc::test::NetEqQualityTest::Log()
```

Комментарий исходника

```
Write to log file. Usage Log() << ...
```

<a id="sym-2007762"></a>

## webrtc::test::NetEqReplacementInput::NetEqReplacementInput

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 26 · prototype

```
webrtc::test::NetEqReplacementInput::NetEqReplacementInput(std::unique_ptr<NetEqInput> source,uint8_t replacement_payload_type,const std::set<uint8_t> & comfort_noise_types,const std::set<uint8_t> & forbidden_types)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007763"></a>

## webrtc::test::NetEqReplacementInput::NextPacketTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 31 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqReplacementInput::NextPacketTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007764"></a>

## webrtc::test::NetEqReplacementInput::NextOutputEventTime

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 32 · prototype

```
absl::optional<int64_t> webrtc::test::NetEqReplacementInput::NextOutputEventTime() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007765"></a>

## webrtc::test::NetEqReplacementInput::PopPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 33 · prototype

```
std::unique_ptr<PacketData> webrtc::test::NetEqReplacementInput::PopPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007766"></a>

## webrtc::test::NetEqReplacementInput::AdvanceOutputEvent

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 34 · prototype

```
void webrtc::test::NetEqReplacementInput::AdvanceOutputEvent()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007767"></a>

## webrtc::test::NetEqReplacementInput::ended

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 35 · prototype

```
bool webrtc::test::NetEqReplacementInput::ended() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007768"></a>

## webrtc::test::NetEqReplacementInput::NextHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 36 · prototype

```
absl::optional<RTPHeader> webrtc::test::NetEqReplacementInput::NextHeader() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007769"></a>

## webrtc::test::NetEqReplacementInput::ReplacePacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_replacement_input.h, строка 39 · prototype

```
void webrtc::test::NetEqReplacementInput::ReplacePacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007770"></a>

## webrtc::test::NetEqStatsGetter::ConcealmentEvent::ToString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 51 · prototype

```
std::string webrtc::test::NetEqStatsGetter::ConcealmentEvent::ToString() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007771"></a>

## webrtc::test::NetEqStatsGetter::NetEqStatsGetter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 57 · prototype

```
webrtc::test::NetEqStatsGetter::NetEqStatsGetter(std::unique_ptr<NetEqDelayAnalyzer> delay_analyzer)
```

Комментарий исходника

```
Takes a pointer to another callback object, which will be invoked after
this object finishes. This does not transfer ownership, and null is a
valid value.
```

<a id="sym-2007772"></a>

## webrtc::test::NetEqStatsGetter::set_stats_query_interval_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 59 · function

```
void webrtc::test::NetEqStatsGetter::set_stats_query_interval_ms(int64_t stats_query_interval_ms)
```

Выполняет присваивание stats_query_interval_ms_ из stats_query_interval_ms. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 59–61

```
60 Записывает в stats_query_interval_ms_ значение stats_query_interval_ms
```

<a id="sym-2007773"></a>

## webrtc::test::NetEqStatsGetter::BeforeGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 63 · prototype

```
void webrtc::test::NetEqStatsGetter::BeforeGetAudio(NetEq * neteq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007774"></a>

## webrtc::test::NetEqStatsGetter::AfterGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 65 · prototype

```
void webrtc::test::NetEqStatsGetter::AfterGetAudio(int64_t time_now_ms,const AudioFrame & audio_frame,bool muted,NetEq * neteq)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007775"></a>

## webrtc::test::NetEqStatsGetter::AverageSpeechExpandRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 70 · prototype

```
double webrtc::test::NetEqStatsGetter::AverageSpeechExpandRate() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007776"></a>

## webrtc::test::NetEqStatsGetter::delay_analyzer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 72 · function

```
NetEqDelayAnalyzer * webrtc::test::NetEqStatsGetter::delay_analyzer() const
```

Возвращает результат delay_analyzer_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 72–72

```
72 Возвращает delay_analyzer_.get()
```

<a id="sym-2007777"></a>

## webrtc::test::NetEqStatsGetter::concealment_events

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 74 · function

```
const std::vector<ConcealmentEvent> & webrtc::test::NetEqStatsGetter::concealment_events() const
```

Границы Ctags · строки 74–78

```
77 Возвращает concealment_events_
```

<a id="sym-2007778"></a>

## webrtc::test::NetEqStatsGetter::stats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 80 · function

```
const std::vector<std::pair<int64_t,NetEqNetworkStatistics>> * webrtc::test::NetEqStatsGetter::stats() const
```

Применяет унарный оператор & к stats_ и возвращает результат.

AST · строки 80–82

```
81 Возвращает &stats_
```

<a id="sym-2007779"></a>

## webrtc::test::NetEqStatsGetter::lifetime_stats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 85 · function

```
const std::vector<std::pair<int64_t,NetEqLifetimeStatistics>> * webrtc::test::NetEqStatsGetter::lifetime_stats() const
```

Применяет унарный оператор & к lifetime_stats_ и возвращает результат.

AST · строки 85–87

```
86 Возвращает &lifetime_stats_
```

<a id="sym-2007780"></a>

## webrtc::test::NetEqStatsGetter::AverageStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_getter.h, строка 89 · prototype

```
Stats webrtc::test::NetEqStatsGetter::AverageStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007781"></a>

## webrtc::test::NetEqStatsPlotter::NetEqStatsPlotter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_plotter.h, строка 27 · prototype

```
webrtc::test::NetEqStatsPlotter::NetEqStatsPlotter(bool make_matlab_plot,bool make_python_plot,bool show_concealment_events,absl::string_view base_file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007782"></a>

## webrtc::test::NetEqStatsPlotter::SimulationEnded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_plotter.h, строка 32 · prototype

```
void webrtc::test::NetEqStatsPlotter::SimulationEnded(int64_t simulation_time_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007783"></a>

## webrtc::test::NetEqStatsPlotter::stats_getter

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_stats_plotter.h, строка 34 · function

```
NetEqStatsGetter * webrtc::test::NetEqStatsPlotter::stats_getter()
```

Возвращает результат stats_getter_.get без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 34–34

```
34 Возвращает stats_getter_.get()
```

<a id="sym-2007784"></a>

## webrtc::test::NetEqTestErrorCallback::~NetEqTestErrorCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 34 · prototype

```
webrtc::test::NetEqTestErrorCallback::~NetEqTestErrorCallback()
```

Явное объявление · строки 34–34

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007785"></a>

## webrtc::test::NetEqTestErrorCallback::OnInsertPacketError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 35 · function

```
void webrtc::test::NetEqTestErrorCallback::OnInsertPacketError(const NetEqInput::PacketData & packet)
```

AST · строки 35–35

```
35 Пустое тело функции.
```

<a id="sym-2007786"></a>

## webrtc::test::NetEqTestErrorCallback::OnGetAudioError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 36 · function

```
void webrtc::test::NetEqTestErrorCallback::OnGetAudioError()
```

AST · строки 36–36

```
36 Пустое тело функции.
```

<a id="sym-2007787"></a>

## webrtc::test::DefaultNetEqTestErrorCallback::OnInsertPacketError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 40 · prototype

```
void webrtc::test::DefaultNetEqTestErrorCallback::OnInsertPacketError(const NetEqInput::PacketData & packet)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007788"></a>

## webrtc::test::DefaultNetEqTestErrorCallback::OnGetAudioError

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 41 · prototype

```
void webrtc::test::DefaultNetEqTestErrorCallback::OnGetAudioError()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007789"></a>

## webrtc::test::NetEqPostInsertPacket::~NetEqPostInsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 46 · prototype

```
webrtc::test::NetEqPostInsertPacket::~NetEqPostInsertPacket()
```

Явное объявление · строки 46–46

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007790"></a>

## webrtc::test::NetEqPostInsertPacket::AfterInsertPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 47 · prototype

```
void webrtc::test::NetEqPostInsertPacket::AfterInsertPacket(const NetEqInput::PacketData & packet,NetEq * neteq)
```

Явное объявление · строки 47–47

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007791"></a>

## webrtc::test::NetEqGetAudioCallback::~NetEqGetAudioCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 53 · prototype

```
webrtc::test::NetEqGetAudioCallback::~NetEqGetAudioCallback()
```

Явное объявление · строки 53–53

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007792"></a>

## webrtc::test::NetEqGetAudioCallback::BeforeGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 54 · prototype

```
void webrtc::test::NetEqGetAudioCallback::BeforeGetAudio(NetEq * neteq)
```

Явное объявление · строки 54–54

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007793"></a>

## webrtc::test::NetEqGetAudioCallback::AfterGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 55 · prototype

```
void webrtc::test::NetEqGetAudioCallback::AfterGetAudio(int64_t time_now_ms,const AudioFrame & audio_frame,bool muted,NetEq * neteq)
```

Явное объявление · строки 55–55

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007794"></a>

## webrtc::test::NetEqSimulationEndedCallback::~NetEqSimulationEndedCallback

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 63 · prototype

```
webrtc::test::NetEqSimulationEndedCallback::~NetEqSimulationEndedCallback()
```

Явное объявление · строки 63–63

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007795"></a>

## webrtc::test::NetEqSimulationEndedCallback::SimulationEnded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 64 · prototype

```
void webrtc::test::NetEqSimulationEndedCallback::SimulationEnded(int64_t simulation_time_ms)
```

Явное объявление · строки 64–64

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007796"></a>

## webrtc::test::NetEqTest::NetEqTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 83 · prototype

```
webrtc::test::NetEqTest::NetEqTest(const NetEq::Config & config,rtc::scoped_refptr<AudioDecoderFactory> decoder_factory,const DecoderMap & codecs,std::unique_ptr<std::ofstream> text_log,NetEqFactory * neteq_factory,std::unique_ptr<NetEqInput> input,std::unique_ptr<AudioSink> output,Callbacks callbacks)
```

Комментарий исходника

```
Sets up the test with given configuration, codec mappings, input, ouput,
and callback objects for error reporting.
```

<a id="sym-2007797"></a>

## webrtc::test::NetEqTest::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 95 · prototype

```
int64_t webrtc::test::NetEqTest::Run()
```

Комментарий исходника

```
Runs the test. Returns the duration of the produced audio in ms.
```

<a id="sym-2007798"></a>

## webrtc::test::NetEqTest::RunToNextGetAudio

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 99 · prototype

```
SimulationStepResult webrtc::test::NetEqTest::RunToNextGetAudio()
```

Комментарий исходника

```
Runs the simulation until we hit the next GetAudio event. If the simulation
is finished, is_simulation_finished will be set to true in the returned
SimulationStepResult.
```

<a id="sym-2007799"></a>

## webrtc::test::NetEqTest::SetNextAction

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 101 · prototype

```
void webrtc::test::NetEqTest::SetNextAction(Action next_operation)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007800"></a>

## webrtc::test::NetEqTest::GetNetEqState

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 102 · prototype

```
NetEqState webrtc::test::NetEqTest::GetNetEqState()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007801"></a>

## webrtc::test::NetEqTest::SimulationStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 105 · prototype

```
NetEqNetworkStatistics webrtc::test::NetEqTest::SimulationStats()
```

Комментарий исходника

```
Returns the statistics from NetEq.
```

<a id="sym-2007802"></a>

## webrtc::test::NetEqTest::LifetimeStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 106 · prototype

```
NetEqLifetimeStatistics webrtc::test::NetEqTest::LifetimeStats() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007803"></a>

## webrtc::test::NetEqTest::StandardDecoderMap

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 108 · prototype

```
DecoderMap webrtc::test::NetEqTest::StandardDecoderMap()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007804"></a>

## webrtc::test::NetEqTest::RegisterDecoders

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test.h, строка 111 · prototype

```
void webrtc::test::NetEqTest::RegisterDecoders(const DecoderMap & codecs)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007805"></a>

## webrtc::test::NetEqTestFactory::NetEqTestFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 33 · prototype

```
webrtc::test::NetEqTestFactory::NetEqTestFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007806"></a>

## webrtc::test::NetEqTestFactory::~NetEqTestFactory

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 34 · prototype

```
webrtc::test::NetEqTestFactory::~NetEqTestFactory()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007807"></a>

## webrtc::test::NetEqTestFactory::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 36 · prototype

```
webrtc::test::NetEqTestFactory::Config::Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007808"></a>

## webrtc::test::NetEqTestFactory::Config::Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 37 · prototype

```
webrtc::test::NetEqTestFactory::Config::Config(const Config & other)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007809"></a>

## webrtc::test::NetEqTestFactory::Config::~Config

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 38 · prototype

```
webrtc::test::NetEqTestFactory::Config::~Config()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007810"></a>

## webrtc::test::NetEqTestFactory::Config::default_pcmu

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 40 · function

```
int webrtc::test::NetEqTestFactory::Config::default_pcmu()
```

AST · строки 40–40

```
40 Возвращает 0
```

<a id="sym-2007811"></a>

## webrtc::test::NetEqTestFactory::Config::default_pcma

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 43 · function

```
int webrtc::test::NetEqTestFactory::Config::default_pcma()
```

AST · строки 43–43

```
43 Возвращает 8
```

<a id="sym-2007812"></a>

## webrtc::test::NetEqTestFactory::Config::default_ilbc

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 46 · function

```
int webrtc::test::NetEqTestFactory::Config::default_ilbc()
```

AST · строки 46–46

```
46 Возвращает 102
```

<a id="sym-2007813"></a>

## webrtc::test::NetEqTestFactory::Config::default_isac

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 49 · function

```
int webrtc::test::NetEqTestFactory::Config::default_isac()
```

AST · строки 49–49

```
49 Возвращает 103
```

<a id="sym-2007814"></a>

## webrtc::test::NetEqTestFactory::Config::default_isac_swb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 52 · function

```
int webrtc::test::NetEqTestFactory::Config::default_isac_swb()
```

AST · строки 52–52

```
52 Возвращает 104
```

<a id="sym-2007815"></a>

## webrtc::test::NetEqTestFactory::Config::default_opus

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 55 · function

```
int webrtc::test::NetEqTestFactory::Config::default_opus()
```

AST · строки 55–55

```
55 Возвращает 111
```

<a id="sym-2007816"></a>

## webrtc::test::NetEqTestFactory::Config::default_pcm16b

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 58 · function

```
int webrtc::test::NetEqTestFactory::Config::default_pcm16b()
```

AST · строки 58–58

```
58 Возвращает 93
```

<a id="sym-2007817"></a>

## webrtc::test::NetEqTestFactory::Config::default_pcm16b_wb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 61 · function

```
int webrtc::test::NetEqTestFactory::Config::default_pcm16b_wb()
```

AST · строки 61–61

```
61 Возвращает 94
```

<a id="sym-2007818"></a>

## webrtc::test::NetEqTestFactory::Config::default_pcm16b_swb32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 64 · function

```
int webrtc::test::NetEqTestFactory::Config::default_pcm16b_swb32()
```

AST · строки 64–64

```
64 Возвращает 95
```

<a id="sym-2007819"></a>

## webrtc::test::NetEqTestFactory::Config::default_pcm16b_swb48

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 67 · function

```
int webrtc::test::NetEqTestFactory::Config::default_pcm16b_swb48()
```

AST · строки 67–67

```
67 Возвращает 96
```

<a id="sym-2007820"></a>

## webrtc::test::NetEqTestFactory::Config::default_g722

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 70 · function

```
int webrtc::test::NetEqTestFactory::Config::default_g722()
```

AST · строки 70–70

```
70 Возвращает 9
```

<a id="sym-2007821"></a>

## webrtc::test::NetEqTestFactory::Config::default_avt

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 73 · function

```
int webrtc::test::NetEqTestFactory::Config::default_avt()
```

AST · строки 73–73

```
73 Возвращает 106
```

<a id="sym-2007822"></a>

## webrtc::test::NetEqTestFactory::Config::default_avt_16

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 76 · function

```
int webrtc::test::NetEqTestFactory::Config::default_avt_16()
```

AST · строки 76–76

```
76 Возвращает 114
```

<a id="sym-2007823"></a>

## webrtc::test::NetEqTestFactory::Config::default_avt_32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 79 · function

```
int webrtc::test::NetEqTestFactory::Config::default_avt_32()
```

AST · строки 79–79

```
79 Возвращает 115
```

<a id="sym-2007824"></a>

## webrtc::test::NetEqTestFactory::Config::default_avt_48

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 82 · function

```
int webrtc::test::NetEqTestFactory::Config::default_avt_48()
```

AST · строки 82–82

```
82 Возвращает 116
```

<a id="sym-2007825"></a>

## webrtc::test::NetEqTestFactory::Config::default_red

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 85 · function

```
int webrtc::test::NetEqTestFactory::Config::default_red()
```

AST · строки 85–85

```
85 Возвращает 117
```

<a id="sym-2007826"></a>

## webrtc::test::NetEqTestFactory::Config::default_cn_nb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 88 · function

```
int webrtc::test::NetEqTestFactory::Config::default_cn_nb()
```

AST · строки 88–88

```
88 Возвращает 13
```

<a id="sym-2007827"></a>

## webrtc::test::NetEqTestFactory::Config::default_cn_wb

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 91 · function

```
int webrtc::test::NetEqTestFactory::Config::default_cn_wb()
```

AST · строки 91–91

```
91 Возвращает 98
```

<a id="sym-2007828"></a>

## webrtc::test::NetEqTestFactory::Config::default_cn_swb32

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 94 · function

```
int webrtc::test::NetEqTestFactory::Config::default_cn_swb32()
```

AST · строки 94–94

```
94 Возвращает 99
```

<a id="sym-2007829"></a>

## webrtc::test::NetEqTestFactory::Config::default_cn_swb48

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 97 · function

```
int webrtc::test::NetEqTestFactory::Config::default_cn_swb48()
```

AST · строки 97–97

```
97 Возвращает 100
```

<a id="sym-2007830"></a>

## webrtc::test::NetEqTestFactory::Config::default_audio_level

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 104 · function

```
int webrtc::test::NetEqTestFactory::Config::default_audio_level()
```

AST · строки 104–104

```
104 Возвращает 1
```

<a id="sym-2007831"></a>

## webrtc::test::NetEqTestFactory::Config::default_abs_send_time

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 107 · function

```
int webrtc::test::NetEqTestFactory::Config::default_abs_send_time()
```

AST · строки 107–107

```
107 Возвращает 3
```

<a id="sym-2007832"></a>

## webrtc::test::NetEqTestFactory::Config::default_transport_seq_no

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 110 · function

```
int webrtc::test::NetEqTestFactory::Config::default_transport_seq_no()
```

AST · строки 110–110

```
110 Возвращает 5
```

<a id="sym-2007833"></a>

## webrtc::test::NetEqTestFactory::Config::default_video_content_type

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 113 · function

```
int webrtc::test::NetEqTestFactory::Config::default_video_content_type()
```

AST · строки 113–113

```
113 Возвращает 7
```

<a id="sym-2007834"></a>

## webrtc::test::NetEqTestFactory::Config::default_video_timing

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 116 · function

```
int webrtc::test::NetEqTestFactory::Config::default_video_timing()
```

AST · строки 116–116

```
116 Возвращает 8
```

<a id="sym-2007835"></a>

## webrtc::test::NetEqTestFactory::Config::default_max_nr_packets_in_buffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 125 · function

```
int webrtc::test::NetEqTestFactory::Config::default_max_nr_packets_in_buffer()
```

AST · строки 125–125

```
125 Возвращает 200
```

<a id="sym-2007836"></a>

## webrtc::test::NetEqTestFactory::Config::default_initial_dummy_packets

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 129 · function

```
int webrtc::test::NetEqTestFactory::Config::default_initial_dummy_packets()
```

AST · строки 129–129

```
129 Возвращает 0
```

<a id="sym-2007837"></a>

## webrtc::test::NetEqTestFactory::Config::default_skip_get_audio_events

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 132 · function

```
int webrtc::test::NetEqTestFactory::Config::default_skip_get_audio_events()
```

AST · строки 132–132

```
132 Возвращает 0
```

<a id="sym-2007838"></a>

## webrtc::test::NetEqTestFactory::InitializeTestFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 149 · prototype

```
std::unique_ptr<NetEqTest> webrtc::test::NetEqTestFactory::InitializeTestFromFile(absl::string_view input_filename,NetEqFactory * neteq_factory,const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007839"></a>

## webrtc::test::NetEqTestFactory::InitializeTestFromString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 153 · prototype

```
std::unique_ptr<NetEqTest> webrtc::test::NetEqTestFactory::InitializeTestFromString(absl::string_view input_string,NetEqFactory * neteq_factory,const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007840"></a>

## webrtc::test::NetEqTestFactory::InitializeTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/neteq_test_factory.h, строка 159 · prototype

```
std::unique_ptr<NetEqTest> webrtc::test::NetEqTestFactory::InitializeTest(std::unique_ptr<NetEqInput> input,NetEqFactory * neteq_factory,const Config & config)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007841"></a>

## webrtc::test::OutputAudioFile::OutputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_audio_file.h, строка 28 · function

```
webrtc::test::OutputAudioFile::OutputAudioFile(absl::string_view file_name)
```

AST · строки 28–30

```
29 Записывает в out_file_ значение fopen(std::string(file_name).c_str(), "wb")
```

<a id="sym-2007842"></a>

## webrtc::test::OutputAudioFile::~OutputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_audio_file.h, строка 32 · function

```
webrtc::test::OutputAudioFile::~OutputAudioFile()
```

AST · строки 32–35

```
33 Если (out_file_)
34   Вызывает fclose(out_file_)
```

<a id="sym-2007843"></a>

## webrtc::test::OutputAudioFile::OutputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_audio_file.h, строка 37 · prototype

```
webrtc::test::OutputAudioFile::OutputAudioFile(const OutputAudioFile &)
```

Явное объявление · строки 37–37

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007844"></a>

## webrtc::test::OutputAudioFile::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_audio_file.h, строка 38 · prototype

```
OutputAudioFile & webrtc::test::OutputAudioFile::operator =(const OutputAudioFile &)
```

Явное объявление · строки 38–38

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007845"></a>

## webrtc::test::OutputAudioFile::WriteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_audio_file.h, строка 40 · function

```
bool webrtc::test::OutputAudioFile::WriteArray(const int16_t * audio,size_t num_samples)
```

AST · строки 40–43

```
41 Вызывает RTC_DCHECK(out_file_)
42 Возвращает fwrite(audio, sizeof(*audio), num_samples, out_file_) == num_samples
```

<a id="sym-2007846"></a>

## webrtc::test::OutputWavFile::OutputWavFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_wav_file.h, строка 27 · function

```
webrtc::test::OutputWavFile::OutputWavFile(absl::string_view file_name,int sample_rate_hz,int num_channels=1)
```

AST · строки 27–30

```
30 Инициализирует — : wav_writer_(file_name, sample_rate_hz, num_channels)
30 Пустое тело функции.
```

<a id="sym-2007847"></a>

## webrtc::test::OutputWavFile::OutputWavFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_wav_file.h, строка 32 · prototype

```
webrtc::test::OutputWavFile::OutputWavFile(const OutputWavFile &)
```

Явное объявление · строки 32–32

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007848"></a>

## webrtc::test::OutputWavFile::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_wav_file.h, строка 33 · prototype

```
OutputWavFile & webrtc::test::OutputWavFile::operator =(const OutputWavFile &)
```

Явное объявление · строки 33–33

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007849"></a>

## webrtc::test::OutputWavFile::WriteArray

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/output_wav_file.h, строка 35 · function

```
bool webrtc::test::OutputWavFile::WriteArray(const int16_t * audio,size_t num_samples)
```

AST · строки 35–38

```
36 Вызывает wav_writer_.WriteSamples(audio, num_samples)
37 Возвращает true
```

<a id="sym-2007850"></a>

## webrtc::test::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 34 · prototype

```
webrtc::test::Packet::Packet(rtc::CopyOnWriteBuffer packet,size_t virtual_packet_length_bytes,double time_ms,const RtpHeaderExtensionMap * extension_map=nullptr)
```

Комментарий исходника

```
Creates a packet, with the packet payload (including header bytes) in
`packet`. The `time_ms` is an extra time associated with this packet,
typically used to denote arrival time.
`virtual_packet_length_bytes` is typically used when reading RTP dump files
that only contain the RTP headers, and no payload (a.k.a RTP dummy files or
RTP light). The `virtual_packet_length_bytes` tells what size the packet
had on wire, including the now discarded payload.
```

<a id="sym-2007851"></a>

## webrtc::test::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 39 · function

```
webrtc::test::Packet::Packet(rtc::CopyOnWriteBuffer packet,double time_ms,const RtpHeaderExtensionMap * extension_map=nullptr)
```

AST · строки 39–42

```
42 Инициализирует — : Packet(packet, packet.size(), time_ms, extension_map)
42 Пустое тело функции.
```

<a id="sym-2007852"></a>

## webrtc::test::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 49 · prototype

```
webrtc::test::Packet::Packet(const RTPHeader & header,size_t virtual_packet_length_bytes,size_t virtual_payload_length_bytes,double time_ms)
```

Комментарий исходника

```
Same as above, but creates the packet from an already parsed RTPHeader.
This is typically used when reading RTP dump files that only contain the
RTP headers, and no payload. The `virtual_packet_length_bytes` tells what
size the packet had on wire, including the now discarded payload,
The `virtual_payload_length_bytes` tells the size of the payload.
```

<a id="sym-2007853"></a>

## webrtc::test::Packet::~Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 54 · prototype

```
webrtc::test::Packet::~Packet()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007854"></a>

## webrtc::test::Packet::Packet

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 56 · prototype

```
webrtc::test::Packet::Packet(const Packet &)
```

Явное объявление · строки 56–56

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007855"></a>

## webrtc::test::Packet::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 57 · prototype

```
Packet & webrtc::test::Packet::operator =(const Packet &)
```

Явное объявление · строки 57–57

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007856"></a>

## webrtc::test::Packet::ExtractRedHeaders

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 63 · prototype

```
bool webrtc::test::Packet::ExtractRedHeaders(std::list<RTPHeader * > * headers) const
```

Комментарий исходника

```
Parses the first bytes of the RTP payload, interpreting them as RED headers
according to RFC 2198. The headers will be inserted into `headers`. The
caller of the method assumes ownership of the objects in the list, and
must delete them properly.
```

<a id="sym-2007857"></a>

## webrtc::test::Packet::DeleteRedHeaders

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 67 · prototype

```
void webrtc::test::Packet::DeleteRedHeaders(std::list<RTPHeader * > * headers)
```

Комментарий исходника

```
Deletes all RTPHeader objects in `headers`, but does not delete `headers`
itself.
```

<a id="sym-2007858"></a>

## webrtc::test::Packet::payload

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 69 · function

```
const uint8_t * webrtc::test::Packet::payload() const
```

Возвращает результат rtp_payload_.data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 69–69

```
69 Возвращает rtp_payload_.data()
```

<a id="sym-2007859"></a>

## webrtc::test::Packet::packet_length_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 71 · function

```
size_t webrtc::test::Packet::packet_length_bytes() const
```

Возвращает результат packet_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 71–71

```
71 Возвращает packet_.size()
```

<a id="sym-2007860"></a>

## webrtc::test::Packet::payload_length_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 73 · function

```
size_t webrtc::test::Packet::payload_length_bytes() const
```

Возвращает результат rtp_payload_.size без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 73–73

```
73 Возвращает rtp_payload_.size()
```

<a id="sym-2007861"></a>

## webrtc::test::Packet::virtual_packet_length_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 75 · function

```
size_t webrtc::test::Packet::virtual_packet_length_bytes() const
```

AST · строки 75–77

```
76 Возвращает virtual_packet_length_bytes_
```

<a id="sym-2007862"></a>

## webrtc::test::Packet::virtual_payload_length_bytes

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 79 · function

```
size_t webrtc::test::Packet::virtual_payload_length_bytes() const
```

AST · строки 79–81

```
80 Возвращает virtual_payload_length_bytes_
```

<a id="sym-2007863"></a>

## webrtc::test::Packet::header

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 83 · function

```
const RTPHeader & webrtc::test::Packet::header() const
```

Границы Ctags · строки 83–83

```
83 Возвращает header_
```

<a id="sym-2007864"></a>

## webrtc::test::Packet::time_ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 85 · function

```
double webrtc::test::Packet::time_ms() const
```

AST · строки 85–85

```
85 Возвращает time_ms_
```

<a id="sym-2007865"></a>

## webrtc::test::Packet::valid_header

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 86 · function

```
bool webrtc::test::Packet::valid_header() const
```

AST · строки 86–86

```
86 Возвращает valid_header_
```

<a id="sym-2007866"></a>

## webrtc::test::Packet::ParseHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 89 · prototype

```
bool webrtc::test::Packet::ParseHeader(const RtpHeaderExtensionMap * extension_map)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007867"></a>

## webrtc::test::Packet::CopyToHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet.h, строка 90 · prototype

```
void webrtc::test::Packet::CopyToHeader(RTPHeader * destination) const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007868"></a>

## webrtc::test::PacketSource::PacketSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet_source.h, строка 25 · prototype

```
webrtc::test::PacketSource::PacketSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007869"></a>

## webrtc::test::PacketSource::~PacketSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet_source.h, строка 26 · prototype

```
webrtc::test::PacketSource::~PacketSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007870"></a>

## webrtc::test::PacketSource::PacketSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet_source.h, строка 28 · prototype

```
webrtc::test::PacketSource::PacketSource(const PacketSource &)
```

Явное объявление · строки 28–28

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007871"></a>

## webrtc::test::PacketSource::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet_source.h, строка 29 · prototype

```
PacketSource & webrtc::test::PacketSource::operator =(const PacketSource &)
```

Явное объявление · строки 29–29

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007872"></a>

## webrtc::test::PacketSource::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet_source.h, строка 33 · prototype

```
std::unique_ptr<Packet> webrtc::test::PacketSource::NextPacket()
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007873"></a>

## webrtc::test::PacketSource::FilterOutPayloadType

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/packet_source.h, строка 35 · prototype

```
void webrtc::test::PacketSource::FilterOutPayloadType(uint8_t payload_type)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007874"></a>

## webrtc::test::ResampleInputAudioFile::ResampleInputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 26 · function

```
webrtc::test::ResampleInputAudioFile::ResampleInputAudioFile(absl::string_view file_name,int file_rate_hz,bool loop_at_end=true)
```

AST · строки 26–31

```
29 Инициализирует — : InputAudioFile(file_name, loop_at_end), file_rate_hz_(file_rate_hz), output_rate_hz_(-1)
31 Пустое тело функции.
```

<a id="sym-2007875"></a>

## webrtc::test::ResampleInputAudioFile::ResampleInputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 32 · function

```
webrtc::test::ResampleInputAudioFile::ResampleInputAudioFile(absl::string_view file_name,int file_rate_hz,int output_rate_hz,bool loop_at_end=true)
```

AST · строки 32–38

```
36 Инициализирует — : InputAudioFile(file_name, loop_at_end), file_rate_hz_(file_rate_hz), output_rate_hz_(output_rate_hz)
38 Пустое тело функции.
```

<a id="sym-2007876"></a>

## webrtc::test::ResampleInputAudioFile::ResampleInputAudioFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 40 · prototype

```
webrtc::test::ResampleInputAudioFile::ResampleInputAudioFile(const ResampleInputAudioFile &)
```

Явное объявление · строки 40–40

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007877"></a>

## webrtc::test::ResampleInputAudioFile::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 41 · prototype

```
ResampleInputAudioFile & webrtc::test::ResampleInputAudioFile::operator =(const ResampleInputAudioFile &)
```

Явное объявление · строки 41–41

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007878"></a>

## webrtc::test::ResampleInputAudioFile::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 43 · prototype

```
bool webrtc::test::ResampleInputAudioFile::Read(size_t samples,int output_rate_hz,int16_t * destination)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007879"></a>

## webrtc::test::ResampleInputAudioFile::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 44 · prototype

```
bool webrtc::test::ResampleInputAudioFile::Read(size_t samples,int16_t * destination)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007880"></a>

## webrtc::test::ResampleInputAudioFile::set_output_rate_hz

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/resample_input_audio_file.h, строка 45 · prototype

```
void webrtc::test::ResampleInputAudioFile::set_output_rate_hz(int rate_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007881"></a>

## webrtc::test::RtcEventLogSource::CreateFromFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 36 · prototype

```
std::unique_ptr<RtcEventLogSource> webrtc::test::RtcEventLogSource::CreateFromFile(absl::string_view file_name,absl::optional<uint32_t> ssrc_filter)
```

Комментарий исходника

```
Creates an RtcEventLogSource reading from `file_name`. If the file cannot
be opened, or has the wrong format, NULL will be returned.
```

<a id="sym-2007882"></a>

## webrtc::test::RtcEventLogSource::CreateFromString

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 40 · prototype

```
std::unique_ptr<RtcEventLogSource> webrtc::test::RtcEventLogSource::CreateFromString(absl::string_view file_contents,absl::optional<uint32_t> ssrc_filter)
```

Комментарий исходника

```
Same as above, but uses a string with the file contents.
```

<a id="sym-2007883"></a>

## webrtc::test::RtcEventLogSource::~RtcEventLogSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 44 · prototype

```
webrtc::test::RtcEventLogSource::~RtcEventLogSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007884"></a>

## webrtc::test::RtcEventLogSource::RtcEventLogSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 46 · prototype

```
webrtc::test::RtcEventLogSource::RtcEventLogSource(const RtcEventLogSource &)
```

Явное объявление · строки 46–46

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007885"></a>

## webrtc::test::RtcEventLogSource::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 47 · prototype

```
RtcEventLogSource & webrtc::test::RtcEventLogSource::operator =(const RtcEventLogSource &)
```

Явное объявление · строки 47–47

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007886"></a>

## webrtc::test::RtcEventLogSource::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 49 · prototype

```
std::unique_ptr<Packet> webrtc::test::RtcEventLogSource::NextPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007887"></a>

## webrtc::test::RtcEventLogSource::NextAudioOutputEventMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 54 · prototype

```
int64_t webrtc::test::RtcEventLogSource::NextAudioOutputEventMs()
```

Комментарий исходника

```
Returns the timestamp of the next audio output event, in milliseconds. The
maximum value of int64_t is returned if there are no more audio output
events available.
```

<a id="sym-2007888"></a>

## webrtc::test::RtcEventLogSource::RtcEventLogSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 57 · prototype

```
webrtc::test::RtcEventLogSource::RtcEventLogSource()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007889"></a>

## webrtc::test::RtcEventLogSource::Initialize

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtc_event_log_source.h, строка 59 · prototype

```
bool webrtc::test::RtcEventLogSource::Initialize(const ParsedRtcEventLog & parsed_log,absl::optional<uint32_t> ssrc_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007890"></a>

## webrtc::test::RtpFileSource::Create

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 34 · prototype

```
RtpFileSource * webrtc::test::RtpFileSource::Create(absl::string_view file_name,absl::optional<uint32_t> ssrc_filter=absl::nullopt)
```

Комментарий исходника

```
Creates an RtpFileSource reading from `file_name`. If the file cannot be
opened, or has the wrong format, NULL will be returned.
```

<a id="sym-2007891"></a>

## webrtc::test::RtpFileSource::ValidRtpDump

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 39 · prototype

```
bool webrtc::test::RtpFileSource::ValidRtpDump(absl::string_view file_name)
```

Комментарий исходника

```
Checks whether a files is a valid RTP dump or PCAP (Wireshark) file.
```

<a id="sym-2007892"></a>

## webrtc::test::RtpFileSource::ValidPcap

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 40 · prototype

```
bool webrtc::test::RtpFileSource::ValidPcap(absl::string_view file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007893"></a>

## webrtc::test::RtpFileSource::RtpFileSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 44 · prototype

```
webrtc::test::RtpFileSource::RtpFileSource(const RtpFileSource &)
```

Явное объявление · строки 44–44

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007894"></a>

## webrtc::test::RtpFileSource::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 45 · prototype

```
RtpFileSource & webrtc::test::RtpFileSource::operator =(const RtpFileSource &)
```

Явное объявление · строки 45–45

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007895"></a>

## webrtc::test::RtpFileSource::RegisterRtpHeaderExtension

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 48 · prototype

```
bool webrtc::test::RtpFileSource::RegisterRtpHeaderExtension(RTPExtensionType type,uint8_t id)
```

Комментарий исходника

```
Registers an RTP header extension and binds it to `id`.
```

<a id="sym-2007896"></a>

## webrtc::test::RtpFileSource::NextPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 50 · prototype

```
std::unique_ptr<Packet> webrtc::test::RtpFileSource::NextPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007897"></a>

## webrtc::test::RtpFileSource::RtpFileSource

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 57 · prototype

```
webrtc::test::RtpFileSource::RtpFileSource(absl::optional<uint32_t> ssrc_filter)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007898"></a>

## webrtc::test::RtpFileSource::OpenFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_file_source.h, строка 59 · prototype

```
bool webrtc::test::RtpFileSource::OpenFile(absl::string_view file_name)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007899"></a>

## webrtc::test::RtpGenerator::RtpGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 22 · function

```
webrtc::test::RtpGenerator::RtpGenerator(int samples_per_ms,uint16_t start_seq_number=0,uint32_t start_timestamp=0,uint32_t start_send_time_ms=0,uint32_t ssrc=0x12345678)
```

AST · строки 22–32

```
27 Инициализирует — : seq_number_(start_seq_number), timestamp_(start_timestamp), next_send_time_ms_(start_send_time_ms), ssrc_(ssrc), samples_per_ms_(samples_per_ms), drift_factor_(0.0)
32 Пустое тело функции.
```

<a id="sym-2007900"></a>

## webrtc::test::RtpGenerator::~RtpGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 34 · function

```
webrtc::test::RtpGenerator::~RtpGenerator()
```

AST · строки 34–34

```
34 Пустое тело функции.
```

<a id="sym-2007901"></a>

## webrtc::test::RtpGenerator::RtpGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 36 · prototype

```
webrtc::test::RtpGenerator::RtpGenerator(const RtpGenerator &)
```

Явное объявление · строки 36–36

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007902"></a>

## webrtc::test::RtpGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 37 · prototype

```
RtpGenerator & webrtc::test::RtpGenerator::operator =(const RtpGenerator &)
```

Явное объявление · строки 37–37

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007903"></a>

## webrtc::test::RtpGenerator::GetRtpHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 42 · prototype

```
uint32_t webrtc::test::RtpGenerator::GetRtpHeader(uint8_t payload_type,size_t payload_length_samples,RTPHeader * rtp_header)
```

Комментарий исходника

```
Writes the next RTP header to `rtp_header`, which will be of type
`payload_type`. Returns the send time for this packet (in ms). The value of
`payload_length_samples` determines the send time for the next packet.
```

<a id="sym-2007904"></a>

## webrtc::test::RtpGenerator::set_drift_factor

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 46 · prototype

```
void webrtc::test::RtpGenerator::set_drift_factor(double factor)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007905"></a>

## webrtc::test::TimestampJumpRtpGenerator::TimestampJumpRtpGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 59 · function

```
webrtc::test::TimestampJumpRtpGenerator::TimestampJumpRtpGenerator(int samples_per_ms,uint16_t start_seq_number,uint32_t start_timestamp,uint32_t jump_from_timestamp,uint32_t jump_to_timestamp)
```

AST · строки 59–66

```
64 Инициализирует — : RtpGenerator(samples_per_ms, start_seq_number, start_timestamp), jump_from_timestamp_(jump_from_timestamp), jump_to_timestamp_(jump_to_timestamp)
66 Пустое тело функции.
```

<a id="sym-2007906"></a>

## webrtc::test::TimestampJumpRtpGenerator::TimestampJumpRtpGenerator

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 68 · prototype

```
webrtc::test::TimestampJumpRtpGenerator::TimestampJumpRtpGenerator(const TimestampJumpRtpGenerator &)
```

Явное объявление · строки 68–68

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-2007907"></a>

## webrtc::test::TimestampJumpRtpGenerator::operator =

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 69 · prototype

```
TimestampJumpRtpGenerator & webrtc::test::TimestampJumpRtpGenerator::operator =(const TimestampJumpRtpGenerator &)
```

Явное объявление · строки 69–69

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-2007908"></a>

## webrtc::test::TimestampJumpRtpGenerator::GetRtpHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/tools/rtp_generator.h, строка 72 · prototype

```
uint32_t webrtc::test::TimestampJumpRtpGenerator::GetRtpHeader(uint8_t payload_type,size_t payload_length_samples,RTPHeader * rtp_header)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007909"></a>

## webrtc::UnderrunOptimizer::UnderrunOptimizer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/underrun_optimizer.h, строка 27 · prototype

```
webrtc::UnderrunOptimizer::UnderrunOptimizer(const TickTimer * tick_timer,int histogram_quantile,int forget_factor,absl::optional<int> start_forget_weight,absl::optional<int> resample_interval_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007910"></a>

## webrtc::UnderrunOptimizer::Update

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/underrun_optimizer.h, строка 33 · prototype

```
void webrtc::UnderrunOptimizer::Update(int relative_delay_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007911"></a>

## webrtc::UnderrunOptimizer::GetOptimalDelayMs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/underrun_optimizer.h, строка 35 · function

```
absl::optional<int> webrtc::UnderrunOptimizer::GetOptimalDelayMs() const
```

AST · строки 35–35

```
35 Возвращает optimal_delay_ms_
```

<a id="sym-2007912"></a>

## webrtc::UnderrunOptimizer::Reset

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/neteq/underrun_optimizer.h, строка 37 · prototype

```
void webrtc::UnderrunOptimizer::Reset()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007913"></a>

## webrtc::Channel::Channel

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 47 · prototype

```
webrtc::Channel::Channel(int16_t chID=-1)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007914"></a>

## webrtc::Channel::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 50 · prototype

```
int32_t webrtc::Channel::SendData(AudioFrameType frameType,uint8_t payloadType,uint32_t timeStamp,const uint8_t * payloadData,size_t payloadSize,int64_t absolute_capture_timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007915"></a>

## webrtc::Channel::RegisterReceiverACM

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 57 · prototype

```
void webrtc::Channel::RegisterReceiverACM(AudioCodingModule * acm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007916"></a>

## webrtc::Channel::ResetStats

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 59 · prototype

```
void webrtc::Channel::ResetStats()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007917"></a>

## webrtc::Channel::SetIsStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 61 · function

```
void webrtc::Channel::SetIsStereo(bool isStereo)
```

Выполняет присваивание _isStereo из isStereo. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 61–61

```
61 Записывает в _isStereo значение isStereo
```

<a id="sym-2007918"></a>

## webrtc::Channel::LastInTimestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 63 · prototype

```
uint32_t webrtc::Channel::LastInTimestamp()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007919"></a>

## webrtc::Channel::SetFECTestWithPacketLoss

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 65 · function

```
void webrtc::Channel::SetFECTestWithPacketLoss(bool usePacketLoss)
```

Выполняет присваивание _useFECTestWithPacketLoss из usePacketLoss. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 65–67

```
66 Записывает в _useFECTestWithPacketLoss значение usePacketLoss
```

<a id="sym-2007920"></a>

## webrtc::Channel::BitRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 69 · prototype

```
double webrtc::Channel::BitRate()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007921"></a>

## webrtc::Channel::set_send_timestamp

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 71 · function

```
void webrtc::Channel::set_send_timestamp(uint32_t new_send_ts)
```

Выполняет присваивание external_send_timestamp_ из new_send_ts. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 71–73

```
72 Записывает в external_send_timestamp_ значение new_send_ts
```

<a id="sym-2007922"></a>

## webrtc::Channel::set_sequence_number

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 75 · function

```
void webrtc::Channel::set_sequence_number(uint16_t new_sequence_number)
```

Выполняет присваивание external_sequence_number_ из new_sequence_number. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 75–77

```
76 Записывает в external_sequence_number_ значение new_sequence_number
```

<a id="sym-2007923"></a>

## webrtc::Channel::set_num_packets_to_drop

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 79 · function

```
void webrtc::Channel::set_num_packets_to_drop(int new_num_packets_to_drop)
```

Выполняет присваивание num_packets_to_drop_ из new_num_packets_to_drop. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 79–81

```
80 Записывает в num_packets_to_drop_ значение new_num_packets_to_drop
```

<a id="sym-2007924"></a>

## webrtc::Channel::CalcStatistics

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/Channel.h, строка 84 · prototype

```
void webrtc::Channel::CalcStatistics(const RTPHeader & rtp_header,size_t payloadSize)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007925"></a>

## webrtc::TestPacketization::TestPacketization

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 30 · prototype

```
webrtc::TestPacketization::TestPacketization(RTPStream * rtpStream,uint16_t frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007926"></a>

## webrtc::TestPacketization::~TestPacketization

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 31 · prototype

```
webrtc::TestPacketization::~TestPacketization()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007927"></a>

## webrtc::TestPacketization::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 32 · prototype

```
int32_t webrtc::TestPacketization::SendData(AudioFrameType frameType,uint8_t payloadType,uint32_t timeStamp,const uint8_t * payloadData,size_t payloadSize,int64_t absolute_capture_timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007928"></a>

## webrtc::TestPacketization::MakeRTPheader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 40 · prototype

```
void webrtc::TestPacketization::MakeRTPheader(uint8_t * rtpHeader,uint8_t payloadType,int16_t seqNo,uint32_t timeStamp,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007929"></a>

## webrtc::Sender::Sender

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 52 · prototype

```
webrtc::Sender::Sender()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007930"></a>

## webrtc::Sender::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 53 · prototype

```
void webrtc::Sender::Setup(AudioCodingModule * acm,RTPStream * rtpStream,absl::string_view in_file_name,int in_sample_rate,int payload_type,SdpAudioFormat format)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007931"></a>

## webrtc::Sender::Teardown

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 59 · prototype

```
void webrtc::Sender::Teardown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007932"></a>

## webrtc::Sender::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 60 · prototype

```
void webrtc::Sender::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007933"></a>

## webrtc::Sender::Add10MsData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 61 · prototype

```
bool webrtc::Sender::Add10MsData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007934"></a>

## webrtc::Receiver::Receiver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 74 · prototype

```
webrtc::Receiver::Receiver()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007935"></a>

## webrtc::Receiver::~Receiver

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 75 · function

```
webrtc::Receiver::~Receiver()
```

AST · строки 75–75

```
75 Пустое тело функции.
```

<a id="sym-2007936"></a>

## webrtc::Receiver::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 76 · prototype

```
void webrtc::Receiver::Setup(AudioCodingModule * acm,RTPStream * rtpStream,absl::string_view out_file_name,size_t channels,int file_num)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007937"></a>

## webrtc::Receiver::Teardown

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 81 · prototype

```
void webrtc::Receiver::Teardown()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007938"></a>

## webrtc::Receiver::Run

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 82 · prototype

```
void webrtc::Receiver::Run()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007939"></a>

## webrtc::Receiver::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 83 · prototype

```
bool webrtc::Receiver::IncomingPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007940"></a>

## webrtc::Receiver::PlayoutData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 84 · prototype

```
bool webrtc::Receiver::PlayoutData()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007941"></a>

## webrtc::EncodeDecodeTest::EncodeDecodeTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 105 · prototype

```
webrtc::EncodeDecodeTest::EncodeDecodeTest()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007942"></a>

## webrtc::EncodeDecodeTest::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/EncodeDecodeTest.h, строка 106 · prototype

```
void webrtc::EncodeDecodeTest::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007943"></a>

## webrtc::PCMFile::PCMFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 27 · prototype

```
webrtc::PCMFile::PCMFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007944"></a>

## webrtc::PCMFile::PCMFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 28 · prototype

```
webrtc::PCMFile::PCMFile(uint32_t timestamp)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007945"></a>

## webrtc::PCMFile::~PCMFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 29 · prototype

```
webrtc::PCMFile::~PCMFile()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007946"></a>

## webrtc::PCMFile::Open

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 31 · prototype

```
void webrtc::PCMFile::Open(absl::string_view filename,uint16_t frequency,absl::string_view mode,bool auto_rewind=false)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007947"></a>

## webrtc::PCMFile::Read10MsData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 36 · prototype

```
int32_t webrtc::PCMFile::Read10MsData(AudioFrame & audio_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007948"></a>

## webrtc::PCMFile::Write10MsData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 38 · prototype

```
void webrtc::PCMFile::Write10MsData(const int16_t * playout_buffer,size_t length_smpls)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007949"></a>

## webrtc::PCMFile::Write10MsData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 39 · prototype

```
void webrtc::PCMFile::Write10MsData(const AudioFrame & audio_frame)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007950"></a>

## webrtc::PCMFile::PayloadLength10Ms

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 41 · prototype

```
uint16_t webrtc::PCMFile::PayloadLength10Ms() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007951"></a>

## webrtc::PCMFile::SamplingFrequency

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 42 · prototype

```
int32_t webrtc::PCMFile::SamplingFrequency() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007952"></a>

## webrtc::PCMFile::Close

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 43 · prototype

```
void webrtc::PCMFile::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007953"></a>

## webrtc::PCMFile::EndOfFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 44 · function

```
bool webrtc::PCMFile::EndOfFile() const
```

AST · строки 44–44

```
44 Возвращает end_of_file_
```

<a id="sym-2007954"></a>

## webrtc::PCMFile::FastForward

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 48 · prototype

```
void webrtc::PCMFile::FastForward(int num_10ms_blocks)
```

Комментарий исходника

```
Moves forward the specified number of 10 ms blocks. If a limit has been set
with SetNum10MsBlocksToRead, fast-forwarding does not count towards this
limit.
```

<a id="sym-2007955"></a>

## webrtc::PCMFile::Rewind

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 49 · prototype

```
void webrtc::PCMFile::Rewind()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007956"></a>

## webrtc::PCMFile::ChooseFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 50 · prototype

```
int16_t webrtc::PCMFile::ChooseFile(std::string * file_name,int16_t max_len,uint16_t * frequency_hz)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007957"></a>

## webrtc::PCMFile::Rewinded

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 53 · prototype

```
bool webrtc::PCMFile::Rewinded()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007958"></a>

## webrtc::PCMFile::SaveStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 54 · prototype

```
void webrtc::PCMFile::SaveStereo(bool is_stereo=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007959"></a>

## webrtc::PCMFile::ReadStereo

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 55 · prototype

```
void webrtc::PCMFile::ReadStereo(bool is_stereo=true)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007960"></a>

## webrtc::PCMFile::SetNum10MsBlocksToRead

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PCMFile.h, строка 59 · prototype

```
void webrtc::PCMFile::SetNum10MsBlocksToRead(int value)
```

Комментарий исходника

```
If set, the reading will stop after the specified number of blocks have
been read. When that has happened, EndOfFile() will return true. Calling
Rewind() will reset the counter and start over.
```

<a id="sym-2007961"></a>

## webrtc::ReceiverWithPacketLoss::ReceiverWithPacketLoss

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 23 · prototype

```
webrtc::ReceiverWithPacketLoss::ReceiverWithPacketLoss()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007962"></a>

## webrtc::ReceiverWithPacketLoss::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 24 · prototype

```
void webrtc::ReceiverWithPacketLoss::Setup(AudioCodingModule * acm,RTPStream * rtpStream,absl::string_view out_file_name,int channels,int file_num,int loss_rate,int burst_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007963"></a>

## webrtc::ReceiverWithPacketLoss::IncomingPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 31 · prototype

```
bool webrtc::ReceiverWithPacketLoss::IncomingPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007964"></a>

## webrtc::ReceiverWithPacketLoss::PacketLost

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 34 · prototype

```
bool webrtc::ReceiverWithPacketLoss::PacketLost()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007965"></a>

## webrtc::SenderWithFEC::SenderWithFEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 44 · prototype

```
webrtc::SenderWithFEC::SenderWithFEC()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007966"></a>

## webrtc::SenderWithFEC::Setup

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 45 · prototype

```
void webrtc::SenderWithFEC::Setup(AudioCodingModule * acm,RTPStream * rtpStream,absl::string_view in_file_name,int payload_type,SdpAudioFormat format,int expected_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007967"></a>

## webrtc::SenderWithFEC::SetPacketLossRate

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 51 · prototype

```
bool webrtc::SenderWithFEC::SetPacketLossRate(int expected_loss_rate)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007968"></a>

## webrtc::SenderWithFEC::SetFEC

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 52 · prototype

```
bool webrtc::SenderWithFEC::SetFEC(bool enable_fec)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007969"></a>

## webrtc::PacketLossTest::PacketLossTest

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 60 · prototype

```
webrtc::PacketLossTest::PacketLossTest(int channels,int expected_loss_rate_,int actual_loss_rate,int burst_length)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007970"></a>

## webrtc::PacketLossTest::Perform

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/PacketLossTest.h, строка 64 · prototype

```
void webrtc::PacketLossTest::Perform()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007971"></a>

## webrtc::RTPStream::~RTPStream

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 27 · function

```
webrtc::RTPStream::~RTPStream()
```

AST · строки 27–27

```
27 Пустое тело функции.
```

<a id="sym-2007972"></a>

## webrtc::RTPStream::Write

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 29 · prototype

```
void webrtc::RTPStream::Write(uint8_t payloadType,uint32_t timeStamp,int16_t seqNo,const uint8_t * payloadData,size_t payloadSize,uint32_t frequency)
```

Явное объявление · строки 29–29

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007973"></a>

## webrtc::RTPStream::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 38 · prototype

```
size_t webrtc::RTPStream::Read(RTPHeader * rtp_Header,uint8_t * payloadData,size_t payloadSize,uint32_t * offset)
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007974"></a>

## webrtc::RTPStream::EndOfFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 42 · prototype

```
bool webrtc::RTPStream::EndOfFile() const
```

Явное объявление · строки 42–42

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-2007975"></a>

## webrtc::RTPStream::MakeRTPheader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 45 · prototype

```
void webrtc::RTPStream::MakeRTPheader(uint8_t * rtpHeader,uint8_t payloadType,int16_t seqNo,uint32_t timeStamp,uint32_t ssrc)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007976"></a>

## webrtc::RTPStream::ParseRTPHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 51 · prototype

```
void webrtc::RTPStream::ParseRTPHeader(RTPHeader * rtp_header,const uint8_t * rtpHeader)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007977"></a>

## webrtc::RTPPacket::RTPPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 56 · prototype

```
webrtc::RTPPacket::RTPPacket(uint8_t payloadType,uint32_t timeStamp,int16_t seqNo,const uint8_t * payloadData,size_t payloadSize,uint32_t frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007978"></a>

## webrtc::RTPPacket::~RTPPacket

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 63 · prototype

```
webrtc::RTPPacket::~RTPPacket()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007979"></a>

## webrtc::RTPBuffer::RTPBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 75 · prototype

```
webrtc::RTPBuffer::RTPBuffer()
```

Явное объявление · строки 75–75

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007980"></a>

## webrtc::RTPBuffer::~RTPBuffer

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 77 · prototype

```
webrtc::RTPBuffer::~RTPBuffer()
```

Явное объявление · строки 77–77

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-2007981"></a>

## webrtc::RTPBuffer::Write

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 79 · prototype

```
void webrtc::RTPBuffer::Write(uint8_t payloadType,uint32_t timeStamp,int16_t seqNo,const uint8_t * payloadData,size_t payloadSize,uint32_t frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007982"></a>

## webrtc::RTPBuffer::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 86 · prototype

```
size_t webrtc::RTPBuffer::Read(RTPHeader * rtp_header,uint8_t * payloadData,size_t payloadSize,uint32_t * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007983"></a>

## webrtc::RTPBuffer::EndOfFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 91 · prototype

```
bool webrtc::RTPBuffer::EndOfFile() const
```

Реализация для этой записи пока не установлена.

<a id="sym-2007984"></a>

## webrtc::RTPFile::~RTPFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 100 · function

```
webrtc::RTPFile::~RTPFile()
```

AST · строки 100–100

```
100 Пустое тело функции.
```

<a id="sym-2007985"></a>

## webrtc::RTPFile::RTPFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 102 · function

```
webrtc::RTPFile::RTPFile()
```

AST · строки 102–102

```
102 Инициализирует — : _rtpFile(NULL), _rtpEOF(false)
102 Пустое тело функции.
```

<a id="sym-2007986"></a>

## webrtc::RTPFile::Open

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 104 · prototype

```
void webrtc::RTPFile::Open(absl::string_view outFilename,absl::string_view mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007987"></a>

## webrtc::RTPFile::Close

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 106 · prototype

```
void webrtc::RTPFile::Close()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007988"></a>

## webrtc::RTPFile::WriteHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 108 · prototype

```
void webrtc::RTPFile::WriteHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007989"></a>

## webrtc::RTPFile::ReadHeader

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 110 · prototype

```
void webrtc::RTPFile::ReadHeader()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007990"></a>

## webrtc::RTPFile::Write

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 112 · prototype

```
void webrtc::RTPFile::Write(uint8_t payloadType,uint32_t timeStamp,int16_t seqNo,const uint8_t * payloadData,size_t payloadSize,uint32_t frequency)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007991"></a>

## webrtc::RTPFile::Read

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 119 · prototype

```
size_t webrtc::RTPFile::Read(RTPHeader * rtp_header,uint8_t * payloadData,size_t payloadSize,uint32_t * offset)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007992"></a>

## webrtc::RTPFile::EndOfFile

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/RTPFile.h, строка 124 · function

```
bool webrtc::RTPFile::EndOfFile() const
```

AST · строки 124–124

```
124 Возвращает _rtpEOF
```

<a id="sym-2007993"></a>

## webrtc::TestPack::TestPack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 23 · prototype

```
webrtc::TestPack::TestPack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007994"></a>

## webrtc::TestPack::~TestPack

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 24 · prototype

```
webrtc::TestPack::~TestPack()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007995"></a>

## webrtc::TestPack::RegisterReceiverACM

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 26 · prototype

```
void webrtc::TestPack::RegisterReceiverACM(AudioCodingModule * acm)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007996"></a>

## webrtc::TestPack::SendData

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 28 · prototype

```
int32_t webrtc::TestPack::SendData(AudioFrameType frame_type,uint8_t payload_type,uint32_t timestamp,const uint8_t * payload_data,size_t payload_size,int64_t absolute_capture_timestamp_ms)
```

Реализация для этой записи пока не установлена.

<a id="sym-2007997"></a>

## webrtc::TestPack::payload_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 35 · prototype

```
size_t webrtc::TestPack::payload_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007998"></a>

## webrtc::TestPack::timestamp_diff

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 36 · prototype

```
uint32_t webrtc::TestPack::timestamp_diff()
```

Реализация для этой записи пока не установлена.

<a id="sym-2007999"></a>

## webrtc::TestPack::reset_payload_size

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 37 · prototype

```
void webrtc::TestPack::reset_payload_size()
```

Реализация для этой записи пока не установлена.

<a id="sym-2008000"></a>

## webrtc::TestAllCodecs::TestAllCodecs

Source/ThirdParty/WebRTC/5414/Include/modules/audio_coding/test/TestAllCodecs.h, строка 51 · prototype

```
webrtc::TestAllCodecs::TestAllCodecs()
```

Реализация для этой записи пока не установлена.

