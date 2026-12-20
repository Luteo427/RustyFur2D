# Записи 473001–474000

[По модулям](README.md) · [Предыдущий том](symbols-0473.md) · [Следующий том](symbols-0475.md)

<a id="sym-473001"></a>

## mkvmuxer::Chapters::Count

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 716 · prototype

```
int mkvmuxer::Chapters::Count() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472727)

Комментарий исходника

```
Returns the number of chapters that have been added.
```

<a id="sym-473002"></a>

## mkvmuxer::Chapters::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 719 · prototype

```
bool mkvmuxer::Chapters::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472729)

Комментарий исходника

```
Output the Chapters element to the writer. Returns true on success.
```

<a id="sym-473003"></a>

## mkvmuxer::Chapters::ExpandChaptersArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 724 · prototype

```
bool mkvmuxer::Chapters::ExpandChaptersArray()
```

[Разбор связанной реализации](symbols-0473.md#sym-472730)

Комментарий исходника

```
Expands the chapters_ array if there is not enough space to contain
another chapter object.  Returns true on success.
```

<a id="sym-473004"></a>

## mkvmuxer::Chapters::WriteEdition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 729 · prototype

```
uint64 mkvmuxer::Chapters::WriteEdition(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472731)

Комментарий исходника

```
If |writer| is non-NULL, serialize the Edition sub-element of the
Chapters element into the stream.  Returns the Edition element
size on success, 0 if error.
```

<a id="sym-473005"></a>

## mkvmuxer::Chapters::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 740 · prototype

```
mkvmuxer::Chapters::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Chapters)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473006"></a>

## mkvmuxer::Tag::add_simple_tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 748 · prototype

```
bool mkvmuxer::Tag::add_simple_tag(const char * tag_name,const char * tag_string)
```

[Разбор связанной реализации](symbols-0473.md#sym-472732)

<a id="sym-473007"></a>

## mkvmuxer::Tag::SimpleTag::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 758 · prototype

```
void mkvmuxer::Tag::SimpleTag::Init()
```

[Разбор связанной реализации](symbols-0473.md#sym-472739)

Комментарий исходника

```
Establish representation invariant for new SimpleTag object.
```

<a id="sym-473008"></a>

## mkvmuxer::Tag::SimpleTag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 761 · prototype

```
void mkvmuxer::Tag::SimpleTag::Clear()
```

[Разбор связанной реализации](symbols-0473.md#sym-472740)

Комментарий исходника

```
Reclaim resources, in anticipation of destruction.
```

<a id="sym-473009"></a>

## mkvmuxer::Tag::SimpleTag::set_tag_name

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 765 · prototype

```
bool mkvmuxer::Tag::SimpleTag::set_tag_name(const char * tag_name)
```

[Разбор связанной реализации](symbols-0473.md#sym-472741)

Комментарий исходника

```
Copies the title to the |tag_name_| member.  Returns false on
error.
```

<a id="sym-473010"></a>

## mkvmuxer::Tag::SimpleTag::set_tag_string

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 769 · prototype

```
bool mkvmuxer::Tag::SimpleTag::set_tag_string(const char * tag_string)
```

[Разбор связанной реализации](symbols-0473.md#sym-472742)

Комментарий исходника

```
Copies the language to the |tag_string_| member.  Returns false
on error.
```

<a id="sym-473011"></a>

## mkvmuxer::Tag::SimpleTag::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 774 · prototype

```
uint64 mkvmuxer::Tag::SimpleTag::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472743)

Комментарий исходника

```
If |writer| is non-NULL, serialize the SimpleTag sub-element of
the Atom into the stream.  Returns the SimpleTag element size on
success, 0 if error.
```

<a id="sym-473012"></a>

## mkvmuxer::Tag::Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 781 · prototype

```
mkvmuxer::Tag::Tag()
```

[Разбор связанной реализации](symbols-0473.md#sym-472733)

<a id="sym-473013"></a>

## mkvmuxer::Tag::~Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 782 · prototype

```
mkvmuxer::Tag::~Tag()
```

[Разбор связанной реализации](symbols-0473.md#sym-472734)

<a id="sym-473014"></a>

## mkvmuxer::Tag::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 786 · prototype

```
void mkvmuxer::Tag::ShallowCopy(Tag * dst) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472735)

Комментарий исходника

```
Copies this Tag object to a different one.  This is used when
expanding a plain array of Tag objects (see Tags).
```

<a id="sym-473015"></a>

## mkvmuxer::Tag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 790 · prototype

```
void mkvmuxer::Tag::Clear()
```

[Разбор связанной реализации](symbols-0473.md#sym-472736)

Комментарий исходника

```
Reclaim resources used by this Tag object, pending its
destruction.
```

<a id="sym-473016"></a>

## mkvmuxer::Tag::ExpandSimpleTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 796 · prototype

```
bool mkvmuxer::Tag::ExpandSimpleTagsArray()
```

[Разбор связанной реализации](symbols-0473.md#sym-472737)

Комментарий исходника

```
If there is no storage remaining on the |simple_tags_| array for a
new display object, creates a new, longer array and copies the
existing SimpleTag objects to the new array.  Returns false if the
array cannot be expanded.
```

<a id="sym-473017"></a>

## mkvmuxer::Tag::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 801 · prototype

```
uint64 mkvmuxer::Tag::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472738)

Комментарий исходника

```
If |writer| is non-NULL, serialize the Tag sub-element into the
stream.  Returns the total size of the element on success, 0 if
error.
```

<a id="sym-473018"></a>

## mkvmuxer::Tag::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 813 · prototype

```
mkvmuxer::Tag::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Tag)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473019"></a>

## mkvmuxer::Tags::Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 821 · prototype

```
mkvmuxer::Tags::Tags()
```

[Разбор связанной реализации](symbols-0473.md#sym-472744)

<a id="sym-473020"></a>

## mkvmuxer::Tags::~Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 822 · prototype

```
mkvmuxer::Tags::~Tags()
```

[Разбор связанной реализации](symbols-0473.md#sym-472745)

<a id="sym-473021"></a>

## mkvmuxer::Tags::AddTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 824 · prototype

```
Tag * mkvmuxer::Tags::AddTag()
```

[Разбор связанной реализации](symbols-0473.md#sym-472747)

<a id="sym-473022"></a>

## mkvmuxer::Tags::Count

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 827 · prototype

```
int mkvmuxer::Tags::Count() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472746)

Комментарий исходника

```
Returns the number of tags that have been added.
```

<a id="sym-473023"></a>

## mkvmuxer::Tags::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 830 · prototype

```
bool mkvmuxer::Tags::Write(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472748)

Комментарий исходника

```
Output the Tags element to the writer. Returns true on success.
```

<a id="sym-473024"></a>

## mkvmuxer::Tags::ExpandTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 835 · prototype

```
bool mkvmuxer::Tags::ExpandTagsArray()
```

[Разбор связанной реализации](symbols-0473.md#sym-472749)

Комментарий исходника

```
Expands the tags_ array if there is not enough space to contain
another tag object.  Returns true on success.
```

<a id="sym-473025"></a>

## mkvmuxer::Tags::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 846 · prototype

```
mkvmuxer::Tags::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Tags)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473026"></a>

## mkvmuxer::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 859 · prototype

```
mkvmuxer::Cluster::Cluster(uint64 timecode,int64 cues_pos,uint64 timecode_scale)
```

[Разбор связанной реализации](symbols-0473.md#sym-472750)

Комментарий исходника

```
|timecode| is the absolute timecode of the cluster. |cues_pos| is the
position for the cluster within the segment that should be written in
the cues element. |timecode_scale| is the timecode scale of the segment.
```

<a id="sym-473027"></a>

## mkvmuxer::Cluster::~Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 860 · prototype

```
mkvmuxer::Cluster::~Cluster()
```

[Разбор связанной реализации](symbols-0473.md#sym-472751)

<a id="sym-473028"></a>

## mkvmuxer::Cluster::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 862 · prototype

```
bool mkvmuxer::Cluster::Init(IMkvWriter * ptr_writer)
```

[Разбор связанной реализации](symbols-0473.md#sym-472752)

<a id="sym-473029"></a>

## mkvmuxer::Cluster::AddFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 866 · prototype

```
bool mkvmuxer::Cluster::AddFrame(const Frame * frame)
```

Комментарий исходника

```
Adds a frame to be output in the file. The frame is written out through
|writer_| if successful. Returns true on success.
```

<a id="sym-473030"></a>

## mkvmuxer::Cluster::AddFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 878 · prototype

```
bool mkvmuxer::Cluster::AddFrame(const uint8 * data,uint64 length,uint64 track_number,uint64 timecode,bool is_key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472754)

Комментарий исходника

```
Adds a frame to be output in the file. The frame is written out through
|writer_| if successful. Returns true on success.
Inputs:
data: Pointer to the data
length: Length of the data
track_number: Track to add the data to. Value returned by Add track
functions.  The range of allowed values is [1, 126].
timecode:     Absolute (not relative to cluster) timestamp of the
frame, expressed in timecode units.
is_key:       Flag telling whether or not this frame is a key frame.
```

<a id="sym-473031"></a>

## mkvmuxer::Cluster::AddFrameWithAdditional

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 895 · prototype

```
bool mkvmuxer::Cluster::AddFrameWithAdditional(const uint8 * data,uint64 length,const uint8 * additional,uint64 additional_length,uint64 add_id,uint64 track_number,uint64 abs_timecode,bool is_key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472755)

Комментарий исходника

```
Adds a frame to be output in the file. The frame is written out through
|writer_| if successful. Returns true on success.
Inputs:
data: Pointer to the data
length: Length of the data
additional: Pointer to the additional data
additional_length: Length of the additional data
add_id: Value of BlockAddID element
track_number: Track to add the data to. Value returned by Add track
functions.  The range of allowed values is [1, 126].
abs_timecode: Absolute (not relative to cluster) timestamp of the
frame, expressed in timecode units.
is_key:       Flag telling whether or not this frame is a key frame.
```

<a id="sym-473032"></a>

## mkvmuxer::Cluster::AddFrameWithDiscardPadding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 911 · prototype

```
bool mkvmuxer::Cluster::AddFrameWithDiscardPadding(const uint8 * data,uint64 length,int64 discard_padding,uint64 track_number,uint64 abs_timecode,bool is_key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472756)

Комментарий исходника

```
Adds a frame to be output in the file. The frame is written out through
|writer_| if successful. Returns true on success.
Inputs:
data: Pointer to the data.
length: Length of the data.
discard_padding: DiscardPadding element value.
track_number: Track to add the data to. Value returned by Add track
functions.  The range of allowed values is [1, 126].
abs_timecode: Absolute (not relative to cluster) timestamp of the
frame, expressed in timecode units.
is_key:       Flag telling whether or not this frame is a key frame.
```

<a id="sym-473033"></a>

## mkvmuxer::Cluster::AddMetadata

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 929 · prototype

```
bool mkvmuxer::Cluster::AddMetadata(const uint8 * data,uint64 length,uint64 track_number,uint64 timecode,uint64 duration)
```

[Разбор связанной реализации](symbols-0473.md#sym-472757)

Комментарий исходника

```
Writes a frame of metadata to the output medium; returns true on
success.
Inputs:
data: Pointer to the data
length: Length of the data
track_number: Track to add the data to. Value returned by Add track
functions.  The range of allowed values is [1, 126].
timecode:     Absolute (not relative to cluster) timestamp of the
metadata frame, expressed in timecode units.
duration:     Duration of metadata frame, in timecode units.

The metadata frame is written as a block group, with a duration
sub-element but no reference time sub-elements (indicating that
it is considered a keyframe, per Matroska semantics).
```

<a id="sym-473034"></a>

## mkvmuxer::Cluster::AddPayloadSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 933 · prototype

```
void mkvmuxer::Cluster::AddPayloadSize(uint64 size)
```

[Разбор связанной реализации](symbols-0473.md#sym-472758)

Комментарий исходника

```
Increments the size of the cluster's data in bytes.
```

<a id="sym-473035"></a>

## mkvmuxer::Cluster::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 937 · prototype

```
bool mkvmuxer::Cluster::Finalize()
```

[Разбор связанной реализации](symbols-0473.md#sym-472759)

Комментарий исходника

```
Closes the cluster so no more data can be written to it. Will update the
cluster's size if |writer_| is seekable. Returns true on success.
```

<a id="sym-473036"></a>

## mkvmuxer::Cluster::Size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 940 · prototype

```
uint64 mkvmuxer::Cluster::Size() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472760)

Комментарий исходника

```
Returns the size in bytes for the entire Cluster element.
```

<a id="sym-473037"></a>

## mkvmuxer::Cluster::GetRelativeTimecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 944 · prototype

```
int64 mkvmuxer::Cluster::GetRelativeTimecode(int64 abs_timecode) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472763)

Комментарий исходника

```
Given |abs_timecode|, calculates timecode relative to most recent timecode.
Returns -1 on failure, or a relative timecode.
```

<a id="sym-473038"></a>

## mkvmuxer::Cluster::size_position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 946 · function

```
int64 mkvmuxer::Cluster::size_position() const
```

AST · строки 946–946

```
946 Возвращает size_position_
```

<a id="sym-473039"></a>

## mkvmuxer::Cluster::blocks_added

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 947 · function

```
int32 mkvmuxer::Cluster::blocks_added() const
```

AST · строки 947–947

```
947 Возвращает blocks_added_
```

<a id="sym-473040"></a>

## mkvmuxer::Cluster::payload_size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 948 · function

```
uint64 mkvmuxer::Cluster::payload_size() const
```

AST · строки 948–948

```
948 Возвращает payload_size_
```

<a id="sym-473041"></a>

## mkvmuxer::Cluster::position_for_cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 949 · function

```
int64 mkvmuxer::Cluster::position_for_cues() const
```

AST · строки 949–949

```
949 Возвращает position_for_cues_
```

<a id="sym-473042"></a>

## mkvmuxer::Cluster::timecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 950 · function

```
uint64 mkvmuxer::Cluster::timecode() const
```

AST · строки 950–950

```
950 Возвращает timecode_
```

<a id="sym-473043"></a>

## mkvmuxer::Cluster::timecode_scale

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 951 · function

```
uint64 mkvmuxer::Cluster::timecode_scale() const
```

AST · строки 951–951

```
951 Возвращает timecode_scale_
```

<a id="sym-473044"></a>

## mkvmuxer::Cluster::PreWriteBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 957 · prototype

```
bool mkvmuxer::Cluster::PreWriteBlock()
```

[Разбор связанной реализации](symbols-0473.md#sym-472761)

Комментарий исходника

```
Utility method that confirms that blocks can still be added, and that the
cluster header has been written. Used by |DoWriteFrame*|. Returns true
when successful.
```

<a id="sym-473045"></a>

## mkvmuxer::Cluster::PostWriteBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 961 · prototype

```
void mkvmuxer::Cluster::PostWriteBlock(uint64 element_size)
```

[Разбор связанной реализации](symbols-0473.md#sym-472762)

Комментарий исходника

```
Utility method used by the |DoWriteFrame*| methods that handles the book
keeping required after each block is written.
```

<a id="sym-473046"></a>

## mkvmuxer::Cluster::DoWriteFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 964 · prototype

```
bool mkvmuxer::Cluster::DoWriteFrame(const Frame * const frame)
```

[Разбор связанной реализации](symbols-0473.md#sym-472764)

Комментарий исходника

```
Does some verification and calls WriteFrame.
```

<a id="sym-473047"></a>

## mkvmuxer::Cluster::WriteClusterHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 967 · prototype

```
bool mkvmuxer::Cluster::WriteClusterHeader()
```

[Разбор связанной реализации](symbols-0473.md#sym-472765)

Комментарий исходника

```
Outputs the Cluster header to |writer_|. Returns true on success.
```

<a id="sym-473048"></a>

## mkvmuxer::Cluster::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 996 · prototype

```
mkvmuxer::Cluster::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Cluster)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473049"></a>

## mkvmuxer::SeekHead::SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1003 · prototype

```
mkvmuxer::SeekHead::SeekHead()
```

[Разбор связанной реализации](symbols-0473.md#sym-472766)

<a id="sym-473050"></a>

## mkvmuxer::SeekHead::~SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1004 · prototype

```
mkvmuxer::SeekHead::~SeekHead()
```

[Разбор связанной реализации](symbols-0473.md#sym-472767)

<a id="sym-473051"></a>

## mkvmuxer::SeekHead::AddSeekEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1012 · prototype

```
bool mkvmuxer::SeekHead::AddSeekEntry(uint32 id,uint64 pos)
```

[Разбор связанной реализации](symbols-0473.md#sym-472770)

Комментарий исходника

```
TODO(fgalligan): Change this to reserve a certain size. Then check how
big the seek entry to be added is as not every seek entry will be the
maximum size it could be.
Adds a seek entry to be written out when the element is finalized. |id|
must be the coded mkv element id. |pos| is the file position of the
element. Returns true on success.
```

<a id="sym-473052"></a>

## mkvmuxer::SeekHead::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1015 · prototype

```
bool mkvmuxer::SeekHead::Finalize(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472768)

Комментарий исходника

```
Writes out SeekHead and SeekEntry elements. Returns true on success.
```

<a id="sym-473053"></a>

## mkvmuxer::SeekHead::GetId

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1019 · prototype

```
uint32 mkvmuxer::SeekHead::GetId(int index) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472771)

Комментарий исходника

```
Returns the id of the Seek Entry at the given index. Returns -1 if index is
out of range.
```

<a id="sym-473054"></a>

## mkvmuxer::SeekHead::GetPosition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1023 · prototype

```
uint64 mkvmuxer::SeekHead::GetPosition(int index) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472772)

Комментарий исходника

```
Returns the position of the Seek Entry at the given index. Returns -1 if
index is out of range.
```

<a id="sym-473055"></a>

## mkvmuxer::SeekHead::SetSeekEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1027 · prototype

```
bool mkvmuxer::SeekHead::SetSeekEntry(int index,uint32 id,uint64 position)
```

[Разбор связанной реализации](symbols-0473.md#sym-472773)

Комментарий исходника

```
Sets the Seek Entry id and position at given index.
Returns true on success.
```

<a id="sym-473056"></a>

## mkvmuxer::SeekHead::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1031 · prototype

```
bool mkvmuxer::SeekHead::Write(IMkvWriter * writer)
```

[Разбор связанной реализации](symbols-0473.md#sym-472769)

Комментарий исходника

```
Reserves space by writing out a Void element which will be updated with
a SeekHead element later. Returns true on success.
```

<a id="sym-473057"></a>

## mkvmuxer::SeekHead::MaxEntrySize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1038 · prototype

```
uint64 mkvmuxer::SeekHead::MaxEntrySize() const
```

[Разбор связанной реализации](symbols-0473.md#sym-472774)

Комментарий исходника

```
Returns the maximum size in bytes of one seek entry.
```

<a id="sym-473058"></a>

## mkvmuxer::SeekHead::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1049 · prototype

```
mkvmuxer::SeekHead::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(SeekHead)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473059"></a>

## mkvmuxer::SegmentInfo::SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1056 · prototype

```
mkvmuxer::SegmentInfo::SegmentInfo()
```

[Разбор связанной реализации](symbols-0473.md#sym-472775)

<a id="sym-473060"></a>

## mkvmuxer::SegmentInfo::~SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1057 · prototype

```
mkvmuxer::SegmentInfo::~SegmentInfo()
```

[Разбор связанной реализации](symbols-0473.md#sym-472776)

<a id="sym-473061"></a>

## mkvmuxer::SegmentInfo::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1060 · prototype

```
bool mkvmuxer::SegmentInfo::Finalize(IMkvWriter * writer) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472778)

Комментарий исходника

```
Will update the duration if |duration_| is > 0.0. Returns true on success.
```

<a id="sym-473062"></a>

## mkvmuxer::SegmentInfo::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1063 · prototype

```
bool mkvmuxer::SegmentInfo::Init()
```

[Разбор связанной реализации](symbols-0473.md#sym-472777)

Комментарий исходника

```
Sets |muxing_app_| and |writing_app_|.
```

<a id="sym-473063"></a>

## mkvmuxer::SegmentInfo::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1067 · prototype

```
bool mkvmuxer::SegmentInfo::Write(IMkvWriter * writer)
```

[Разбор связанной реализации](symbols-0473.md#sym-472779)

Комментарий исходника

```
Output the Segment Information element to the writer. Returns true on
success.
```

<a id="sym-473064"></a>

## mkvmuxer::SegmentInfo::set_duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1069 · function

```
void mkvmuxer::SegmentInfo::set_duration(double duration)
```

Выполняет присваивание duration_ из duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1069–1069

```
1069 Записывает в duration_ значение duration
```

<a id="sym-473065"></a>

## mkvmuxer::SegmentInfo::duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1070 · function

```
double mkvmuxer::SegmentInfo::duration() const
```

AST · строки 1070–1070

```
1070 Возвращает duration_
```

<a id="sym-473066"></a>

## mkvmuxer::SegmentInfo::set_muxing_app

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1071 · prototype

```
void mkvmuxer::SegmentInfo::set_muxing_app(const char * app)
```

[Разбор связанной реализации](symbols-0473.md#sym-472780)

<a id="sym-473067"></a>

## mkvmuxer::SegmentInfo::muxing_app

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1072 · function

```
const char * mkvmuxer::SegmentInfo::muxing_app() const
```

AST · строки 1072–1072

```
1072 Возвращает muxing_app_
```

<a id="sym-473068"></a>

## mkvmuxer::SegmentInfo::set_timecode_scale

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1073 · function

```
void mkvmuxer::SegmentInfo::set_timecode_scale(uint64 scale)
```

Выполняет присваивание timecode_scale_ из scale. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1073–1073

```
1073 Записывает в timecode_scale_ значение scale
```

<a id="sym-473069"></a>

## mkvmuxer::SegmentInfo::timecode_scale

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1074 · function

```
uint64 mkvmuxer::SegmentInfo::timecode_scale() const
```

AST · строки 1074–1074

```
1074 Возвращает timecode_scale_
```

<a id="sym-473070"></a>

## mkvmuxer::SegmentInfo::set_writing_app

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1075 · prototype

```
void mkvmuxer::SegmentInfo::set_writing_app(const char * app)
```

[Разбор связанной реализации](symbols-0473.md#sym-472781)

<a id="sym-473071"></a>

## mkvmuxer::SegmentInfo::writing_app

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1076 · function

```
const char * mkvmuxer::SegmentInfo::writing_app() const
```

AST · строки 1076–1076

```
1076 Возвращает writing_app_
```

<a id="sym-473072"></a>

## mkvmuxer::SegmentInfo::set_date_utc

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1077 · function

```
void mkvmuxer::SegmentInfo::set_date_utc(int64 date_utc)
```

Выполняет присваивание date_utc_ из date_utc. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1077–1077

```
1077 Записывает в date_utc_ значение date_utc
```

<a id="sym-473073"></a>

## mkvmuxer::SegmentInfo::date_utc

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1078 · function

```
int64 mkvmuxer::SegmentInfo::date_utc() const
```

AST · строки 1078–1078

```
1078 Возвращает date_utc_
```

<a id="sym-473074"></a>

## mkvmuxer::SegmentInfo::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1096 · prototype

```
mkvmuxer::SegmentInfo::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(SegmentInfo)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473075"></a>

## mkvmuxer::Segment::Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1117 · prototype

```
mkvmuxer::Segment::Segment()
```

[Разбор связанной реализации](symbols-0473.md#sym-472782)

<a id="sym-473076"></a>

## mkvmuxer::Segment::~Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1118 · prototype

```
mkvmuxer::Segment::~Segment()
```

[Разбор связанной реализации](symbols-0473.md#sym-472783)

<a id="sym-473077"></a>

## mkvmuxer::Segment::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1122 · prototype

```
bool mkvmuxer::Segment::Init(IMkvWriter * ptr_writer)
```

[Разбор связанной реализации](symbols-0473.md#sym-472786)

Комментарий исходника

```
Initializes |SegmentInfo| and returns result. Always returns false when
|ptr_writer| is NULL.
```

<a id="sym-473078"></a>

## mkvmuxer::Segment::AddTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1129 · prototype

```
Track * mkvmuxer::Segment::AddTrack(int32 number)
```

[Разбор связанной реализации](symbols-0473.md#sym-472789)

Комментарий исходника

```
Adds a generic track to the segment.  Returns the newly-allocated
track object (which is owned by the segment) on success, NULL on
error. |number| is the number to use for the track.  |number|
must be >= 0. If |number| == 0 then the muxer will decide on the
track number.
```

<a id="sym-473079"></a>

## mkvmuxer::Segment::AddAudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1135 · prototype

```
uint64 mkvmuxer::Segment::AddAudioTrack(int32 sample_rate,int32 channels,int32 number)
```

[Разбор связанной реализации](symbols-0473.md#sym-472794)

Комментарий исходника

```
Adds a Vorbis audio track to the segment. Returns the number of the track
on success, 0 on error. |number| is the number to use for the audio track.
|number| must be >= 0. If |number| == 0 then the muxer will decide on
the track number.
```

<a id="sym-473080"></a>

## mkvmuxer::Segment::AddChapter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1140 · prototype

```
Chapter * mkvmuxer::Segment::AddChapter()
```

[Разбор связанной реализации](symbols-0473.md#sym-472790)

Комментарий исходника

```
Adds an empty chapter to the chapters of this segment.  Returns
non-NULL on success.  After adding the chapter, the caller should
populate its fields via the Chapter member functions.
```

<a id="sym-473081"></a>

## mkvmuxer::Segment::AddTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1145 · prototype

```
Tag * mkvmuxer::Segment::AddTag()
```

[Разбор связанной реализации](symbols-0473.md#sym-472791)

Комментарий исходника

```
Adds an empty tag to the tags of this segment.  Returns
non-NULL on success.  After adding the tag, the caller should
populate its fields via the Tag member functions.
```

<a id="sym-473082"></a>

## mkvmuxer::Segment::AddCuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1151 · prototype

```
bool mkvmuxer::Segment::AddCuePoint(uint64 timestamp,uint64 track)
```

[Разбор связанной реализации](symbols-0473.md#sym-472793)

Комментарий исходника

```
Adds a cue point to the Cues element. |timestamp| is the time in
nanoseconds of the cue's time. |track| is the Track of the Cue. This
function must be called after AddFrame to calculate the correct
BlockNumber for the CuePoint. Returns true on success.
```

<a id="sym-473083"></a>

## mkvmuxer::Segment::AddFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1161 · prototype

```
bool mkvmuxer::Segment::AddFrame(const uint8 * data,uint64 length,uint64 track_number,uint64 timestamp_ns,bool is_key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472795)

Комментарий исходника

```
Adds a frame to be output in the file. Returns true on success.
Inputs:
data: Pointer to the data
length: Length of the data
track_number: Track to add the data to. Value returned by Add track
functions.
timestamp:    Timestamp of the frame in nanoseconds from 0.
is_key:       Flag telling whether or not this frame is a key frame.
```

<a id="sym-473084"></a>

## mkvmuxer::Segment::AddMetadata

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1178 · prototype

```
bool mkvmuxer::Segment::AddMetadata(const uint8 * data,uint64 length,uint64 track_number,uint64 timestamp_ns,uint64 duration_ns)
```

[Разбор связанной реализации](symbols-0473.md#sym-472798)

Комментарий исходника

```
Writes a frame of metadata to the output medium; returns true on
success.
Inputs:
data: Pointer to the data
length: Length of the data
track_number: Track to add the data to. Value returned by Add track
functions.
timecode:     Absolute timestamp of the metadata frame, expressed
in nanosecond units.
duration:     Duration of metadata frame, in nanosecond units.

The metadata frame is written as a block group, with a duration
sub-element but no reference time sub-elements (indicating that
it is considered a keyframe, per Matroska semantics).
```

<a id="sym-473085"></a>

## mkvmuxer::Segment::AddFrameWithAdditional

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1194 · prototype

```
bool mkvmuxer::Segment::AddFrameWithAdditional(const uint8 * data,uint64 length,const uint8 * additional,uint64 additional_length,uint64 add_id,uint64 track_number,uint64 timestamp,bool is_key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472796)

Комментарий исходника

```
Writes a frame with additional data to the output medium; returns true on
success.
Inputs:
data: Pointer to the data.
length: Length of the data.
additional: Pointer to additional data.
additional_length: Length of additional data.
add_id: Additional ID which identifies the type of additional data.
track_number: Track to add the data to. Value returned by Add track
functions.
timestamp:    Absolute timestamp of the frame, expressed in nanosecond
units.
is_key:       Flag telling whether or not this frame is a key frame.
```

<a id="sym-473086"></a>

## mkvmuxer::Segment::AddFrameWithDiscardPadding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1210 · prototype

```
bool mkvmuxer::Segment::AddFrameWithDiscardPadding(const uint8 * data,uint64 length,int64 discard_padding,uint64 track_number,uint64 timestamp,bool is_key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472797)

Комментарий исходника

```
Writes a frame with DiscardPadding to the output medium; returns true on
success.
Inputs:
data: Pointer to the data.
length: Length of the data.
discard_padding: DiscardPadding element value.
track_number: Track to add the data to. Value returned by Add track
functions.
timestamp:    Absolute timestamp of the frame, expressed in nanosecond
units.
is_key:       Flag telling whether or not this frame is a key frame.
```

<a id="sym-473087"></a>

## mkvmuxer::Segment::AddGenericFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1218 · prototype

```
bool mkvmuxer::Segment::AddGenericFrame(const Frame * frame)
```

[Разбор связанной реализации](symbols-0473.md#sym-472799)

Комментарий исходника

```
Writes a Frame to the output medium. Chooses the correct way of writing
the frame (Block vs SimpleBlock) based on the parameters passed.
Inputs:
frame: frame object
```

<a id="sym-473088"></a>

## mkvmuxer::Segment::AddVideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1224 · prototype

```
uint64 mkvmuxer::Segment::AddVideoTrack(int32 width,int32 height,int32 number)
```

[Разбор связанной реализации](symbols-0473.md#sym-472792)

Комментарий исходника

```
Adds a VP8 video track to the segment. Returns the number of the track on
success, 0 on error. |number| is the number to use for the video track.
|number| must be >= 0. If |number| == 0 then the muxer will decide on
the track number.
```

<a id="sym-473089"></a>

## mkvmuxer::Segment::CopyAndMoveCuesBeforeClusters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1237 · prototype

```
bool mkvmuxer::Segment::CopyAndMoveCuesBeforeClusters(mkvparser::IMkvReader * reader,IMkvWriter * writer)
```

[Разбор связанной реализации](symbols-0473.md#sym-472787)

Комментарий исходника

```
This function must be called after Finalize() if you need a copy of the
output with Cues written before the Clusters. It will return false if the
writer is not seekable of if chunking is set to true.
Input parameters:
reader - an IMkvReader object created with the same underlying file of the
current writer object. Make sure to close the existing writer
object before creating this so that all the data is properly
flushed and available for reading.
writer - an IMkvWriter object pointing to a *different* file than the one
pointed by the current writer object. This file will contain the
Cues element before the Clusters.
```

<a id="sym-473090"></a>

## mkvmuxer::Segment::CuesTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1243 · prototype

```
bool mkvmuxer::Segment::CuesTrack(uint64 track_number)
```

[Разбор связанной реализации](symbols-0473.md#sym-472802)

Комментарий исходника

```
Sets which track to use for the Cues element. Must have added the track
before calling this function. Returns true on success. |track_number| is
returned by the Add track functions.
```

<a id="sym-473091"></a>

## mkvmuxer::Segment::ForceNewClusterOnNextFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1247 · prototype

```
void mkvmuxer::Segment::ForceNewClusterOnNextFrame()
```

[Разбор связанной реализации](symbols-0473.md#sym-472803)

Комментарий исходника

```
This will force the muxer to create a new Cluster when the next frame is
added.
```

<a id="sym-473092"></a>

## mkvmuxer::Segment::Finalize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1252 · prototype

```
bool mkvmuxer::Segment::Finalize()
```

[Разбор связанной реализации](symbols-0473.md#sym-472788)

Комментарий исходника

```
Writes out any frames that have not been written out. Finalizes the last
cluster. May update the size and duration of the segment. May output the
Cues element. May finalize the SeekHead element. Returns true on success.
```

<a id="sym-473093"></a>

## mkvmuxer::Segment::GetCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1255 · function

```
Cues * mkvmuxer::Segment::GetCues()
```

Применяет унарный оператор & к cues_ и возвращает результат.

AST · строки 1255–1255

```
1255 Возвращает &cues_
```

<a id="sym-473094"></a>

## mkvmuxer::Segment::GetSegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1258 · function

```
const SegmentInfo * mkvmuxer::Segment::GetSegmentInfo() const
```

Применяет унарный оператор & к segment_info_ и возвращает результат.

AST · строки 1258–1258

```
1258 Возвращает &segment_info_
```

<a id="sym-473095"></a>

## mkvmuxer::Segment::GetSegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1259 · function

```
SegmentInfo * mkvmuxer::Segment::GetSegmentInfo()
```

Применяет унарный оператор & к segment_info_ и возвращает результат.

AST · строки 1259–1259

```
1259 Возвращает &segment_info_
```

<a id="sym-473096"></a>

## mkvmuxer::Segment::GetTrackByNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1263 · prototype

```
Track * mkvmuxer::Segment::GetTrackByNumber(uint64 track_number) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472804)

Комментарий исходника

```
Search the Tracks and return the track that matches |track_number|.
Returns NULL if there is no track match.
```

<a id="sym-473097"></a>

## mkvmuxer::Segment::OutputCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1266 · prototype

```
void mkvmuxer::Segment::OutputCues(bool output_cues)
```

[Разбор связанной реализации](symbols-0473.md#sym-472800)

Комментарий исходника

```
Toggles whether to output a cues element.
```

<a id="sym-473098"></a>

## mkvmuxer::Segment::SetChunking

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1277 · prototype

```
bool mkvmuxer::Segment::SetChunking(bool chunking,const char * filename)
```

[Разбор связанной реализации](symbols-0473.md#sym-472801)

Комментарий исходника

```
Sets if the muxer will output files in chunks or not. |chunking| is a
flag telling whether or not to turn on chunking. |filename| is the base
filename for the chunk files. The header chunk file will be named
|filename|.hdr and the data chunks will be named
|filename|_XXXXXX.chk. Chunking implies that the muxer will be writing
to files so the muxer will use the default MkvWriter class to control
what data is written to what files. Returns true on success.
TODO: Should we change the IMkvWriter Interface to add Open and Close?
That will force the interface to be dependent on files.
```

<a id="sym-473099"></a>

## mkvmuxer::Segment::chunking

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1279 · function

```
bool mkvmuxer::Segment::chunking() const
```

AST · строки 1279–1279

```
1279 Возвращает chunking_
```

<a id="sym-473100"></a>

## mkvmuxer::Segment::cues_track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1280 · function

```
uint64 mkvmuxer::Segment::cues_track() const
```

AST · строки 1280–1280

```
1280 Возвращает cues_track_
```

<a id="sym-473101"></a>

## mkvmuxer::Segment::set_max_cluster_duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1281 · function

```
void mkvmuxer::Segment::set_max_cluster_duration(uint64 max_cluster_duration)
```

Выполняет присваивание max_cluster_duration_ из max_cluster_duration. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1281–1283

```
1282 Записывает в max_cluster_duration_ значение max_cluster_duration
```

<a id="sym-473102"></a>

## mkvmuxer::Segment::max_cluster_duration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1284 · function

```
uint64 mkvmuxer::Segment::max_cluster_duration() const
```

AST · строки 1284–1284

```
1284 Возвращает max_cluster_duration_
```

<a id="sym-473103"></a>

## mkvmuxer::Segment::set_max_cluster_size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1285 · function

```
void mkvmuxer::Segment::set_max_cluster_size(uint64 max_cluster_size)
```

Выполняет присваивание max_cluster_size_ из max_cluster_size. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1285–1287

```
1286 Записывает в max_cluster_size_ значение max_cluster_size
```

<a id="sym-473104"></a>

## mkvmuxer::Segment::max_cluster_size

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1288 · function

```
uint64 mkvmuxer::Segment::max_cluster_size() const
```

AST · строки 1288–1288

```
1288 Возвращает max_cluster_size_
```

<a id="sym-473105"></a>

## mkvmuxer::Segment::set_mode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1289 · function

```
void mkvmuxer::Segment::set_mode(Mode mode)
```

Выполняет присваивание mode_ из mode. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1289–1289

```
1289 Записывает в mode_ значение mode
```

<a id="sym-473106"></a>

## mkvmuxer::Segment::mode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1290 · function

```
Mode mkvmuxer::Segment::mode() const
```

AST · строки 1290–1290

```
1290 Возвращает mode_
```

<a id="sym-473107"></a>

## mkvmuxer::Segment::cues_position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1291 · function

```
CuesPosition mkvmuxer::Segment::cues_position() const
```

AST · строки 1291–1291

```
1291 Возвращает cues_position_
```

<a id="sym-473108"></a>

## mkvmuxer::Segment::output_cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1292 · function

```
bool mkvmuxer::Segment::output_cues() const
```

AST · строки 1292–1292

```
1292 Возвращает output_cues_
```

<a id="sym-473109"></a>

## mkvmuxer::Segment::segment_info

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1293 · function

```
const SegmentInfo * mkvmuxer::Segment::segment_info() const
```

Применяет унарный оператор & к segment_info_ и возвращает результат.

AST · строки 1293–1293

```
1293 Возвращает &segment_info_
```

<a id="sym-473110"></a>

## mkvmuxer::Segment::CheckHeaderInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1299 · prototype

```
bool mkvmuxer::Segment::CheckHeaderInfo()
```

[Разбор связанной реализации](symbols-0473.md#sym-472809)

Комментарий исходника

```
Checks if header information has been output and initialized. If not it
will output the Segment element and initialize the SeekHead elment and
Cues elements.
```

<a id="sym-473111"></a>

## mkvmuxer::Segment::UpdateDocTypeVersion

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1302 · prototype

```
void mkvmuxer::Segment::UpdateDocTypeVersion()
```

[Разбор связанной реализации](symbols-0473.md#sym-472810)

Комментарий исходника

```
Sets |doc_type_version_| based on the current element requirements.
```

<a id="sym-473112"></a>

## mkvmuxer::Segment::UpdateChunkName

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1307 · prototype

```
bool mkvmuxer::Segment::UpdateChunkName(const char * ext,char ** name) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472811)

Комментарий исходника

```
Sets |name| according to how many chunks have been written. |ext| is the
file extension. |name| must be deleted by the calling app. Returns true
on success.
```

<a id="sym-473113"></a>

## mkvmuxer::Segment::MaxOffset

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1312 · prototype

```
int64 mkvmuxer::Segment::MaxOffset()
```

[Разбор связанной реализации](symbols-0473.md#sym-472812)

Комментарий исходника

```
Returns the maximum offset within the segment's payload. When chunking
this function is needed to determine offsets of elements within the
chunked files. Returns -1 on error.
```

<a id="sym-473114"></a>

## mkvmuxer::Segment::QueueFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1315 · prototype

```
bool mkvmuxer::Segment::QueueFrame(Frame * frame)
```

[Разбор связанной реализации](symbols-0473.md#sym-472813)

Комментарий исходника

```
Adds the frame to our frame array.
```

<a id="sym-473115"></a>

## mkvmuxer::Segment::WriteFramesAll

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1319 · prototype

```
int mkvmuxer::Segment::WriteFramesAll()
```

[Разбор связанной реализации](symbols-0473.md#sym-472814)

Комментарий исходника

```
Output all frames that are queued. Returns -1 on error, otherwise
it returns the number of frames written.
```

<a id="sym-473116"></a>

## mkvmuxer::Segment::WriteFramesLessThan

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1324 · prototype

```
bool mkvmuxer::Segment::WriteFramesLessThan(uint64 timestamp)
```

[Разбор связанной реализации](symbols-0473.md#sym-472815)

Комментарий исходника

```
Output all frames that are queued that have an end time that is less
then |timestamp|. Returns true on success and if there are no frames
queued.
```

<a id="sym-473117"></a>

## mkvmuxer::Segment::WriteSegmentHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1328 · prototype

```
bool mkvmuxer::Segment::WriteSegmentHeader()
```

[Разбор связанной реализации](symbols-0473.md#sym-472805)

Комментарий исходника

```
Outputs the segment header, Segment Information element, SeekHead element,
and Tracks element to |writer_|.
```

<a id="sym-473118"></a>

## mkvmuxer::Segment::TestFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1338 · prototype

```
int mkvmuxer::Segment::TestFrame(uint64 track_num,uint64 timestamp_ns,bool key) const
```

[Разбор связанной реализации](symbols-0473.md#sym-472806)

Комментарий исходника

```
Given a frame with the specified timestamp (nanosecond units) and
keyframe status, determine whether a new cluster should be
created, before writing enqueued frames and the frame itself. The
function returns one of the following values:
-1 = error: an out-of-order frame was detected
0 = do not create a new cluster, and write frame to the existing cluster
1 = create a new cluster, and write frame to that new cluster
2 = create a new cluster, and re-run test
```

<a id="sym-473119"></a>

## mkvmuxer::Segment::MakeNewCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1342 · prototype

```
bool mkvmuxer::Segment::MakeNewCluster(uint64 timestamp_ns)
```

[Разбор связанной реализации](symbols-0473.md#sym-472807)

Комментарий исходника

```
Create a new cluster, using the earlier of the first enqueued
frame, or the indicated time. Returns true on success.
```

<a id="sym-473120"></a>

## mkvmuxer::Segment::DoNewClusterProcessing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1347 · prototype

```
bool mkvmuxer::Segment::DoNewClusterProcessing(uint64 track_num,uint64 timestamp_ns,bool key)
```

[Разбор связанной реализации](symbols-0473.md#sym-472808)

Комментарий исходника

```
Checks whether a new cluster needs to be created, and if so
creates a new cluster. Returns false if creation of a new cluster
was necessary but creation was not successful.
```

<a id="sym-473121"></a>

## mkvmuxer::Segment::MoveCuesBeforeClusters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1351 · prototype

```
void mkvmuxer::Segment::MoveCuesBeforeClusters()
```

[Разбор связанной реализации](symbols-0473.md#sym-472785)

Комментарий исходника

```
Adjusts Cue Point values (to place Cues before Clusters) so that they
reflect the correct offsets.
```

<a id="sym-473122"></a>

## mkvmuxer::Segment::MoveCuesBeforeClustersHelper

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1361 · prototype

```
void mkvmuxer::Segment::MoveCuesBeforeClustersHelper(uint64 diff,int index,uint64 * cue_size)
```

Комментарий исходника

```
This function recursively computes the correct cluster offsets (this is
done to move the Cues before Clusters). It recursively updates the change
in size (which indicates a change in cluster offset) until no sizes change.
Parameters:
diff - indicates the difference in size of the Cues element that needs to
accounted for.
index - index in the list of Cues which is currently being adjusted.
cue_size - sum of size of all the CuePoint elements.
```

<a id="sym-473123"></a>

## mkvmuxer::Segment::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxer.hpp, строка 1490 · prototype

```
mkvmuxer::Segment::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(Segment)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473124"></a>

## mkvmuxer::__anonc4d503540111::WriteBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 38 · function

```
uint64 mkvmuxer::__anonc4d503540111::WriteBlock(IMkvWriter * writer,const Frame * const frame,int64 timecode,uint64 timecode_scale)
```

AST · строки 38–145

```
40 Объявляет — uint64 block_additional_elem_size = 0;
41 Объявляет — uint64 block_addid_elem_size = 0;
42 Объявляет — uint64 block_more_payload_size = 0;
43 Объявляет — uint64 block_more_elem_size = 0;
44 Объявляет — uint64 block_additions_payload_size = 0;
45 Объявляет — uint64 block_additions_elem_size = 0;
46 Если (frame->additional())
47   Записывает в block_additional_elem_size значение EbmlElementSize( kMkvBlockAdditional, frame->additional(), frame->additional_length())
49   Записывает в block_addid_elem_size значение EbmlElementSize(kMkvBlockAddID, frame->add_id())
51   Записывает в block_more_payload_size значение block_addid_elem_size + block_additional_elem_size
53   Записывает в block_more_elem_size значение EbmlMasterElementSize(kMkvBlockMore, block_more_payload_size) + block_more_payload_size
56   Записывает в block_additions_payload_size значение block_more_elem_size
57   Записывает в block_additions_elem_size значение EbmlMasterElementSize(kMkvBlockAdditions, block_additions_payload_size) + block_additions_payload_size
63 Объявляет — uint64 discard_padding_elem_size = 0;
64 Если (frame->discard_padding() != 0)
65   Записывает в discard_padding_elem_size значение EbmlElementSize(kMkvDiscardPadding, frame->discard_padding())
69 Объявляет — const uint64 reference_block_timestamp = frame->reference_block_timestamp() / timecode_scale;
71 Объявляет — uint64 reference_block_elem_size = 0;
72 Если (!frame->is_key())
73   Записывает в reference_block_elem_size значение EbmlElementSize(kMkvReferenceBlock, reference_block_timestamp)
77 Объявляет — const uint64 duration = frame->duration() / timecode_scale;
78 Объявляет — uint64 block_duration_elem_size = 0;
79 Если (duration > 0)
80   Записывает в block_duration_elem_size значение EbmlElementSize(kMkvBlockDuration, duration)
82 Объявляет — const uint64 block_payload_size = 4 + frame->length();
83 Объявляет — const uint64 block_elem_size = EbmlMasterElementSize(kMkvBlock, block_payload_size) + block_payload_size;
86 Объявляет — const uint64 block_group_payload_size = block_elem_size + block_additions_elem_size + block_duration_elem_size + discard_padding_elem_size + reference_block_elem_size;
90 Если (!WriteEbmlMasterElement(writer, kMkvBlockGroup, block_group_payload_size))
92   Возвращает 0
95 Если (!WriteEbmlMasterElement(writer, kMkvBlock, block_payload_size))
96   Возвращает 0
98 Если (WriteUInt(writer, frame->track_number()))
99   Возвращает 0
101 Если (SerializeInt(writer, timecode, 2))
102   Возвращает 0
105 Если (SerializeInt(writer, 0, 1))
106   Возвращает 0
108 Если (writer->Write(frame->frame(), static_cast<uint32>(frame->length())))
109   Возвращает 0
111 Если (frame->additional())
112   Если (!WriteEbmlMasterElement(writer, kMkvBlockAdditions, block_additions_payload_size))
114     Возвращает 0
117   Если (!WriteEbmlMasterElement(writer, kMkvBlockMore, block_more_payload_size))
118     Возвращает 0
120   Если (!WriteEbmlElement(writer, kMkvBlockAddID, frame->add_id()))
121     Возвращает 0
123   Если (!WriteEbmlElement(writer, kMkvBlockAdditional, frame->additional(), frame->additional_length()))
125     Возвращает 0
129 Если (frame->discard_padding() != 0 && !WriteEbmlElement(writer, kMkvDiscardPadding, frame->discard_padding()))
131   Возвращает false
134 Если (!frame->is_key() && !WriteEbmlElement(writer, kMkvReferenceBlock, reference_block_timestamp))
137   Возвращает false
140 Если (duration > 0 && !WriteEbmlElement(writer, kMkvBlockDuration, duration))
141   Возвращает false
143 Возвращает EbmlMasterElementSize(kMkvBlockGroup, block_group_payload_size) + block_group_payload_size
```

<a id="sym-473125"></a>

## mkvmuxer::__anonc4d503540111::WriteSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 147 · function

```
uint64 mkvmuxer::__anonc4d503540111::WriteSimpleBlock(IMkvWriter * writer,const Frame * const frame,int64 timecode)
```

AST · строки 147–174

```
149 Если (WriteID(writer, kMkvSimpleBlock))
150   Возвращает 0
152 Объявляет — const int32 size = static_cast<int32>(frame->length()) + 4;
153 Если (WriteUInt(writer, size))
154   Возвращает 0
156 Если (WriteUInt(writer, static_cast<uint64>(frame->track_number())))
157   Возвращает 0
159 Если (SerializeInt(writer, timecode, 2))
160   Возвращает 0
162 Объявляет — uint64 flags = 0;
163 Если (frame->is_key())
164   Обновляет flags операцией |= с 0x80
166 Если (SerializeInt(writer, flags, 1))
167   Возвращает 0
169 Если (writer->Write(frame->frame(), static_cast<uint32>(frame->length())))
170   Возвращает 0
172 Возвращает GetUIntSize(kMkvSimpleBlock) + GetCodedUIntSize(size) + 4 + frame->length()
```

<a id="sym-473126"></a>

## mkvmuxer::GetCodedUIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 178 · function

```
int32 mkvmuxer::GetCodedUIntSize(uint64 value)
```

AST · строки 178–194

```
179 Если (value < 0x000000000000007FULL)
180   Возвращает 1
181 Иначе
181   Если (value < 0x0000000000003FFFULL)
182     Возвращает 2
183   Иначе
183     Если (value < 0x00000000001FFFFFULL)
184       Возвращает 3
185     Иначе
185       Если (value < 0x000000000FFFFFFFULL)
186         Возвращает 4
187       Иначе
187         Если (value < 0x00000007FFFFFFFFULL)
188           Возвращает 5
189         Иначе
189           Если (value < 0x000003FFFFFFFFFFULL)
190             Возвращает 6
191           Иначе
191             Если (value < 0x0001FFFFFFFFFFFFULL)
192               Возвращает 7
193 Возвращает 8
```

<a id="sym-473127"></a>

## mkvmuxer::GetUIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 196 · function

```
int32 mkvmuxer::GetUIntSize(uint64 value)
```

AST · строки 196–212

```
197 Если (value < 0x0000000000000100ULL)
198   Возвращает 1
199 Иначе
199   Если (value < 0x0000000000010000ULL)
200     Возвращает 2
201   Иначе
201     Если (value < 0x0000000001000000ULL)
202       Возвращает 3
203     Иначе
203       Если (value < 0x0000000100000000ULL)
204         Возвращает 4
205       Иначе
205         Если (value < 0x0000010000000000ULL)
206           Возвращает 5
207         Иначе
207           Если (value < 0x0001000000000000ULL)
208             Возвращает 6
209           Иначе
209             Если (value < 0x0100000000000000ULL)
210               Возвращает 7
211 Возвращает 8
```

<a id="sym-473128"></a>

## mkvmuxer::GetIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 214 · function

```
int32 mkvmuxer::GetIntSize(int64 value)
```

AST · строки 214–219

```
217 Объявляет — const uint64 v = (value < 0) ? value ^ -1LL : value;
218 Возвращает GetUIntSize(2 * v)
```

<a id="sym-473129"></a>

## mkvmuxer::EbmlMasterElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 221 · function

```
uint64 mkvmuxer::EbmlMasterElementSize(uint64 type,uint64 value)
```

AST · строки 221–229

```
223 Объявляет — int32 ebml_size = GetUIntSize(type);
226 Обновляет ebml_size операцией += с GetCodedUIntSize(value)
228 Возвращает ebml_size
```

<a id="sym-473130"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 231 · function

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,int64 value)
```

AST · строки 231–242

```
233 Объявляет — int32 ebml_size = GetUIntSize(type);
236 Обновляет ebml_size операцией += с GetIntSize(value)
239 Операция — ebml_size++
241 Возвращает ebml_size
```

<a id="sym-473131"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 244 · function

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,uint64 value)
```

AST · строки 244–255

```
246 Объявляет — int32 ebml_size = GetUIntSize(type);
249 Обновляет ebml_size операцией += с GetUIntSize(value)
252 Операция — ebml_size++
254 Возвращает ebml_size
```

<a id="sym-473132"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 257 · function

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,float)
```

AST · строки 257–268

```
259 Объявляет — uint64 ebml_size = GetUIntSize(type);
262 Обновляет ebml_size операцией += с sizeof(float)
265 Операция — ebml_size++
267 Возвращает ebml_size
```

<a id="sym-473133"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 270 · function

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,const char * value)
```

AST · строки 270–284

```
271 Если (!value)
272   Возвращает 0
275 Объявляет — uint64 ebml_size = GetUIntSize(type);
278 Обновляет ebml_size операцией += с strlen(value)
281 Операция — ebml_size++
283 Возвращает ebml_size
```

<a id="sym-473134"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 286 · function

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,const uint8 * value,uint64 size)
```

AST · строки 286–300

```
287 Если (!value)
288   Возвращает 0
291 Объявляет — uint64 ebml_size = GetUIntSize(type);
294 Обновляет ebml_size операцией += с size
297 Обновляет ebml_size операцией += с GetCodedUIntSize(size)
299 Возвращает ebml_size
```

<a id="sym-473135"></a>

## mkvmuxer::EbmlDateElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 302 · function

```
uint64 mkvmuxer::EbmlDateElementSize(uint64 type)
```

AST · строки 302–313

```
304 Объявляет — uint64 ebml_size = GetUIntSize(type);
307 Обновляет ebml_size операцией += с kDateElementSize
310 Операция — ebml_size++
312 Возвращает ebml_size
```

<a id="sym-473136"></a>

## mkvmuxer::SerializeInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 315 · function

```
int32 mkvmuxer::SerializeInt(IMkvWriter * writer,int64 value,int32 size)
```

AST · строки 315–333

```
316 Если (!writer || size < 1 || size > 8)
317   Возвращает -1
319 Цикл — for (int32 i = 1; i <= size; ++i)
320   Объявляет — const int32 byte_count = size - i;
321   Объявляет — const int32 bit_count = byte_count * 8;
323   Объявляет — const int64 bb = value >> bit_count;
324   Объявляет — const uint8 b = static_cast<uint8>(bb);
326   Объявляет — const int32 status = writer->Write(&b, 1);
328   Если (status < 0)
329     Возвращает status
332 Возвращает 0
```

<a id="sym-473137"></a>

## mkvmuxer::SerializeFloat

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 335 · function

```
int32 mkvmuxer::SerializeFloat(IMkvWriter * writer,float f)
```

AST · строки 335–361

```
336 Если (!writer)
337   Возвращает -1
339 Вызывает assert(sizeof(uint32) == sizeof(float))
342 Объявляет — union U32 { uint32 u32; float f; } value;
346 Записывает в value.f значение f
348 Цикл — for (int32 i = 1; i <= 4; ++i)
349   Объявляет — const int32 byte_count = 4 - i;
350   Объявляет — const int32 bit_count = byte_count * 8;
352   Объявляет — const uint8 byte = static_cast<uint8>(value.u32 >> bit_count);
354   Объявляет — const int32 status = writer->Write(&byte, 1);
356   Если (status < 0)
357     Возвращает status
360 Возвращает 0
```

<a id="sym-473138"></a>

## mkvmuxer::WriteUInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 363 · function

```
int32 mkvmuxer::WriteUInt(IMkvWriter * writer,uint64 value)
```

AST · строки 363–370

```
364 Если (!writer)
365   Возвращает -1
367 Объявляет — int32 size = GetCodedUIntSize(value);
369 Возвращает WriteUIntSize(writer, value, size)
```

<a id="sym-473139"></a>

## mkvmuxer::WriteUIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 372 · function

```
int32 mkvmuxer::WriteUIntSize(IMkvWriter * writer,uint64 value,int32 size)
```

AST · строки 372–404

```
373 Если (!writer || size < 0 || size > 8)
374   Возвращает -1
376 Если (size > 0)
377   Объявляет — const uint64 bit = 1LL << (size * 7);
379   Если (value > (bit - 2))
380     Возвращает -1
382   Обновляет value операцией |= с bit
383 Иначе
384   Записывает в size значение 1
385   Объявляет — int64 bit;
387   Цикл — for (;;)
388     Записывает в bit значение 1LL << (size * 7)
389     Объявляет — const uint64 max = bit - 2;
391     Если (value <= max)
392       Выходит из ближайшего цикла или switch — break;
394     Операция — ++size
397   Если (size > 8)
398     Возвращает false
400   Обновляет value операцией |= с bit
403 Возвращает SerializeInt(writer, value, size)
```

<a id="sym-473140"></a>

## mkvmuxer::WriteID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 406 · function

```
int32 mkvmuxer::WriteID(IMkvWriter * writer,uint64 type)
```

AST · строки 406–415

```
407 Если (!writer)
408   Возвращает -1
410 Вызывает writer->ElementStartNotify(type, writer->Position())
412 Объявляет — const int32 size = GetUIntSize(type);
414 Возвращает SerializeInt(writer, type, size)
```

<a id="sym-473141"></a>

## mkvmuxer::WriteEbmlMasterElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 417 · function

```
bool mkvmuxer::WriteEbmlMasterElement(IMkvWriter * writer,uint64 type,uint64 size)
```

AST · строки 417–428

```
418 Если (!writer)
419   Возвращает false
421 Если (WriteID(writer, type))
422   Возвращает false
424 Если (WriteUInt(writer, size))
425   Возвращает false
427 Возвращает true
```

<a id="sym-473142"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 430 · function

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,uint64 value)
```

AST · строки 430–445

```
431 Если (!writer)
432   Возвращает false
434 Если (WriteID(writer, type))
435   Возвращает false
437 Объявляет — const uint64 size = GetUIntSize(value);
438 Если (WriteUInt(writer, size))
439   Возвращает false
441 Если (SerializeInt(writer, value, static_cast<int32>(size)))
442   Возвращает false
444 Возвращает true
```

<a id="sym-473143"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 447 · function

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,int64 value)
```

AST · строки 447–462

```
448 Если (!writer)
449   Возвращает false
451 Если (WriteID(writer, type))
452   Возвращает 0
454 Объявляет — const uint64 size = GetIntSize(value);
455 Если (WriteUInt(writer, size))
456   Возвращает false
458 Если (SerializeInt(writer, value, static_cast<int32>(size)))
459   Возвращает false
461 Возвращает true
```

<a id="sym-473144"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 464 · function

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,float value)
```

AST · строки 464–478

```
465 Если (!writer)
466   Возвращает false
468 Если (WriteID(writer, type))
469   Возвращает false
471 Если (WriteUInt(writer, 4))
472   Возвращает false
474 Если (SerializeFloat(writer, value))
475   Возвращает false
477 Возвращает true
```

<a id="sym-473145"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 480 · function

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,const char * value)
```

AST · строки 480–495

```
481 Если (!writer || !value)
482   Возвращает false
484 Если (WriteID(writer, type))
485   Возвращает false
487 Объявляет — const uint64 length = strlen(value);
488 Если (WriteUInt(writer, length))
489   Возвращает false
491 Если (writer->Write(value, static_cast<const uint32>(length)))
492   Возвращает false
494 Возвращает true
```

<a id="sym-473146"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 497 · function

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,const uint8 * value,uint64 size)
```

AST · строки 497–512

```
499 Если (!writer || !value || size < 1)
500   Возвращает false
502 Если (WriteID(writer, type))
503   Возвращает false
505 Если (WriteUInt(writer, size))
506   Возвращает false
508 Если (writer->Write(value, static_cast<uint32>(size)))
509   Возвращает false
511 Возвращает true
```

<a id="sym-473147"></a>

## mkvmuxer::WriteEbmlDateElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 514 · function

```
bool mkvmuxer::WriteEbmlDateElement(IMkvWriter * writer,uint64 type,int64 value)
```

AST · строки 514–528

```
515 Если (!writer)
516   Возвращает false
518 Если (WriteID(writer, type))
519   Возвращает false
521 Если (WriteUInt(writer, kDateElementSize))
522   Возвращает false
524 Если (SerializeInt(writer, value, kDateElementSize))
525   Возвращает false
527 Возвращает true
```

<a id="sym-473148"></a>

## mkvmuxer::WriteFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 530 · function

```
uint64 mkvmuxer::WriteFrame(IMkvWriter * writer,const Frame * const frame,Cluster * cluster)
```

AST · строки 530–549

```
532 Если (!writer || !frame || !frame->IsValid() || !cluster || !cluster->timecode_scale())
534   Возвращает 0
540 Объявляет — const int64 relative_timecode = cluster->GetRelativeTimecode( frame->timestamp() / cluster->timecode_scale());
542 Если (relative_timecode < 0 || relative_timecode > kMaxBlockTimecode)
543   Возвращает 0
545 Возвращает frame->CanBeSimpleBlock() ? WriteSimpleBlock(writer, frame, relative_timecode) : WriteBlock(writer, frame, relative_timecode, cluster->timecode_scale())
```

<a id="sym-473149"></a>

## mkvmuxer::WriteVoidElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 551 · function

```
uint64 mkvmuxer::WriteVoidElement(IMkvWriter * writer,uint64 size)
```

AST · строки 551–585

```
552 Если (!writer)
553   Возвращает false
556 Объявляет — uint64 void_entry_size = size - 1 - GetCodedUIntSize(size - 1);
557 Объявляет — uint64 void_size = EbmlMasterElementSize(kMkvVoid, void_entry_size) + void_entry_size;
560 Если (void_size != size)
561   Возвращает 0
563 Объявляет — const int64 payload_position = writer->Position();
564 Если (payload_position < 0)
565   Возвращает 0
567 Если (WriteID(writer, kMkvVoid))
568   Возвращает 0
570 Если (WriteUInt(writer, void_entry_size))
571   Возвращает 0
573 Объявляет — const uint8 value = 0;
574 Цикл — for (int32 i = 0; i < static_cast<int32>(void_entry_size); ++i)
575   Если (writer->Write(&value, 1))
576     Возвращает 0
579 Объявляет — const int64 stop_position = writer->Position();
580 Если (stop_position < 0 || stop_position - payload_position != static_cast<int64>(void_size))
582   Возвращает 0
584 Возвращает void_size
```

<a id="sym-473150"></a>

## mkvmuxer::GetVersion

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 587 · function

```
void mkvmuxer::GetVersion(int32 * major,int32 * minor,int32 * build,int32 * revision)
```

AST · строки 587–592

```
588 Записывает в *major значение 0
589 Записывает в *minor значение 2
590 Записывает в *build значение 1
591 Записывает в *revision значение 0
```

<a id="sym-473151"></a>

## mkvmuxer::MakeUID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.cpp, строка 596 · function

```
mkvmuxer::uint64 mkvmuxer::MakeUID(unsigned int * seed)
```

AST · строки 596–629

```
597 Объявляет — uint64 uid = 0;
599 Ветка препроцессора — #ifdef __MINGW32__
600   Вызывает srand(*seed)
603 Цикл — for (int i = 0; i < 7; ++i)
604   Обновляет uid операцией <<= с 8
607   Ветка препроцессора — #ifdef _MSC_VER
608     Операция — (void)seed
609     Объявляет — const int32 nn = rand();
610     Ветка препроцессора — #elif __ANDROID__
611       Объявляет — int32 temp_num = 1;
612       Объявляет — int fd = open("/dev/urandom", O_RDONLY);
613       Если (fd != -1)
614         Вызывает read(fd, &temp_num, sizeof(int32))
615         Вызывает close(fd)
617       Объявляет — const int32 nn = temp_num;
618       Ветка препроцессора — #elif defined __MINGW32__
619         Объявляет — const int32 nn = rand();
620         Ветка препроцессора — #else
621           Объявляет — const int32 nn = rand_r(seed);
623   Объявляет — const int32 n = 0xFF & (nn >> 4);
625   Обновляет uid операцией |= с n
628 Возвращает uid
```

<a id="sym-473152"></a>

## mkvmuxer::SerializeInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 23 · prototype

```
int32 mkvmuxer::SerializeInt(IMkvWriter * writer,int64 value,int32 size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473136)

Комментарий исходника

```
Writes out |value| in Big Endian order. Returns 0 on success.
```

<a id="sym-473153"></a>

## mkvmuxer::GetUIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 26 · prototype

```
int32 mkvmuxer::GetUIntSize(uint64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473127)

Комментарий исходника

```
Returns the size in bytes of the element.
```

<a id="sym-473154"></a>

## mkvmuxer::GetIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 27 · prototype

```
int32 mkvmuxer::GetIntSize(int64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473128)

<a id="sym-473155"></a>

## mkvmuxer::GetCodedUIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 28 · prototype

```
int32 mkvmuxer::GetCodedUIntSize(uint64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473126)

<a id="sym-473156"></a>

## mkvmuxer::EbmlMasterElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 29 · prototype

```
uint64 mkvmuxer::EbmlMasterElementSize(uint64 type,uint64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473129)

<a id="sym-473157"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 30 · prototype

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,int64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473130)

<a id="sym-473158"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 31 · prototype

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,uint64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473131)

<a id="sym-473159"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 32 · prototype

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,float value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473132)

<a id="sym-473160"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 33 · prototype

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,const char * value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473133)

<a id="sym-473161"></a>

## mkvmuxer::EbmlElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 34 · prototype

```
uint64 mkvmuxer::EbmlElementSize(uint64 type,const uint8 * value,uint64 size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473134)

<a id="sym-473162"></a>

## mkvmuxer::EbmlDateElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 35 · prototype

```
uint64 mkvmuxer::EbmlDateElementSize(uint64 type)
```

[Разбор связанной реализации](symbols-0474.md#sym-473135)

<a id="sym-473163"></a>

## mkvmuxer::WriteUInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 40 · prototype

```
int32 mkvmuxer::WriteUInt(IMkvWriter * writer,uint64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473138)

Комментарий исходника

```
Creates an EBML coded number from |value| and writes it out. The size of
the coded number is determined by the value of |value|. |value| must not
be in a coded form. Returns 0 on success.
```

<a id="sym-473164"></a>

## mkvmuxer::WriteUIntSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 45 · prototype

```
int32 mkvmuxer::WriteUIntSize(IMkvWriter * writer,uint64 value,int32 size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473139)

Комментарий исходника

```
Creates an EBML coded number from |value| and writes it out. The size of
the coded number is determined by the value of |size|. |value| must not
be in a coded form. Returns 0 on success.
```

<a id="sym-473165"></a>

## mkvmuxer::WriteEbmlMasterElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 48 · prototype

```
bool mkvmuxer::WriteEbmlMasterElement(IMkvWriter * writer,uint64 value,uint64 size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473141)

Комментарий исходника

```
Output an Mkv master element. Returns true if the element was written.
```

<a id="sym-473166"></a>

## mkvmuxer::WriteID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 52 · prototype

```
int32 mkvmuxer::WriteID(IMkvWriter * writer,uint64 type)
```

[Разбор связанной реализации](symbols-0474.md#sym-473140)

Комментарий исходника

```
Outputs an Mkv ID, calls |IMkvWriter::ElementStartNotify|, and passes the
ID to |SerializeInt|. Returns 0 on success.
```

<a id="sym-473167"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 55 · prototype

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,uint64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473142)

Комментарий исходника

```
Output an Mkv non-master element. Returns true if the element was written.
```

<a id="sym-473168"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 56 · prototype

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,int64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473143)

<a id="sym-473169"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 57 · prototype

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,float value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473144)

<a id="sym-473170"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 58 · prototype

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,const char * value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473145)

<a id="sym-473171"></a>

## mkvmuxer::WriteEbmlElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 59 · prototype

```
bool mkvmuxer::WriteEbmlElement(IMkvWriter * writer,uint64 type,const uint8 * value,uint64 size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473146)

<a id="sym-473172"></a>

## mkvmuxer::WriteEbmlDateElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 61 · prototype

```
bool mkvmuxer::WriteEbmlDateElement(IMkvWriter * writer,uint64 type,int64 value)
```

[Разбор связанной реализации](symbols-0474.md#sym-473147)

<a id="sym-473173"></a>

## mkvmuxer::WriteFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 65 · prototype

```
uint64 mkvmuxer::WriteFrame(IMkvWriter * writer,const Frame * const frame,Cluster * cluster)
```

[Разбор связанной реализации](symbols-0474.md#sym-473148)

Комментарий исходника

```
Output a Mkv Frame. It decides the correct element to write (Block vs
SimpleBlock) based on the parameters of the Frame.
```

<a id="sym-473174"></a>

## mkvmuxer::WriteVoidElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 71 · prototype

```
uint64 mkvmuxer::WriteVoidElement(IMkvWriter * writer,uint64 size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473149)

Комментарий исходника

```
Output a void element. |size| must be the entire size in bytes that will be
void. The function will calculate the size of the void header and subtract
it from |size|.
```

<a id="sym-473175"></a>

## mkvmuxer::GetVersion

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 75 · prototype

```
void mkvmuxer::GetVersion(int32 * major,int32 * minor,int32 * build,int32 * revision)
```

[Разбор связанной реализации](symbols-0474.md#sym-473150)

Комментарий исходника

```
Returns the version number of the muxer in |major|, |minor|, |build|,
and |revision|.
```

<a id="sym-473176"></a>

## mkvmuxer::MakeUID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvmuxerutil.hpp, строка 79 · prototype

```
uint64 mkvmuxer::MakeUID(unsigned int * seed)
```

[Разбор связанной реализации](symbols-0474.md#sym-473151)

Комментарий исходника

```
Returns a random number to be used for UID, using |seed| to seed
the random-number generator (see POSIX rand_r() for semantics).
```

<a id="sym-473177"></a>

## mkvparser::isnan

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 32 · function

```
bool mkvparser::isnan(double val)
```

AST · строки 32–32

```
32 Возвращает !!_isnan(val)
```

<a id="sym-473178"></a>

## mkvparser::isinf

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 33 · function

```
bool mkvparser::isinf(double val)
```

AST · строки 33–33

```
33 Возвращает !_finite(val)
```

<a id="sym-473179"></a>

## mkvparser::IMkvReader::~IMkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 39 · function

```
mkvparser::IMkvReader::~IMkvReader()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-473180"></a>

## mkvparser::SafeArrayAlloc

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 41 · function

```
Type * mkvparser::SafeArrayAlloc(unsigned long long num_elements,unsigned long long element_size)
```

AST · строки 41–54

```
43 Если (num_elements == 0 || element_size == 0)
44   Возвращает NULL
46 Объявляет — const size_t kMaxAllocSize = 0x80000000;
47 Объявляет — const unsigned long long num_bytes = num_elements * element_size;
48 Если (element_size > (kMaxAllocSize / num_elements))
49   Возвращает NULL
50 Если (num_bytes != static_cast<size_t>(num_bytes))
51   Возвращает NULL
53 Возвращает new (std::nothrow) Type[static_cast<size_t>(num_bytes)]
```

<a id="sym-473181"></a>

## mkvparser::GetVersion

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 56 · function

```
void mkvparser::GetVersion(int & major,int & minor,int & build,int & revision)
```

AST · строки 56–61

```
57 Записывает в major значение 1
58 Записывает в minor значение 0
59 Записывает в build значение 0
60 Записывает в revision значение 30
```

<a id="sym-473182"></a>

## mkvparser::ReadUInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 63 · function

```
long long mkvparser::ReadUInt(IMkvReader * pReader,long long pos,long & len)
```

AST · строки 63–110

```
64 Если (!pReader || pos < 0)
65   Возвращает E_FILE_FORMAT_INVALID
67 Записывает в len значение 1
68 Объявляет — unsigned char b;
69 Объявляет — int status = pReader->Read(pos, 1, &b);
71 Если (status < 0)
72   Возвращает status
74 Если (status > 0)
75   Возвращает E_BUFFER_NOT_FULL
77 Если (b == 0)
78   Возвращает E_FILE_FORMAT_INVALID
80 Объявляет — unsigned char m = 0x80;
82 Цикл с условием — while (!(b & m))
83   Обновляет m операцией >>= с 1
84   Операция — ++len
87 Объявляет — long long result = b & (~m);
88 Операция — ++pos
90 Цикл — for (int i = 1; i < len; ++i)
91   Записывает в status значение pReader->Read(pos, 1, &b)
93   Если (status < 0)
94     Записывает в len значение 1
95     Возвращает status
98   Если (status > 0)
99     Записывает в len значение 1
100     Возвращает E_BUFFER_NOT_FULL
103   Обновляет result операцией <<= с 8
104   Обновляет result операцией |= с b
106   Операция — ++pos
109 Возвращает result
```

<a id="sym-473183"></a>

## mkvparser::ReadID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 119 · function

```
long long mkvparser::ReadID(IMkvReader * pReader,long long pos,long & len)
```

AST · строки 119–171

```
120 Если (pReader == NULL || pos < 0)
121   Возвращает E_FILE_FORMAT_INVALID
125 Объявляет — unsigned char temp_byte = 0;
126 Объявляет — int read_status = pReader->Read(pos, 1, &temp_byte);
128 Если (read_status < 0)
129   Возвращает E_FILE_FORMAT_INVALID
130 Иначе
130   Если (read_status > 0)
131     Возвращает E_BUFFER_NOT_FULL
133 Если (temp_byte == 0)
134   Возвращает E_FILE_FORMAT_INVALID
136 Объявляет — int bit_pos = 0;
137 Объявляет — const int kMaxIdLengthInBytes = 4;
138 Объявляет — const int kCheckByte = 0x80;
141 Объявляет — bool found_bit = false;
142 Цикл — for (; bit_pos < kMaxIdLengthInBytes; ++bit_pos)
143   Если ((kCheckByte >> bit_pos) & temp_byte)
144     Записывает в found_bit значение true
145     Выходит из ближайшего цикла или switch — break;
149 Если (!found_bit)
151   Возвращает E_FILE_FORMAT_INVALID
155 Объявляет — const int id_length = bit_pos + 1;
156 Объявляет — long long ebml_id = temp_byte;
157 Цикл — for (int i = 1; i < id_length; ++i)
158   Обновляет ebml_id операцией <<= с 8
159   Записывает в read_status значение pReader->Read(pos + i, 1, &temp_byte)
161   Если (read_status < 0)
162     Возвращает E_FILE_FORMAT_INVALID
163   Иначе
163     Если (read_status > 0)
164       Возвращает E_BUFFER_NOT_FULL
166   Обновляет ebml_id операцией |= с temp_byte
169 Записывает в len значение id_length
170 Возвращает ebml_id
```

<a id="sym-473184"></a>

## mkvparser::GetUIntLength

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 173 · function

```
long long mkvparser::GetUIntLength(IMkvReader * pReader,long long pos,long & len)
```

AST · строки 173–206

```
174 Если (!pReader || pos < 0)
175   Возвращает E_FILE_FORMAT_INVALID
177 Объявляет — long long total, available;
179 Объявляет — int status = pReader->Length(&total, &available);
180 Если (status < 0 || (total >= 0 && available > total))
181   Возвращает E_FILE_FORMAT_INVALID
183 Записывает в len значение 1
185 Если (pos >= available)
186   Возвращает pos
188 Объявляет — unsigned char b;
190 Записывает в status значение pReader->Read(pos, 1, &b)
192 Если (status != 0)
193   Возвращает status
195 Если (b == 0)
196   Возвращает E_FILE_FORMAT_INVALID
198 Объявляет — unsigned char m = 0x80;
200 Цикл с условием — while (!(b & m))
201   Обновляет m операцией >>= с 1
202   Операция — ++len
205 Возвращает 0
```

<a id="sym-473185"></a>

## mkvparser::UnserializeUInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 210 · function

```
long long mkvparser::UnserializeUInt(IMkvReader * pReader,long long pos,long long size)
```

AST · строки 210–231

```
211 Если (!pReader || pos < 0 || (size <= 0) || (size > 8))
212   Возвращает E_FILE_FORMAT_INVALID
214 Объявляет — long long result = 0;
216 Цикл — for (long long i = 0; i < size; ++i)
217   Объявляет — unsigned char b;
219   Объявляет — const long status = pReader->Read(pos, 1, &b);
221   Если (status < 0)
222     Возвращает status
224   Обновляет result операцией <<= с 8
225   Обновляет result операцией |= с b
227   Операция — ++pos
230 Возвращает result
```

<a id="sym-473186"></a>

## mkvparser::UnserializeFloat

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 233 · function

```
long mkvparser::UnserializeFloat(IMkvReader * pReader,long long pos,long long size_,double & result)
```

AST · строки 233–289

```
235 Если (!pReader || pos < 0 || ((size_ != 4) && (size_ != 8)))
236   Возвращает E_FILE_FORMAT_INVALID
238 Объявляет — const long size = static_cast<long>(size_);
240 Объявляет — unsigned char buf[8];
242 Объявляет — const int status = pReader->Read(pos, size, buf);
244 Если (status < 0)
245   Возвращает status
247 Если (size == 4)
248   Операция — union { float f; unsigned long ff; }
253   Записывает в ff значение 0
255   Цикл — for (int i = 0;;)
256     Обновляет ff операцией |= с buf[i]
258     Если (++i >= 4)
259       Выходит из ближайшего цикла или switch — break;
261     Обновляет ff операцией <<= с 8
264   Записывает в result значение f
265 Иначе
266   Операция — union { double d; unsigned long long dd; }
271   Записывает в dd значение 0
273   Цикл — for (int i = 0;;)
274     Обновляет dd операцией |= с buf[i]
276     Если (++i >= 8)
277       Выходит из ближайшего цикла или switch — break;
279     Обновляет dd операцией <<= с 8
282   Записывает в result значение d
285 Если (mkvparser::isinf(result) || mkvparser::isnan(result))
286   Возвращает E_FILE_FORMAT_INVALID
288 Возвращает 0
```

<a id="sym-473187"></a>

## mkvparser::UnserializeInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 291 · function

```
long mkvparser::UnserializeInt(IMkvReader * pReader,long long pos,long long size,long long & result_ref)
```

AST · строки 291–321

```
293 Если (!pReader || pos < 0 || size < 1 || size > 8)
294   Возвращает E_FILE_FORMAT_INVALID
296 Объявляет — signed char first_byte = 0;
297 Объявляет — const long status = pReader->Read(pos, 1, (unsigned char*)&first_byte);
299 Если (status < 0)
300   Возвращает status
302 Объявляет — unsigned long long result = first_byte;
303 Операция — ++pos
305 Цикл — for (long i = 1; i < size; ++i)
306   Объявляет — unsigned char b;
308   Объявляет — const long status = pReader->Read(pos, 1, &b);
310   Если (status < 0)
311     Возвращает status
313   Обновляет result операцией <<= с 8
314   Обновляет result операцией |= с b
316   Операция — ++pos
319 Записывает в result_ref значение static_cast<long long>(result)
320 Возвращает 0
```

<a id="sym-473188"></a>

## mkvparser::UnserializeString

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 323 · function

```
long mkvparser::UnserializeString(IMkvReader * pReader,long long pos,long long size,char * & str)
```

AST · строки 323–351

```
325 Операция — delete[] str
326 Записывает в str значение NULL
328 Если (size >= LONG_MAX || size < 0)
329   Возвращает E_FILE_FORMAT_INVALID
332 Объявляет — const long required_size = static_cast<long>(size) + 1;
334 Записывает в str значение SafeArrayAlloc<char>(1, required_size)
335 Если (str == NULL)
336   Возвращает E_FILE_FORMAT_INVALID
338 Объявляет — unsigned char* const buf = reinterpret_cast<unsigned char*>(str);
340 Объявляет — const long status = pReader->Read(pos, static_cast<long>(size), buf);
342 Если (status)
343   Операция — delete[] str
344   Записывает в str значение NULL
346   Возвращает status
349 Записывает в str[required_size - 1] значение '\0'
350 Возвращает 0
```

<a id="sym-473189"></a>

## mkvparser::ParseElementHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 353 · function

```
long mkvparser::ParseElementHeader(IMkvReader * pReader,long long & pos,long long stop,long long & id,long long & size)
```

AST · строки 353–393

```
356 Если (stop >= 0 && pos >= stop)
357   Возвращает E_FILE_FORMAT_INVALID
359 Объявляет — long len;
361 Записывает в id значение ReadID(pReader, pos, len)
363 Если (id < 0)
364   Возвращает E_FILE_FORMAT_INVALID
366 Обновляет pos операцией += с len
368 Если (stop >= 0 && pos >= stop)
369   Возвращает E_FILE_FORMAT_INVALID
371 Записывает в size значение ReadUInt(pReader, pos, len)
373 Если (size < 0 || len < 1 || len > 8)
376   Возвращает E_FILE_FORMAT_INVALID
380 Объявляет — const unsigned long long rollover_check = static_cast<unsigned long long>(pos) + len;
382 Если (rollover_check > LLONG_MAX)
383   Возвращает E_FILE_FORMAT_INVALID
385 Обновляет pos операцией += с len
389 Если (stop >= 0 && pos >= stop)
390   Возвращает E_FILE_FORMAT_INVALID
392 Возвращает 0
```

<a id="sym-473190"></a>

## mkvparser::Match

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 395 · function

```
bool mkvparser::Match(IMkvReader * pReader,long long & pos,unsigned long expected_id,long long & val)
```

AST · строки 395–431

```
397 Если (!pReader || pos < 0)
398   Возвращает false
400 Объявляет — long long total = 0;
401 Объявляет — long long available = 0;
403 Объявляет — const long status = pReader->Length(&total, &available);
404 Если (status < 0 || (total >= 0 && available > total))
405   Возвращает false
407 Объявляет — long len = 0;
409 Объявляет — const long long id = ReadID(pReader, pos, len);
410 Если (id < 0 || (available - pos) > len)
411   Возвращает false
413 Если (static_cast<unsigned long>(id) != expected_id)
414   Возвращает false
416 Обновляет pos операцией += с len
418 Объявляет — const long long size = ReadUInt(pReader, pos, len);
419 Если (size < 0 || size > 8 || len < 1 || len > 8 || (available - pos) > len)
420   Возвращает false
422 Обновляет pos операцией += с len
424 Записывает в val значение UnserializeUInt(pReader, pos, size)
425 Если (val < 0)
426   Возвращает false
428 Обновляет pos операцией += с size
430 Возвращает true
```

<a id="sym-473191"></a>

## mkvparser::Match

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 433 · function

```
bool mkvparser::Match(IMkvReader * pReader,long long & pos,unsigned long expected_id,unsigned char * & buf,size_t & buflen)
```

AST · строки 433–490

```
435 Если (!pReader || pos < 0)
436   Возвращает false
438 Объявляет — long long total = 0;
439 Объявляет — long long available = 0;
441 Объявляет — long status = pReader->Length(&total, &available);
442 Если (status < 0 || (total >= 0 && available > total))
443   Возвращает false
445 Объявляет — long len = 0;
446 Объявляет — const long long id = ReadID(pReader, pos, len);
447 Если (id < 0 || (available - pos) > len)
448   Возвращает false
450 Если (static_cast<unsigned long>(id) != expected_id)
451   Возвращает false
453 Обновляет pos операцией += с len
455 Объявляет — const long long size = ReadUInt(pReader, pos, len);
456 Если (size < 0 || len <= 0 || len > 8 || (available - pos) > len)
457   Возвращает false
459 Объявляет — unsigned long long rollover_check = static_cast<unsigned long long>(pos) + len;
461 Если (rollover_check > LLONG_MAX)
462   Возвращает false
464 Обновляет pos операцией += с len
466 Записывает в rollover_check значение static_cast<unsigned long long>(pos) + size
467 Если (rollover_check > LLONG_MAX)
468   Возвращает false
470 Если ((pos + size) > available)
471   Возвращает false
473 Если (size >= LONG_MAX)
474   Возвращает false
476 Объявляет — const long buflen_ = static_cast<long>(size);
478 Записывает в buf значение SafeArrayAlloc<unsigned char>(1, buflen_)
479 Если (!buf)
480   Возвращает false
482 Записывает в status значение pReader->Read(pos, buflen_, buf)
483 Если (status != 0)
484   Возвращает false
486 Записывает в buflen значение buflen_
488 Обновляет pos операцией += с size
489 Возвращает true
```

<a id="sym-473192"></a>

## mkvparser::EBMLHeader::EBMLHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 492 · function

```
mkvparser::EBMLHeader::EBMLHeader()
```

AST · строки 492–492

```
492 Инициализирует — : m_docType(NULL)
492 Вызывает Init()
```

<a id="sym-473193"></a>

## mkvparser::EBMLHeader::~EBMLHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 494 · function

```
mkvparser::EBMLHeader::~EBMLHeader()
```

AST · строки 494–494

```
494 Операция — delete[] m_docType
```

<a id="sym-473194"></a>

## mkvparser::EBMLHeader::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 496 · function

```
void mkvparser::EBMLHeader::Init()
```

AST · строки 496–509

```
497 Записывает в m_version значение 1
498 Записывает в m_readVersion значение 1
499 Записывает в m_maxIdLength значение 4
500 Записывает в m_maxSizeLength значение 8
502 Если (m_docType)
503   Операция — delete[] m_docType
504   Записывает в m_docType значение NULL
507 Записывает в m_docTypeVersion значение 1
508 Записывает в m_docTypeReadVersion значение 1
```

<a id="sym-473195"></a>

## mkvparser::EBMLHeader::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 511 · function

```
long long mkvparser::EBMLHeader::Parse(IMkvReader * pReader,long long & pos)
```

AST · строки 511–657

```
512 Если (!pReader)
513   Возвращает E_FILE_FORMAT_INVALID
515 Объявляет — long long total, available;
517 Объявляет — long status = pReader->Length(&total, &available);
519 Если (status < 0)
520   Возвращает status
522 Записывает в pos значение 0
525 Объявляет — const long long kMaxScanBytes = (available >= 1024) ? 1024 : available;
526 Объявляет — const unsigned char kEbmlByte0 = 0x1A;
527 Объявляет — unsigned char scan_byte = 0;
529 Цикл с условием — while (pos < kMaxScanBytes)
530   Записывает в status значение pReader->Read(pos, 1, &scan_byte)
532   Если (status < 0)
533     Возвращает status
534   Иначе
534     Если (status > 0)
535       Возвращает E_BUFFER_NOT_FULL
537   Если (scan_byte == kEbmlByte0)
538     Выходит из ближайшего цикла или switch — break;
540   Операция — ++pos
543 Объявляет — long len = 0;
544 Объявляет — const long long ebml_id = ReadID(pReader, pos, len);
547 Если (len != 4 || ebml_id != mkvmuxer::kMkvEBML)
548   Возвращает E_FILE_FORMAT_INVALID
551 Обновляет pos операцией += с 4
554 Объявляет — long long result = GetUIntLength(pReader, pos, len);
556 Если (result < 0)
557   Возвращает E_FILE_FORMAT_INVALID
558 Иначе
558   Если (result > 0)
559     Возвращает E_BUFFER_NOT_FULL
561 Если (len < 1 || len > 8)
562   Возвращает E_FILE_FORMAT_INVALID
564 Если ((total >= 0) && ((total - pos) < len))
565   Возвращает E_FILE_FORMAT_INVALID
567 Если ((available - pos) < len)
568   Возвращает pos + len
571 Записывает в result значение ReadUInt(pReader, pos, len)
573 Если (result < 0)
574   Возвращает result
576 Обновляет pos операцией += с len
580 Если ((total >= 0) && ((total - pos) < result))
581   Возвращает E_FILE_FORMAT_INVALID
583 Если ((available - pos) < result)
584   Возвращает pos + result
586 Объявляет — const long long end = pos + result;
588 Вызывает Init()
590 Цикл с условием — while (pos < end)
591   Объявляет — long long id, size;
593   Записывает в status значение ParseElementHeader(pReader, pos, end, id, size)
595   Если (status < 0)
596     Возвращает status
598   Если (size == 0)
599     Возвращает E_FILE_FORMAT_INVALID
601   Если (id == mkvmuxer::kMkvEBMLVersion)
602     Записывает в m_version значение UnserializeUInt(pReader, pos, size)
604     Если (m_version <= 0)
605       Возвращает E_FILE_FORMAT_INVALID
606   Иначе
606     Если (id == mkvmuxer::kMkvEBMLReadVersion)
607       Записывает в m_readVersion значение UnserializeUInt(pReader, pos, size)
609       Если (m_readVersion <= 0)
610         Возвращает E_FILE_FORMAT_INVALID
611     Иначе
611       Если (id == mkvmuxer::kMkvEBMLMaxIDLength)
612         Записывает в m_maxIdLength значение UnserializeUInt(pReader, pos, size)
614         Если (m_maxIdLength <= 0)
615           Возвращает E_FILE_FORMAT_INVALID
616       Иначе
616         Если (id == mkvmuxer::kMkvEBMLMaxSizeLength)
617           Записывает в m_maxSizeLength значение UnserializeUInt(pReader, pos, size)
619           Если (m_maxSizeLength <= 0)
620             Возвращает E_FILE_FORMAT_INVALID
621         Иначе
621           Если (id == mkvmuxer::kMkvDocType)
622             Если (m_docType)
623               Возвращает E_FILE_FORMAT_INVALID
625             Записывает в status значение UnserializeString(pReader, pos, size, m_docType)
627             Если (status)
628               Возвращает status
629           Иначе
629             Если (id == mkvmuxer::kMkvDocTypeVersion)
630               Записывает в m_docTypeVersion значение UnserializeUInt(pReader, pos, size)
632               Если (m_docTypeVersion <= 0)
633                 Возвращает E_FILE_FORMAT_INVALID
634             Иначе
634               Если (id == mkvmuxer::kMkvDocTypeReadVersion)
635                 Записывает в m_docTypeReadVersion значение UnserializeUInt(pReader, pos, size)
637                 Если (m_docTypeReadVersion <= 0)
638                   Возвращает E_FILE_FORMAT_INVALID
641   Обновляет pos операцией += с size
644 Если (pos != end)
645   Возвращает E_FILE_FORMAT_INVALID
648 Если (m_docType == NULL || m_docTypeReadVersion <= 0 || m_docTypeVersion <= 0)
649   Возвращает E_FILE_FORMAT_INVALID
652 Если (m_maxIdLength <= 0 || m_maxIdLength > 4 || m_maxSizeLength <= 0 || m_maxSizeLength > 8)
654   Возвращает E_FILE_FORMAT_INVALID
656 Возвращает 0
```

<a id="sym-473196"></a>

## mkvparser::Segment::Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 659 · function

```
mkvparser::Segment::Segment(IMkvReader * pReader,long long elem_start,long long start,long long size)
```

AST · строки 659–678

```
662 Инициализирует — : m_pReader(pReader), m_element_start(elem_start), // m_element_size(elem_size), m_start(start), m_size(size), m_pos(start), m_pUnknownSize(0), m_pSeekHead(NULL), m_pInfo(NULL), m_pTracks(NULL), m_pCues(NULL), m_pChapters(NULL), m_pTags(NULL), m_clusters(NULL), m_clusterCount(0), m_clusterPreloadCount(0), m_clusterSize(0)
678 Пустое тело функции.
```

<a id="sym-473197"></a>

## mkvparser::Segment::~Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 680 · function

```
mkvparser::Segment::~Segment()
```

AST · строки 680–699

```
681 Объявляет — const long count = m_clusterCount + m_clusterPreloadCount;
683 Объявляет — Cluster** i = m_clusters;
684 Объявляет — Cluster** j = m_clusters + count;
686 Цикл с условием — while (i != j)
687   Объявляет — Cluster* const p = *i++;
688   Операция — delete p
691 Операция — delete[] m_clusters
693 Операция — delete m_pTracks
694 Операция — delete m_pInfo
695 Операция — delete m_pCues
696 Операция — delete m_pChapters
697 Операция — delete m_pTags
698 Операция — delete m_pSeekHead
```

<a id="sym-473198"></a>

## mkvparser::Segment::CreateInstance

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 701 · function

```
long long mkvparser::Segment::CreateInstance(IMkvReader * pReader,long long pos,Segment * & pSegment)
```

AST · строки 701–816

```
703 Если (pReader == NULL || pos < 0)
704   Возвращает E_PARSE_FAILED
706 Записывает в pSegment значение NULL
708 Объявляет — long long total, available;
710 Объявляет — const long status = pReader->Length(&total, &available);
712 Если (status < 0)
713   Возвращает status
715 Если (available < 0)
716   Возвращает -1
718 Если ((total >= 0) && (available > total))
719   Возвращает -1
738 Цикл — for (;;)
739   Если ((total >= 0) && (pos >= total))
740     Возвращает E_FILE_FORMAT_INVALID
743   Объявляет — long len;
744   Объявляет — long long result = GetUIntLength(pReader, pos, len);
746   Если (result)
747     Возвращает result
749   Если ((total >= 0) && ((pos + len) > total))
750     Возвращает E_FILE_FORMAT_INVALID
752   Если ((pos + len) > available)
753     Возвращает pos + len
755   Объявляет — const long long idpos = pos;
756   Объявляет — const long long id = ReadID(pReader, pos, len);
758   Если (id < 0)
759     Возвращает E_FILE_FORMAT_INVALID
761   Обновляет pos операцией += с len
765   Записывает в result значение GetUIntLength(pReader, pos, len)
767   Если (result)
768     Возвращает result
770   Если ((total >= 0) && ((pos + len) > total))
771     Возвращает E_FILE_FORMAT_INVALID
773   Если ((pos + len) > available)
774     Возвращает pos + len
776   Объявляет — long long size = ReadUInt(pReader, pos, len);
778   Если (size < 0)
779     Возвращает size
781   Обновляет pos операцией += с len
786   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
788   Если (id == mkvmuxer::kMkvSegment)
789     Если (size == unknown_size)
790       Записывает в size значение -1
792     Иначе
792       Если (total < 0)
793         Записывает в size значение -1
795       Иначе
795         Если ((pos + size) > total)
796           Записывает в size значение -1
798     Записывает в pSegment значение new (std::nothrow) Segment(pReader, idpos, pos, size)
799     Если (pSegment == NULL)
800       Возвращает E_PARSE_FAILED
802     Возвращает 0
805   Если (size == unknown_size)
806     Возвращает E_FILE_FORMAT_INVALID
808   Если ((total >= 0) && ((pos + size) > total))
809     Возвращает E_FILE_FORMAT_INVALID
811   Если ((pos + size) > available)
812     Возвращает pos + size
814   Обновляет pos операцией += с size
```

<a id="sym-473199"></a>

## mkvparser::Segment::ParseHeaders

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 818 · function

```
long long mkvparser::Segment::ParseHeaders()
```

AST · строки 818–1022

```
822 Объявляет — long long total, available;
824 Объявляет — const int status = m_pReader->Length(&total, &available);
826 Если (status < 0)
827   Возвращает status
829 Если (total > 0 && available > total)
830   Возвращает E_FILE_FORMAT_INVALID
832 Объявляет — const long long segment_stop = (m_size < 0) ? -1 : m_start + m_size;
834 Если ((segment_stop >= 0 && total >= 0 && segment_stop > total) || (segment_stop >= 0 && m_pos > segment_stop))
836   Возвращает E_FILE_FORMAT_INVALID
839 Цикл — for (;;)
840   Если ((total >= 0) && (m_pos >= total))
841     Выходит из ближайшего цикла или switch — break;
843   Если ((segment_stop >= 0) && (m_pos >= segment_stop))
844     Выходит из ближайшего цикла или switch — break;
846   Объявляет — long long pos = m_pos;
847   Объявляет — const long long element_start = pos;
850   Объявляет — unsigned long long rollover_check = pos + 1ULL;
851   Если (rollover_check > LLONG_MAX)
852     Возвращает E_FILE_FORMAT_INVALID
854   Если ((pos + 1) > available)
855     Возвращает (pos + 1)
857   Объявляет — long len;
858   Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
860   Если (result < 0)
861     Возвращает result
863   Если (result > 0)
865     Возвращает (pos + 1)
868   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
869     Возвращает E_FILE_FORMAT_INVALID
871   Если ((pos + len) > available)
872     Возвращает pos + len
874   Объявляет — const long long idpos = pos;
875   Объявляет — const long long id = ReadID(m_pReader, idpos, len);
877   Если (id < 0)
878     Возвращает E_FILE_FORMAT_INVALID
880   Если (id == mkvmuxer::kMkvCluster)
881     Выходит из ближайшего цикла или switch — break;
883   Обновляет pos операцией += с len
885   Если ((pos + 1) > available)
886     Возвращает (pos + 1)
889   Записывает в result значение GetUIntLength(m_pReader, pos, len)
891   Если (result < 0)
892     Возвращает result
894   Если (result > 0)
896     Возвращает (pos + 1)
899   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
900     Возвращает E_FILE_FORMAT_INVALID
902   Если ((pos + len) > available)
903     Возвращает pos + len
905   Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
907   Если (size < 0 || len < 1 || len > 8)
910     Возвращает size
913   Обновляет pos операцией += с len
916   Записывает в rollover_check значение static_cast<unsigned long long>(pos) + size
917   Если (rollover_check > LLONG_MAX)
918     Возвращает E_FILE_FORMAT_INVALID
920   Объявляет — const long long element_size = size + pos - element_start;
924   Если ((segment_stop >= 0) && ((pos + size) > segment_stop))
925     Возвращает E_FILE_FORMAT_INVALID
929   Если ((pos + size) > available)
930     Возвращает pos + size
932   Если (id == mkvmuxer::kMkvInfo)
933     Если (m_pInfo)
934       Возвращает E_FILE_FORMAT_INVALID
936     Записывает в m_pInfo значение new (std::nothrow) SegmentInfo(this, pos, size, element_start, element_size)
939     Если (m_pInfo == NULL)
940       Возвращает -1
942     Объявляет — const long status = m_pInfo->Parse();
944     Если (status)
945       Возвращает status
946   Иначе
946     Если (id == mkvmuxer::kMkvTracks)
947       Если (m_pTracks)
948         Возвращает E_FILE_FORMAT_INVALID
950       Записывает в m_pTracks значение new (std::nothrow) Tracks(this, pos, size, element_start, element_size)
953       Если (m_pTracks == NULL)
954         Возвращает -1
956       Объявляет — const long status = m_pTracks->Parse();
958       Если (status)
959         Возвращает status
960     Иначе
960       Если (id == mkvmuxer::kMkvCues)
961         Если (m_pCues == NULL)
962           Записывает в m_pCues значение new (std::nothrow) Cues(this, pos, size, element_start, element_size)
965           Если (m_pCues == NULL)
966             Возвращает -1
968       Иначе
968         Если (id == mkvmuxer::kMkvSeekHead)
969           Если (m_pSeekHead == NULL)
970             Записывает в m_pSeekHead значение new (std::nothrow) SeekHead(this, pos, size, element_start, element_size)
973             Если (m_pSeekHead == NULL)
974               Возвращает -1
976             Объявляет — const long status = m_pSeekHead->Parse();
978             Если (status)
979               Возвращает status
981         Иначе
981           Если (id == mkvmuxer::kMkvChapters)
982             Если (m_pChapters == NULL)
983               Записывает в m_pChapters значение new (std::nothrow) Chapters(this, pos, size, element_start, element_size)
986               Если (m_pChapters == NULL)
987                 Возвращает -1
989               Объявляет — const long status = m_pChapters->Parse();
991               Если (status)
992                 Возвращает status
994           Иначе
994             Если (id == mkvmuxer::kMkvTags)
995               Если (m_pTags == NULL)
996                 Записывает в m_pTags значение new (std::nothrow) Tags(this, pos, size, element_start, element_size)
999                 Если (m_pTags == NULL)
1000                   Возвращает -1
1002                 Объявляет — const long status = m_pTags->Parse();
1004                 Если (status)
1005                   Возвращает status
1009   Записывает в m_pos значение pos + size
1012 Если (segment_stop >= 0 && m_pos > segment_stop)
1013   Возвращает E_FILE_FORMAT_INVALID
1015 Если (m_pInfo == NULL)
1016   Возвращает E_FILE_FORMAT_INVALID
1018 Если (m_pTracks == NULL)
1019   Возвращает E_FILE_FORMAT_INVALID
1021 Возвращает 0
```

<a id="sym-473200"></a>

## mkvparser::Segment::LoadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1024 · function

```
long mkvparser::Segment::LoadCluster(long long & pos,long & len)
```

AST · строки 1024–1031

```
1025 Цикл — for (;;)
1026   Объявляет — const long result = DoLoadCluster(pos, len);
1028   Если (result <= 1)
1029     Возвращает result
```

<a id="sym-473201"></a>

## mkvparser::Segment::DoLoadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1033 · function

```
long mkvparser::Segment::DoLoadCluster(long long & pos,long & len)
```

AST · строки 1033–1307

```
1034 Если (m_pos < 0)
1035   Возвращает DoLoadClusterUnknownSize(pos, len)
1037 Объявляет — long long total, avail;
1039 Объявляет — long status = m_pReader->Length(&total, &avail);
1041 Если (status < 0)
1042   Возвращает status
1044 Если (total >= 0 && avail > total)
1045   Возвращает E_FILE_FORMAT_INVALID
1047 Объявляет — const long long segment_stop = (m_size < 0) ? -1 : m_start + m_size;
1049 Объявляет — long long cluster_off = -1;
1050 Объявляет — long long cluster_size = -1;
1052 Цикл — for (;;)
1053   Если ((total >= 0) && (m_pos >= total))
1054     Возвращает 1
1056   Если ((segment_stop >= 0) && (m_pos >= segment_stop))
1057     Возвращает 1
1059   Записывает в pos значение m_pos
1063   Если ((pos + 1) > avail)
1064     Записывает в len значение 1
1065     Возвращает E_BUFFER_NOT_FULL
1068   Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
1070   Если (result < 0)
1071     Возвращает static_cast<long>(result)
1073   Если (result > 0)
1074     Возвращает E_BUFFER_NOT_FULL
1076   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
1077     Возвращает E_FILE_FORMAT_INVALID
1079   Если ((pos + len) > avail)
1080     Возвращает E_BUFFER_NOT_FULL
1082   Объявляет — const long long idpos = pos;
1083   Объявляет — const long long id = ReadID(m_pReader, idpos, len);
1085   Если (id < 0)
1086     Возвращает E_FILE_FORMAT_INVALID
1088   Обновляет pos операцией += с len
1092   Если ((pos + 1) > avail)
1093     Записывает в len значение 1
1094     Возвращает E_BUFFER_NOT_FULL
1097   Записывает в result значение GetUIntLength(m_pReader, pos, len)
1099   Если (result < 0)
1100     Возвращает static_cast<long>(result)
1102   Если (result > 0)
1103     Возвращает E_BUFFER_NOT_FULL
1105   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
1106     Возвращает E_FILE_FORMAT_INVALID
1108   Если ((pos + len) > avail)
1109     Возвращает E_BUFFER_NOT_FULL
1111   Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
1113   Если (size < 0)
1114     Возвращает static_cast<long>(size)
1116   Обновляет pos операцией += с len
1120   Если (size == 0)
1122     Записывает в m_pos значение pos
1123     Переходит к следующей итерации — continue;
1126   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
1128   Если ((segment_stop >= 0) && (size != unknown_size) && ((pos + size) > segment_stop))
1130     Возвращает E_FILE_FORMAT_INVALID
1133   Если (id == mkvmuxer::kMkvCues)
1134     Если (size == unknown_size)
1136       Возвращает E_FILE_FORMAT_INVALID
1139     Если (m_pCues == NULL)
1140       Объявляет — const long long element_size = (pos - idpos) + size;
1142       Записывает в m_pCues значение new (std::nothrow) Cues(this, pos, size, idpos, element_size)
1143       Если (m_pCues == NULL)
1144         Возвращает -1
1147     Записывает в m_pos значение pos + size
1148     Переходит к следующей итерации — continue;
1151   Если (id != mkvmuxer::kMkvCluster)
1155     Если (size == unknown_size)
1156       Возвращает E_FILE_FORMAT_INVALID
1158     Записывает в m_pos значение pos + size
1159     Переходит к следующей итерации — continue;
1164   Записывает в cluster_off значение idpos - m_start
1166   Если (size != unknown_size)
1167     Записывает в cluster_size значение size
1169   Выходит из ближайшего цикла или switch — break;
1172 Если (cluster_off < 0)
1174   Возвращает E_FILE_FORMAT_INVALID
1177 Объявляет — long long pos_;
1178 Объявляет — long len_;
1180 Записывает в status значение Cluster::HasBlockEntries(this, cluster_off, pos_, len_)
1182 Если (status < 0)
1183   Записывает в pos значение pos_
1184   Записывает в len значение len_
1186   Возвращает status
1218 Объявляет — const long idx = m_clusterCount;
1220 Если (m_clusterPreloadCount > 0)
1221   Если (idx >= m_clusterSize)
1222     Возвращает E_FILE_FORMAT_INVALID
1224   Объявляет — Cluster* const pCluster = m_clusters[idx];
1225   Если (pCluster == NULL || pCluster->m_index >= 0)
1226     Возвращает E_FILE_FORMAT_INVALID
1228   Объявляет — const long long off = pCluster->GetPosition();
1229   Если (off < 0)
1230     Возвращает E_FILE_FORMAT_INVALID
1232   Если (off == cluster_off)
1233     Если (status == 0)
1234       Возвращает E_FILE_FORMAT_INVALID
1236     Если (cluster_size >= 0)
1237       Обновляет pos операцией += с cluster_size
1238     Иначе
1239       Объявляет — const long long element_size = pCluster->GetElementSize();
1241       Если (element_size <= 0)
1242         Возвращает E_FILE_FORMAT_INVALID
1244       Записывает в pos значение pCluster->m_element_start + element_size
1247     Записывает в pCluster->m_index значение idx
1248     Операция — ++m_clusterCount
1249     Операция — --m_clusterPreloadCount
1251     Записывает в m_pos значение pos
1252     Если (segment_stop >= 0 && m_pos > segment_stop)
1253       Возвращает E_FILE_FORMAT_INVALID
1255     Возвращает 0
1259 Если (status == 0)
1260   Если (cluster_size >= 0)
1261     Обновляет pos операцией += с cluster_size
1263   Если ((total >= 0) && (pos >= total))
1264     Записывает в m_pos значение total
1265     Возвращает 1
1268   Если ((segment_stop >= 0) && (pos >= segment_stop))
1269     Записывает в m_pos значение segment_stop
1270     Возвращает 1
1273   Записывает в m_pos значение pos
1274   Возвращает 2
1279 Объявляет — Cluster* const pCluster = Cluster::Create(this, idx, cluster_off);
1280 Если (pCluster == NULL)
1281   Возвращает -1
1283 Если (!AppendCluster(pCluster))
1284   Операция — delete pCluster
1285   Возвращает -1
1288 Если (cluster_size >= 0)
1289   Обновляет pos операцией += с cluster_size
1291   Записывает в m_pos значение pos
1293   Если (segment_stop > 0 && m_pos > segment_stop)
1294     Возвращает E_FILE_FORMAT_INVALID
1296   Возвращает 0
1299 Записывает в m_pUnknownSize значение pCluster
1300 Записывает в m_pos значение -pos
1302 Возвращает 0
```

<a id="sym-473202"></a>

## mkvparser::Segment::DoLoadClusterUnknownSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1309 · function

```
long mkvparser::Segment::DoLoadClusterUnknownSize(long long & pos,long & len)
```

AST · строки 1309–1333

```
1310 Если (m_pos >= 0 || m_pUnknownSize == NULL)
1311   Возвращает E_PARSE_FAILED
1313 Объявляет — const long status = m_pUnknownSize->Parse(pos, len);
1315 Если (status < 0)
1316   Возвращает status
1318 Если (status == 0)
1319   Возвращает 2
1321 Объявляет — const long long start = m_pUnknownSize->m_element_start;
1322 Объявляет — const long long size = m_pUnknownSize->GetElementSize();
1324 Если (size < 0)
1325   Возвращает E_FILE_FORMAT_INVALID
1327 Записывает в pos значение start + size
1328 Записывает в m_pos значение pos
1330 Записывает в m_pUnknownSize значение 0
1332 Возвращает 2
```

<a id="sym-473203"></a>

## mkvparser::Segment::AppendCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1335 · function

```
bool mkvparser::Segment::AppendCluster(Cluster * pCluster)
```

AST с фрагментами · строки 1335–1392

```
1336 Если (pCluster == NULL || pCluster->m_index < 0)
1337   Возвращает false
1339 Объявляет — const long count = m_clusterCount + m_clusterPreloadCount;
1341 Объявляет — long& size = m_clusterSize;
1342 Объявляет — const long idx = pCluster->m_index;
1344 Если (size < count || idx != m_clusterCount)
1345   Возвращает false
1347 Если (count >= size)
1348   Объявляет — const long n = (size <= 0) ? 2048 : 2 * size;
1350   Объявляет — Cluster** const qq = new (std::nothrow) Cluster*[n];
1351   Если (qq == NULL)
1352     Возвращает false
1354   Объявляет — Cluster** q = qq;
1355   Объявляет — Cluster** p = m_clusters;
1356   Объявляет — Cluster** const pp = p + count;
1358   Цикл с условием — while (p != pp)
1359     Записывает в *q++ значение *p++
1361   Операция — delete[] m_clusters
1363   Записывает в m_clusters значение qq
1364   Записывает в size значение n
1367 Если (m_clusterPreloadCount > 0)
1368   Объявляет — Cluster** const p = m_clusters + m_clusterCount;
1369   Если (*p == NULL || (*p)->m_index >= 0)
1370     Возвращает false
1372   Объявляет — Cluster** q = p + m_clusterPreloadCount;
1373   Если (q >= (m_clusters + size))
1374     Возвращает false
1376   Цикл — for (;;)
1377     Объявляет — Cluster** const qq = q - 1;
1378     Если ((*qq)->m_index >= 0)
1379       Возвращает false
1381     Записывает в *q значение *qq
1382     Записывает в q значение qq
1384     Если (q == p)
1385       Выходит из ближайшего цикла или switch — break;
1389 Записывает в m_clusters[idx] значение pCluster
1390 Операция — ++m_clusterCount
1391 Возвращает true
```

<a id="sym-473204"></a>

## mkvparser::Segment::PreloadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1394 · function

```
bool mkvparser::Segment::PreloadCluster(Cluster * pCluster,ptrdiff_t idx)
```

AST с фрагментами · строки 1394–1446

```
1395 Если (pCluster == NULL || pCluster->m_index >= 0 || idx < m_clusterCount)
1396   Возвращает false
1398 Объявляет — const long count = m_clusterCount + m_clusterPreloadCount;
1400 Объявляет — long& size = m_clusterSize;
1401 Если (size < count)
1402   Возвращает false
1404 Если (count >= size)
1405   Объявляет — const long n = (size <= 0) ? 2048 : 2 * size;
1407   Объявляет — Cluster** const qq = new (std::nothrow) Cluster*[n];
1408   Если (qq == NULL)
1409     Возвращает false
1410   Объявляет — Cluster** q = qq;
1412   Объявляет — Cluster** p = m_clusters;
1413   Объявляет — Cluster** const pp = p + count;
1415   Цикл с условием — while (p != pp)
1416     Записывает в *q++ значение *p++
1418   Операция — delete[] m_clusters
1420   Записывает в m_clusters значение qq
1421   Записывает в size значение n
1424 Если (m_clusters == NULL)
1425   Возвращает false
1427 Объявляет — Cluster** const p = m_clusters + idx;
1429 Объявляет — Cluster** q = m_clusters + count;
1430 Если (q < p || q >= (m_clusters + size))
1431   Возвращает false
1433 Цикл с условием — while (q > p)
1434   Объявляет — Cluster** const qq = q - 1;
1436   Если ((*qq)->m_index >= 0)
1437     Возвращает false
1439   Записывает в *q значение *qq
1440   Записывает в q значение qq
1443 Записывает в m_clusters[idx] значение pCluster
1444 Операция — ++m_clusterPreloadCount
1445 Возвращает true
```

<a id="sym-473205"></a>

## mkvparser::Segment::Load

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1448 · function

```
long mkvparser::Segment::Load()
```

AST · строки 1448–1476

```
1449 Если (m_clusters != NULL || m_clusterSize != 0 || m_clusterCount != 0)
1450   Возвращает E_PARSE_FAILED
1456 Объявляет — const long long header_status = ParseHeaders();
1458 Если (header_status < 0)
1459   Возвращает static_cast<long>(header_status)
1461 Если (header_status > 0)
1462   Возвращает E_BUFFER_NOT_FULL
1464 Если (m_pInfo == NULL || m_pTracks == NULL)
1465   Возвращает E_FILE_FORMAT_INVALID
1467 Цикл — for (;;)
1468   Объявляет — const int status = LoadCluster();
1470   Если (status < 0)
1471     Возвращает status
1473   Если (status >= 1)
1474     Возвращает 0
```

<a id="sym-473206"></a>

## mkvparser::SeekHead::SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1478 · function

```
mkvparser::SeekHead::SeekHead(Segment * pSegment,long long start,long long size_,long long element_start,long long element_size)
```

AST · строки 1478–1488

```
1480 Инициализирует — : m_pSegment(pSegment), m_start(start), m_size(size_), m_element_start(element_start), m_element_size(element_size), m_entries(0), m_entry_count(0), m_void_elements(0), m_void_element_count(0)
1488 Пустое тело функции.
```

<a id="sym-473207"></a>

## mkvparser::SeekHead::~SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1490 · function

```
mkvparser::SeekHead::~SeekHead()
```

AST · строки 1490–1493

```
1491 Операция — delete[] m_entries
1492 Операция — delete[] m_void_elements
```

<a id="sym-473208"></a>

## mkvparser::SeekHead::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1495 · function

```
long mkvparser::SeekHead::Parse()
```

AST · строки 1495–1590

```
1496 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
1498 Объявляет — long long pos = m_start;
1499 Объявляет — const long long stop = m_start + m_size;
1503 Объявляет — int entry_count = 0;
1504 Объявляет — int void_element_count = 0;
1506 Цикл с условием — while (pos < stop)
1507   Объявляет — long long id, size;
1509   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
1511   Если (status < 0)
1512     Возвращает status
1514   Если (id == mkvmuxer::kMkvSeek)
1515     Операция — ++entry_count
1516   Иначе
1516     Если (id == mkvmuxer::kMkvVoid)
1517       Операция — ++void_element_count
1519   Обновляет pos операцией += с size
1521   Если (pos > stop)
1522     Возвращает E_FILE_FORMAT_INVALID
1525 Если (pos != stop)
1526   Возвращает E_FILE_FORMAT_INVALID
1528 Записывает в m_entries значение new (std::nothrow) Entry[entry_count]
1530 Если (m_entries == NULL)
1531   Возвращает -1
1533 Записывает в m_void_elements значение new (std::nothrow) VoidElement[void_element_count]
1535 Если (m_void_elements == NULL)
1536   Возвращает -1
1540 Объявляет — Entry* pEntry = m_entries;
1541 Объявляет — VoidElement* pVoidElement = m_void_elements;
1543 Записывает в pos значение m_start
1545 Цикл с условием — while (pos < stop)
1546   Объявляет — const long long idpos = pos;
1548   Объявляет — long long id, size;
1550   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
1552   Если (status < 0)
1553     Возвращает status
1555   Если (id == mkvmuxer::kMkvSeek)
1556     Если (ParseEntry(pReader, pos, size, pEntry))
1557       Объявляет — Entry& e = *pEntry++;
1559       Записывает в e.element_start значение idpos
1560       Записывает в e.element_size значение (pos + size) - idpos
1562   Иначе
1562     Если (id == mkvmuxer::kMkvVoid)
1563       Объявляет — VoidElement& e = *pVoidElement++;
1565       Записывает в e.element_start значение idpos
1566       Записывает в e.element_size значение (pos + size) - idpos
1569   Обновляет pos операцией += с size
1570   Если (pos > stop)
1571     Возвращает E_FILE_FORMAT_INVALID
1574 Если (pos != stop)
1575   Возвращает E_FILE_FORMAT_INVALID
1577 Объявляет — ptrdiff_t count_ = ptrdiff_t(pEntry - m_entries);
1578 Вызывает assert(count_ >= 0)
1579 Вызывает assert(count_ <= entry_count)
1581 Записывает в m_entry_count значение static_cast<int>(count_)
1583 Записывает в count_ значение ptrdiff_t(pVoidElement - m_void_elements)
1584 Вызывает assert(count_ >= 0)
1585 Вызывает assert(count_ <= void_element_count)
1587 Записывает в m_void_element_count значение static_cast<int>(count_)
1589 Возвращает 0
```

<a id="sym-473209"></a>

## mkvparser::SeekHead::GetCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1592 · function

```
int mkvparser::SeekHead::GetCount() const
```

AST · строки 1592–1592

```
1592 Возвращает m_entry_count
```

<a id="sym-473210"></a>

## mkvparser::SeekHead::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1594 · function

```
const SeekHead::Entry * mkvparser::SeekHead::GetEntry(int idx) const
```

AST · строки 1594–1602

```
1595 Если (idx < 0)
1596   Возвращает 0
1598 Если (idx >= m_entry_count)
1599   Возвращает 0
1601 Возвращает m_entries + idx
```

<a id="sym-473211"></a>

## mkvparser::SeekHead::GetVoidElementCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1604 · function

```
int mkvparser::SeekHead::GetVoidElementCount() const
```

AST · строки 1604–1604

```
1604 Возвращает m_void_element_count
```

<a id="sym-473212"></a>

## mkvparser::SeekHead::GetVoidElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1606 · function

```
const SeekHead::VoidElement * mkvparser::SeekHead::GetVoidElement(int idx) const
```

AST · строки 1606–1614

```
1607 Если (idx < 0)
1608   Возвращает 0
1610 Если (idx >= m_void_element_count)
1611   Возвращает 0
1613 Возвращает m_void_elements + idx
```

<a id="sym-473213"></a>

## mkvparser::Segment::ParseCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1616 · function

```
long mkvparser::Segment::ParseCues(long long off,long long & pos,long & len)
```

AST · строки 1616–1730

```
1617 Если (m_pCues)
1618   Возвращает 0
1620 Если (off < 0)
1621   Возвращает -1
1623 Объявляет — long long total, avail;
1625 Объявляет — const int status = m_pReader->Length(&total, &avail);
1627 Если (status < 0)
1628   Возвращает status
1630 Вызывает assert((total < 0) || (avail <= total))
1632 Записывает в pos значение m_start + off
1634 Если ((total < 0) || (pos >= total))
1635   Возвращает 1
1637 Объявляет — const long long element_start = pos;
1638 Объявляет — const long long segment_stop = (m_size < 0) ? -1 : m_start + m_size;
1640 Если ((pos + 1) > avail)
1641   Записывает в len значение 1
1642   Возвращает E_BUFFER_NOT_FULL
1645 Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
1647 Если (result < 0)
1648   Возвращает static_cast<long>(result)
1650 Если (result > 0)
1652   Записывает в len значение 1
1653   Возвращает E_BUFFER_NOT_FULL
1656 Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
1657   Возвращает E_FILE_FORMAT_INVALID
1659 Если ((pos + len) > avail)
1660   Возвращает E_BUFFER_NOT_FULL
1662 Объявляет — const long long idpos = pos;
1664 Объявляет — const long long id = ReadID(m_pReader, idpos, len);
1666 Если (id != mkvmuxer::kMkvCues)
1667   Возвращает E_FILE_FORMAT_INVALID
1669 Обновляет pos операцией += с len
1670 Вызывает assert((segment_stop < 0) || (pos <= segment_stop))
1674 Если ((pos + 1) > avail)
1675   Записывает в len значение 1
1676   Возвращает E_BUFFER_NOT_FULL
1679 Записывает в result значение GetUIntLength(m_pReader, pos, len)
1681 Если (result < 0)
1682   Возвращает static_cast<long>(result)
1684 Если (result > 0)
1686   Записывает в len значение 1
1687   Возвращает E_BUFFER_NOT_FULL
1690 Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
1691   Возвращает E_FILE_FORMAT_INVALID
1693 Если ((pos + len) > avail)
1694   Возвращает E_BUFFER_NOT_FULL
1696 Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
1698 Если (size < 0)
1699   Возвращает static_cast<long>(size)
1701 Если (size == 0)
1702   Возвращает 1
1704 Обновляет pos операцией += с len
1705 Вызывает assert((segment_stop < 0) || (pos <= segment_stop))
1709 Объявляет — const long long element_stop = pos + size;
1711 Если ((segment_stop >= 0) && (element_stop > segment_stop))
1712   Возвращает E_FILE_FORMAT_INVALID
1714 Если ((total >= 0) && (element_stop > total))
1715   Возвращает 1
1717 Записывает в len значение static_cast<long>(size)
1719 Если (element_stop > avail)
1720   Возвращает E_BUFFER_NOT_FULL
1722 Объявляет — const long long element_size = element_stop - element_start;
1724 Записывает в m_pCues значение new (std::nothrow) Cues(this, pos, size, element_start, element_size)
1726 Если (m_pCues == NULL)
1727   Возвращает -1
1729 Возвращает 0
```

<a id="sym-473214"></a>

## mkvparser::SeekHead::ParseEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1732 · function

```
bool mkvparser::SeekHead::ParseEntry(IMkvReader * pReader,long long start,long long size_,Entry * pEntry)
```

AST · строки 1732–1824

```
1734 Если (size_ <= 0)
1735   Возвращает false
1737 Объявляет — long long pos = start;
1738 Объявляет — const long long stop = start + size_;
1740 Объявляет — long len;
1744 Объявляет — const long long seekIdId = ReadID(pReader, pos, len);
1745 Если (seekIdId < 0)
1746   Возвращает false
1748 Если (seekIdId != mkvmuxer::kMkvSeekID)
1749   Возвращает false
1751 Если ((pos + len) > stop)
1752   Возвращает false
1754 Обновляет pos операцией += с len
1756 Объявляет — const long long seekIdSize = ReadUInt(pReader, pos, len);
1758 Если (seekIdSize <= 0)
1759   Возвращает false
1761 Если ((pos + len) > stop)
1762   Возвращает false
1764 Обновляет pos операцией += с len
1766 Если ((pos + seekIdSize) > stop)
1767   Возвращает false
1780 Записывает в pEntry->id значение ReadUInt(pReader, pos, len)
1782 Если (pEntry->id <= 0)
1783   Возвращает false
1785 Если (len != seekIdSize)
1786   Возвращает false
1788 Обновляет pos операцией += с seekIdSize
1790 Объявляет — const long long seekPosId = ReadID(pReader, pos, len);
1792 Если (seekPosId != mkvmuxer::kMkvSeekPosition)
1793   Возвращает false
1795 Если ((pos + len) > stop)
1796   Возвращает false
1798 Обновляет pos операцией += с len
1800 Объявляет — const long long seekPosSize = ReadUInt(pReader, pos, len);
1802 Если (seekPosSize <= 0)
1803   Возвращает false
1805 Если ((pos + len) > stop)
1806   Возвращает false
1808 Обновляет pos операцией += с len
1810 Если ((pos + seekPosSize) > stop)
1811   Возвращает false
1813 Записывает в pEntry->pos значение UnserializeUInt(pReader, pos, seekPosSize)
1815 Если (pEntry->pos < 0)
1816   Возвращает false
1818 Обновляет pos операцией += с seekPosSize
1820 Если (pos != stop)
1821   Возвращает false
1823 Возвращает true
```

<a id="sym-473215"></a>

## mkvparser::Cues::Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1826 · function

```
mkvparser::Cues::Cues(Segment * pSegment,long long start_,long long size_,long long element_start,long long element_size)
```

AST · строки 1826–1836

```
1828 Инициализирует — : m_pSegment(pSegment), m_start(start_), m_size(size_), m_element_start(element_start), m_element_size(element_size), m_cue_points(NULL), m_count(0), m_preload_count(0), m_pos(start_)
1836 Пустое тело функции.
```

<a id="sym-473216"></a>

## mkvparser::Cues::~Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1838 · function

```
mkvparser::Cues::~Cues()
```

AST · строки 1838–1852

```
1839 Объявляет — const long n = m_count + m_preload_count;
1841 Объявляет — CuePoint** p = m_cue_points;
1842 Объявляет — CuePoint** const q = p + n;
1844 Цикл с условием — while (p != q)
1845   Объявляет — CuePoint* const pCP = *p++;
1846   Вызывает assert(pCP)
1848   Операция — delete pCP
1851 Операция — delete[] m_cue_points
```

<a id="sym-473217"></a>

## mkvparser::Cues::GetCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1854 · function

```
long mkvparser::Cues::GetCount() const
```

AST · строки 1854–1859

```
1855 Если (m_cue_points == NULL)
1856   Возвращает -1
1858 Возвращает m_count
```

<a id="sym-473218"></a>

## mkvparser::Cues::DoneParsing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1861 · function

```
bool mkvparser::Cues::DoneParsing() const
```

AST · строки 1861–1864

```
1862 Объявляет — const long long stop = m_start + m_size;
1863 Возвращает (m_pos >= stop)
```

<a id="sym-473219"></a>

## mkvparser::Cues::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1866 · function

```
bool mkvparser::Cues::Init() const
```

AST · строки 1866–1910

```
1867 Если (m_cue_points)
1868   Возвращает true
1870 Если (m_count != 0 || m_preload_count != 0)
1871   Возвращает false
1873 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
1875 Объявляет — const long long stop = m_start + m_size;
1876 Объявляет — long long pos = m_start;
1878 Объявляет — long cue_points_size = 0;
1880 Цикл с условием — while (pos < stop)
1881   Объявляет — const long long idpos = pos;
1883   Объявляет — long len;
1885   Объявляет — const long long id = ReadID(pReader, pos, len);
1886   Если (id < 0 || (pos + len) > stop)
1887     Возвращает false
1890   Обновляет pos операцией += с len
1892   Объявляет — const long long size = ReadUInt(pReader, pos, len);
1893   Если (size < 0 || (pos + len > stop))
1894     Возвращает false
1897   Обновляет pos операцией += с len
1898   Если (pos + size > stop)
1899     Возвращает false
1902   Если (id == mkvmuxer::kMkvCuePoint)
1903     Если (!PreloadCuePoint(cue_points_size, idpos))
1904       Возвращает false
1907   Обновляет pos операцией += с size
1909 Возвращает true
```

<a id="sym-473220"></a>

## mkvparser::Cues::PreloadCuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1912 · function

```
bool mkvparser::Cues::PreloadCuePoint(long & cue_points_size,long long pos) const
```

AST с фрагментами · строки 1912–1943

```
1913 Если (m_count != 0)
1914   Возвращает false
1916 Если (m_preload_count >= cue_points_size)
1917   Объявляет — const long n = (cue_points_size <= 0) ? 2048 : 2 * cue_points_size;
1919   Объявляет — CuePoint** const qq = new (std::nothrow) CuePoint*[n];
1920   Если (qq == NULL)
1921     Возвращает false
1923   Объявляет — CuePoint** q = qq;
1925   Объявляет — CuePoint** p = m_cue_points;
1926   Объявляет — CuePoint** const pp = p + m_preload_count;
1928   Цикл с условием — while (p != pp)
1929     Записывает в *q++ значение *p++
1931   Операция — delete[] m_cue_points
1933   Записывает в m_cue_points значение qq
1934   Записывает в cue_points_size значение n
1937 Объявляет — CuePoint* const pCP = new (std::nothrow) CuePoint(m_preload_count, pos);
1938 Если (pCP == NULL)
1939   Возвращает false
1941 Записывает в m_cue_points[m_preload_count++] значение pCP
1942 Возвращает true
```

<a id="sym-473221"></a>

## mkvparser::Cues::LoadCuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 1945 · function

```
bool mkvparser::Cues::LoadCuePoint() const
```

AST · строки 1945–2007

```
1946 Объявляет — const long long stop = m_start + m_size;
1948 Если (m_pos >= stop)
1949   Возвращает false
1951 Если (!Init())
1952   Записывает в m_pos значение stop
1953   Возвращает false
1956 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
1958 Цикл с условием — while (m_pos < stop)
1959   Объявляет — const long long idpos = m_pos;
1961   Объявляет — long len;
1963   Объявляет — const long long id = ReadID(pReader, m_pos, len);
1964   Если (id < 0 || (m_pos + len) > stop)
1965     Возвращает false
1967   Обновляет m_pos операцией += с len
1969   Объявляет — const long long size = ReadUInt(pReader, m_pos, len);
1970   Если (size < 0 || (m_pos + len) > stop)
1971     Возвращает false
1973   Обновляет m_pos операцией += с len
1974   Если ((m_pos + size) > stop)
1975     Возвращает false
1977   Если (id != mkvmuxer::kMkvCuePoint)
1978     Обновляет m_pos операцией += с size
1979     Если (m_pos > stop)
1980       Возвращает false
1982     Переходит к следующей итерации — continue;
1985   Если (m_preload_count < 1)
1986     Возвращает false
1988   Объявляет — CuePoint* const pCP = m_cue_points[m_count];
1989   Если (!pCP || (pCP->GetTimeCode() < 0 && (-pCP->GetTimeCode() != idpos)))
1990     Возвращает false
1992   Если (!pCP->Load(pReader))
1993     Записывает в m_pos значение stop
1994     Возвращает false
1996   Операция — ++m_count
1997   Операция — --m_preload_count
1999   Обновляет m_pos операцией += с size
2000   Если (m_pos > stop)
2001     Возвращает false
2003   Возвращает true
2006 Возвращает false
```

<a id="sym-473222"></a>

## mkvparser::Cues::Find

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2009 · function

```
bool mkvparser::Cues::Find(long long time_ns,const Track * pTrack,const CuePoint * & pCP,const CuePoint::TrackPosition * & pTP) const
```

AST · строки 2009–2072

```
2011 Если (time_ns < 0 || pTrack == NULL || m_cue_points == NULL || m_count == 0)
2012   Возвращает false
2014 Объявляет — CuePoint** const ii = m_cue_points;
2015 Объявляет — CuePoint** i = ii;
2017 Объявляет — CuePoint** const jj = ii + m_count;
2018 Объявляет — CuePoint** j = jj;
2020 Записывает в pCP значение *i
2021 Если (pCP == NULL)
2022   Возвращает false
2024 Если (time_ns <= pCP->GetTime(m_pSegment))
2025   Записывает в pTP значение pCP->Find(pTrack)
2026   Возвращает (pTP != NULL)
2029 Цикл с условием — while (i < j)
2035   Объявляет — CuePoint** const k = i + (j - i) / 2;
2036   Если (k >= jj)
2037     Возвращает false
2039   Объявляет — CuePoint* const pCP = *k;
2040   Если (pCP == NULL)
2041     Возвращает false
2043   Объявляет — const long long t = pCP->GetTime(m_pSegment);
2045   Если (t <= time_ns)
2046     Записывает в i значение k + 1
2047   Иначе
2048     Записывает в j значение k
2050   Если (i > j)
2051     Возвращает false
2054 Если (i != j || i > jj || i <= ii)
2055   Возвращает false
2057 Записывает в pCP значение *--i
2059 Если (pCP == NULL || pCP->GetTime(m_pSegment) > time_ns)
2060   Возвращает false
2070 Записывает в pTP значение pCP->Find(pTrack)
2071 Возвращает (pTP != NULL)
```

<a id="sym-473223"></a>

## mkvparser::Cues::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2074 · function

```
const CuePoint * mkvparser::Cues::GetFirst() const
```

AST · строки 2074–2087

```
2075 Если (m_cue_points == NULL || m_count == 0)
2076   Возвращает NULL
2078 Объявляет — CuePoint* const* const pp = m_cue_points;
2079 Если (pp == NULL)
2080   Возвращает NULL
2082 Объявляет — CuePoint* const pCP = pp[0];
2083 Если (pCP == NULL || pCP->GetTimeCode() < 0)
2084   Возвращает NULL
2086 Возвращает pCP
```

<a id="sym-473224"></a>

## mkvparser::Cues::GetLast

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2089 · function

```
const CuePoint * mkvparser::Cues::GetLast() const
```

AST · строки 2089–2104

```
2090 Если (m_cue_points == NULL || m_count <= 0)
2091   Возвращает NULL
2093 Объявляет — const long index = m_count - 1;
2095 Объявляет — CuePoint* const* const pp = m_cue_points;
2096 Если (pp == NULL)
2097   Возвращает NULL
2099 Объявляет — CuePoint* const pCP = pp[index];
2100 Если (pCP == NULL || pCP->GetTimeCode() < 0)
2101   Возвращает NULL
2103 Возвращает pCP
```

<a id="sym-473225"></a>

## mkvparser::Cues::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2106 · function

```
const CuePoint * mkvparser::Cues::GetNext(const CuePoint * pCurr) const
```

AST · строки 2106–2131

```
2107 Если (pCurr == NULL || pCurr->GetTimeCode() < 0 || m_cue_points == NULL || m_count < 1)
2109   Возвращает NULL
2112 Объявляет — long index = pCurr->m_index;
2113 Если (index >= m_count)
2114   Возвращает NULL
2116 Объявляет — CuePoint* const* const pp = m_cue_points;
2117 Если (pp == NULL || pp[index] != pCurr)
2118   Возвращает NULL
2120 Операция — ++index
2122 Если (index >= m_count)
2123   Возвращает NULL
2125 Объявляет — CuePoint* const pNext = pp[index];
2127 Если (pNext == NULL || pNext->GetTimeCode() < 0)
2128   Возвращает NULL
2130 Возвращает pNext
```

<a id="sym-473226"></a>

## mkvparser::Cues::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2133 · function

```
const BlockEntry * mkvparser::Cues::GetBlock(const CuePoint * pCP,const CuePoint::TrackPosition * pTP) const
```

AST · строки 2133–2139

```
2135 Если (pCP == NULL || pTP == NULL)
2136   Возвращает NULL
2138 Возвращает m_pSegment->GetBlock(*pCP, *pTP)
```

<a id="sym-473227"></a>

## mkvparser::Segment::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2141 · function

```
const BlockEntry * mkvparser::Segment::GetBlock(const CuePoint & cp,const CuePoint::TrackPosition & tp)
```

AST · строки 2141–2196

```
2143 Объявляет — Cluster** const ii = m_clusters;
2144 Объявляет — Cluster** i = ii;
2146 Объявляет — const long count = m_clusterCount + m_clusterPreloadCount;
2148 Объявляет — Cluster** const jj = ii + count;
2149 Объявляет — Cluster** j = jj;
2151 Цикл с условием — while (i < j)
2157   Объявляет — Cluster** const k = i + (j - i) / 2;
2158   Вызывает assert(k < jj)
2160   Объявляет — Cluster* const pCluster = *k;
2161   Вызывает assert(pCluster)
2167   Объявляет — const long long pos = pCluster->GetPosition();
2168   Вызывает assert(pos >= 0)
2170   Если (pos < tp.m_pos)
2171     Записывает в i значение k + 1
2172   Иначе
2172     Если (pos > tp.m_pos)
2173       Записывает в j значение k
2174     Иначе
2175       Возвращает pCluster->GetEntry(cp, tp)
2178 Вызывает assert(i == j)
2181 Объявляет — Cluster* const pCluster = Cluster::Create(this, -1, tp.m_pos);
2182 Если (pCluster == NULL)
2183   Возвращает NULL
2185 Объявляет — const ptrdiff_t idx = i - m_clusters;
2187 Если (!PreloadCluster(pCluster, idx))
2188   Операция — delete pCluster
2189   Возвращает NULL
2191 Вызывает assert(m_clusters)
2192 Вызывает assert(m_clusterPreloadCount > 0)
2193 Вызывает assert(m_clusters[idx] == pCluster)
2195 Возвращает pCluster->GetEntry(cp, tp)
```

<a id="sym-473228"></a>

## mkvparser::Segment::FindOrPreloadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2198 · function

```
const Cluster * mkvparser::Segment::FindOrPreloadCluster(long long requested_pos)
```

AST · строки 2198–2255

```
2199 Если (requested_pos < 0)
2200   Возвращает 0
2202 Объявляет — Cluster** const ii = m_clusters;
2203 Объявляет — Cluster** i = ii;
2205 Объявляет — const long count = m_clusterCount + m_clusterPreloadCount;
2207 Объявляет — Cluster** const jj = ii + count;
2208 Объявляет — Cluster** j = jj;
2210 Цикл с условием — while (i < j)
2216   Объявляет — Cluster** const k = i + (j - i) / 2;
2217   Вызывает assert(k < jj)
2219   Объявляет — Cluster* const pCluster = *k;
2220   Вызывает assert(pCluster)
2226   Объявляет — const long long pos = pCluster->GetPosition();
2227   Вызывает assert(pos >= 0)
2229   Если (pos < requested_pos)
2230     Записывает в i значение k + 1
2231   Иначе
2231     Если (pos > requested_pos)
2232       Записывает в j значение k
2233     Иначе
2234       Возвращает pCluster
2237 Вызывает assert(i == j)
2240 Объявляет — Cluster* const pCluster = Cluster::Create(this, -1, requested_pos);
2241 Если (pCluster == NULL)
2242   Возвращает NULL
2244 Объявляет — const ptrdiff_t idx = i - m_clusters;
2246 Если (!PreloadCluster(pCluster, idx))
2247   Операция — delete pCluster
2248   Возвращает NULL
2250 Вызывает assert(m_clusters)
2251 Вызывает assert(m_clusterPreloadCount > 0)
2252 Вызывает assert(m_clusters[idx] == pCluster)
2254 Возвращает pCluster
```

<a id="sym-473229"></a>

## mkvparser::CuePoint::CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2257 · function

```
mkvparser::CuePoint::CuePoint(long idx,long long pos)
```

AST · строки 2257–2265

```
2258 Инициализирует — : m_element_start(0), m_element_size(0), m_index(idx), m_timecode(-1 * pos), m_track_positions(NULL), m_track_positions_count(0)
2264 Вызывает assert(pos > 0)
```

<a id="sym-473230"></a>

## mkvparser::CuePoint::~CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2267 · function

```
mkvparser::CuePoint::~CuePoint()
```

AST · строки 2267–2267

```
2267 Операция — delete[] m_track_positions
```

<a id="sym-473231"></a>

## mkvparser::CuePoint::Load

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2269 · function

```
bool mkvparser::CuePoint::Load(IMkvReader * pReader)
```

AST · строки 2269–2388

```
2273 Если (m_timecode >= 0)
2274   Возвращает true
2276 Вызывает assert(m_track_positions == NULL)
2277 Вызывает assert(m_track_positions_count == 0)
2279 Объявляет — long long pos_ = -m_timecode;
2280 Объявляет — const long long element_start = pos_;
2282 Объявляет — long long stop;
2285 Объявляет — long len;
2287 Объявляет — const long long id = ReadID(pReader, pos_, len);
2288 Если (id != mkvmuxer::kMkvCuePoint)
2289   Возвращает false
2291 Обновляет pos_ операцией += с len
2293 Объявляет — const long long size = ReadUInt(pReader, pos_, len);
2294 Вызывает assert(size >= 0)
2296 Обновляет pos_ операцией += с len
2299 Записывает в stop значение pos_ + size
2302 Объявляет — const long long element_size = stop - element_start;
2304 Объявляет — long long pos = pos_;
2308 Цикл с условием — while (pos < stop)
2309   Объявляет — long len;
2311   Объявляет — const long long id = ReadID(pReader, pos, len);
2312   Если ((id < 0) || (pos + len > stop))
2313     Возвращает false
2316   Обновляет pos операцией += с len
2318   Объявляет — const long long size = ReadUInt(pReader, pos, len);
2319   Если ((size < 0) || (pos + len > stop))
2320     Возвращает false
2323   Обновляет pos операцией += с len
2324   Если ((pos + size) > stop)
2325     Возвращает false
2328   Если (id == mkvmuxer::kMkvCueTime)
2329     Записывает в m_timecode значение UnserializeUInt(pReader, pos, size)
2331   Иначе
2331     Если (id == mkvmuxer::kMkvCueTrackPositions)
2332       Операция — ++m_track_positions_count
2334   Обновляет pos операцией += с size
2337 Если (m_timecode < 0 || m_track_positions_count <= 0)
2338   Возвращает false
2345 Записывает в m_track_positions значение new (std::nothrow) TrackPosition[m_track_positions_count]
2346 Если (m_track_positions == NULL)
2347   Возвращает false
2351 Объявляет — TrackPosition* p = m_track_positions;
2352 Записывает в pos значение pos_
2354 Цикл с условием — while (pos < stop)
2355   Объявляет — long len;
2357   Объявляет — const long long id = ReadID(pReader, pos, len);
2358   Если (id < 0 || (pos + len) > stop)
2359     Возвращает false
2361   Обновляет pos операцией += с len
2363   Объявляет — const long long size = ReadUInt(pReader, pos, len);
2364   Вызывает assert(size >= 0)
2365   Вызывает assert((pos + len) <= stop)
2367   Обновляет pos операцией += с len
2368   Вызывает assert((pos + size) <= stop)
2370   Если (id == mkvmuxer::kMkvCueTrackPositions)
2371     Объявляет — TrackPosition& tp = *p++;
2372     Если (!tp.Parse(pReader, pos, size))
2373       Возвращает false
2377   Обновляет pos операцией += с size
2378   Если (pos > stop)
2379     Возвращает false
2382 Вызывает assert(size_t(p - m_track_positions) == m_track_positions_count)
2384 Записывает в m_element_start значение element_start
2385 Записывает в m_element_size значение element_size
2387 Возвращает true
```

<a id="sym-473232"></a>

## mkvparser::CuePoint::TrackPosition::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2390 · function

```
bool mkvparser::CuePoint::TrackPosition::Parse(IMkvReader * pReader,long long start_,long long size_)
```

Границы Ctags · строки 2390–2434

```
2392 Объявляет — const long long stop = start_ + size_;
2393 Объявляет — long long pos = start_;
2395 Записывает в m_track значение -1
2396 Записывает в m_pos значение -1
2397 Записывает в m_block значение 1
2399 Цикл с условием — while (pos < stop)
2400   Объявляет — long len;
2402   Объявляет — const long long id = ReadID(pReader, pos, len);
2403   Если ((id < 0) || ((pos + len) > stop))
2404     Возвращает false
2407   Обновляет pos операцией += с len
2409   Объявляет — const long long size = ReadUInt(pReader, pos, len);
2410   Если ((size < 0) || ((pos + len) > stop))
2411     Возвращает false
2414   Обновляет pos операцией += с len
2415   Если ((pos + size) > stop)
2416     Возвращает false
2419   Если (id == mkvmuxer::kMkvCueTrack)
2420     Записывает в m_track значение UnserializeUInt(pReader, pos, size)
2421   Иначе
2421     Если (id == mkvmuxer::kMkvCueClusterPosition)
2422       Записывает в m_pos значение UnserializeUInt(pReader, pos, size)
2423     Иначе
2423       Если (id == mkvmuxer::kMkvCueBlockNumber)
2424         Записывает в m_block значение UnserializeUInt(pReader, pos, size)
2426   Обновляет pos операцией += с size
2429 Если ((m_pos < 0) || (m_track <= 0))
2430   Возвращает false
2433 Возвращает true
```

<a id="sym-473233"></a>

## mkvparser::CuePoint::Find

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2436 · function

```
const CuePoint::TrackPosition * mkvparser::CuePoint::Find(const Track * pTrack) const
```

AST · строки 2436–2452

```
2437 Вызывает assert(pTrack)
2439 Объявляет — const long long n = pTrack->GetNumber();
2441 Объявляет — const TrackPosition* i = m_track_positions;
2442 Объявляет — const TrackPosition* const j = i + m_track_positions_count;
2444 Цикл с условием — while (i != j)
2445   Объявляет — const TrackPosition& p = *i++;
2447   Если (p.m_track == n)
2448     Возвращает &p
2451 Возвращает NULL
```

<a id="sym-473234"></a>

## mkvparser::CuePoint::GetTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2454 · function

```
long long mkvparser::CuePoint::GetTimeCode() const
```

AST · строки 2454–2454

```
2454 Возвращает m_timecode
```

<a id="sym-473235"></a>

## mkvparser::CuePoint::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2456 · function

```
long long mkvparser::CuePoint::GetTime(const Segment * pSegment) const
```

AST · строки 2456–2469

```
2457 Вызывает assert(pSegment)
2458 Вызывает assert(m_timecode >= 0)
2460 Объявляет — const SegmentInfo* const pInfo = pSegment->GetInfo();
2461 Вызывает assert(pInfo)
2463 Объявляет — const long long scale = pInfo->GetTimeCodeScale();
2464 Вызывает assert(scale >= 1)
2466 Объявляет — const long long time = scale * m_timecode;
2468 Возвращает time
```

<a id="sym-473236"></a>

## mkvparser::Segment::DoneParsing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2471 · function

```
bool mkvparser::Segment::DoneParsing() const
```

AST · строки 2471–2489

```
2472 Если (m_size < 0)
2473   Объявляет — long long total, avail;
2475   Объявляет — const int status = m_pReader->Length(&total, &avail);
2477   Если (status < 0)
2478     Возвращает true
2480   Если (total < 0)
2481     Возвращает false
2483   Возвращает (m_pos >= total)
2486 Объявляет — const long long stop = m_start + m_size;
2488 Возвращает (m_pos >= stop)
```

<a id="sym-473237"></a>

## mkvparser::Segment::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2491 · function

```
const Cluster * mkvparser::Segment::GetFirst() const
```

AST · строки 2491–2499

```
2492 Если ((m_clusters == NULL) || (m_clusterCount <= 0))
2493   Возвращает &m_eos
2495 Объявляет — Cluster* const pCluster = m_clusters[0];
2496 Вызывает assert(pCluster)
2498 Возвращает pCluster
```

<a id="sym-473238"></a>

## mkvparser::Segment::GetLast

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2501 · function

```
const Cluster * mkvparser::Segment::GetLast() const
```

AST · строки 2501–2511

```
2502 Если ((m_clusters == NULL) || (m_clusterCount <= 0))
2503   Возвращает &m_eos
2505 Объявляет — const long idx = m_clusterCount - 1;
2507 Объявляет — Cluster* const pCluster = m_clusters[idx];
2508 Вызывает assert(pCluster)
2510 Возвращает pCluster
```

<a id="sym-473239"></a>

## mkvparser::Segment::GetCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2513 · function

```
unsigned long mkvparser::Segment::GetCount() const
```

AST · строки 2513–2513

```
2513 Возвращает m_clusterCount
```

<a id="sym-473240"></a>

## mkvparser::Segment::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2515 · function

```
const Cluster * mkvparser::Segment::GetNext(const Cluster * pCurr)
```

AST · строки 2515–2686

```
2516 Вызывает assert(pCurr)
2517 Вызывает assert(pCurr != &m_eos)
2518 Вызывает assert(m_clusters)
2520 Объявляет — long idx = pCurr->m_index;
2522 Если (idx >= 0)
2523   Вызывает assert(m_clusterCount > 0)
2524   Вызывает assert(idx < m_clusterCount)
2525   Вызывает assert(pCurr == m_clusters[idx])
2527   Операция — ++idx
2529   Если (idx >= m_clusterCount)
2530     Возвращает &m_eos
2532   Объявляет — Cluster* const pNext = m_clusters[idx];
2533   Вызывает assert(pNext)
2534   Вызывает assert(pNext->m_index >= 0)
2535   Вызывает assert(pNext->m_index == idx)
2537   Возвращает pNext
2540 Вызывает assert(m_clusterPreloadCount > 0)
2542 Объявляет — long long pos = pCurr->m_element_start;
2544 Вызывает assert(m_size >= 0)
2545 Объявляет — const long long stop = m_start + m_size;
2548 Объявляет — long len;
2550 Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
2551 Вызывает assert(result == 0)
2552 Вызывает assert((pos + len) <= stop)
2553 Если (result != 0)
2554   Возвращает NULL
2556 Объявляет — const long long id = ReadID(m_pReader, pos, len);
2557 Если (id != mkvmuxer::kMkvCluster)
2558   Возвращает NULL
2560 Обновляет pos операцией += с len
2563 Записывает в result значение GetUIntLength(m_pReader, pos, len)
2564 Вызывает assert(result == 0)
2565 Вызывает assert((pos + len) <= stop)
2567 Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
2568 Вызывает assert(size > 0)
2571 Обновляет pos операцией += с len
2572 Вызывает assert((pos + size) <= stop)
2576 Обновляет pos операцией += с size
2579 Объявляет — long long off_next = 0;
2581 Цикл с условием — while (pos < stop)
2582   Объявляет — long len;
2584   Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
2585   Вызывает assert(result == 0)
2586   Вызывает assert((pos + len) <= stop)
2587   Если (result != 0)
2588     Возвращает NULL
2590   Объявляет — const long long idpos = pos;
2592   Объявляет — const long long id = ReadID(m_pReader, idpos, len);
2593   Если (id < 0)
2594     Возвращает NULL
2596   Обновляет pos операцией += с len
2599   Записывает в result значение GetUIntLength(m_pReader, pos, len)
2600   Вызывает assert(result == 0)
2601   Вызывает assert((pos + len) <= stop)
2603   Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
2604   Вызывает assert(size >= 0)
2606   Обновляет pos операцией += с len
2607   Вызывает assert((pos + size) <= stop)
2611   Если (size == 0)
2612     Переходит к следующей итерации — continue;
2614   Если (id == mkvmuxer::kMkvCluster)
2615     Объявляет — const long long off_next_ = idpos - m_start;
2617     Объявляет — long long pos_;
2618     Объявляет — long len_;
2620     Объявляет — const long status = Cluster::HasBlockEntries(this, off_next_, pos_, len_);
2622     Вызывает assert(status >= 0)
2624     Если (status > 0)
2625       Записывает в off_next значение off_next_
2626       Выходит из ближайшего цикла или switch — break;
2630   Обновляет pos операцией += с size
2633 Если (off_next <= 0)
2634   Возвращает 0
2636 Объявляет — Cluster** const ii = m_clusters + m_clusterCount;
2637 Объявляет — Cluster** i = ii;
2639 Объявляет — Cluster** const jj = ii + m_clusterPreloadCount;
2640 Объявляет — Cluster** j = jj;
2642 Цикл с условием — while (i < j)
2648   Объявляет — Cluster** const k = i + (j - i) / 2;
2649   Вызывает assert(k < jj)
2651   Объявляет — Cluster* const pNext = *k;
2652   Вызывает assert(pNext)
2653   Вызывает assert(pNext->m_index < 0)
2659   Записывает в pos значение pNext->GetPosition()
2661   Если (pos < off_next)
2662     Записывает в i значение k + 1
2663   Иначе
2663     Если (pos > off_next)
2664       Записывает в j значение k
2665     Иначе
2666       Возвращает pNext
2669 Вызывает assert(i == j)
2671 Объявляет — Cluster* const pNext = Cluster::Create(this, -1, off_next);
2672 Если (pNext == NULL)
2673   Возвращает NULL
2675 Объявляет — const ptrdiff_t idx_next = i - m_clusters;
2677 Если (!PreloadCluster(pNext, idx_next))
2678   Операция — delete pNext
2679   Возвращает NULL
2681 Вызывает assert(m_clusters)
2682 Вызывает assert(idx_next < m_clusterSize)
2683 Вызывает assert(m_clusters[idx_next] == pNext)
2685 Возвращает pNext
```

<a id="sym-473241"></a>

## mkvparser::Segment::ParseNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2688 · function

```
long mkvparser::Segment::ParseNext(const Cluster * pCurr,const Cluster * & pResult,long long & pos,long & len)
```

AST · строки 2688–2829

```
2690 Вызывает assert(pCurr)
2691 Вызывает assert(!pCurr->EOS())
2692 Вызывает assert(m_clusters)
2694 Записывает в pResult значение 0
2696 Если (pCurr->m_index >= 0)
2697   Вызывает assert(m_clusters[pCurr->m_index] == pCurr)
2699   Объявляет — const long next_idx = pCurr->m_index + 1;
2701   Если (next_idx < m_clusterCount)
2702     Записывает в pResult значение m_clusters[next_idx]
2703     Возвращает 0
2708   Объявляет — const long result = LoadCluster(pos, len);
2710   Если (result < 0)
2711     Возвращает result
2713   Если (result > 0)
2716     Возвращает 1
2719   Записывает в pResult значение GetLast()
2720   Возвращает 0
2723 Вызывает assert(m_pos > 0)
2725 Объявляет — long long total, avail;
2727 Объявляет — long status = m_pReader->Length(&total, &avail);
2729 Если (status < 0)
2730   Возвращает status
2732 Вызывает assert((total < 0) || (avail <= total))
2734 Объявляет — const long long segment_stop = (m_size < 0) ? -1 : m_start + m_size;
2738 Записывает в pos значение pCurr->m_element_start
2740 Если (pCurr->m_element_size >= 0)
2741   Обновляет pos операцией += с pCurr->m_element_size
2742 Иначе
2743   Если ((pos + 1) > avail)
2744     Записывает в len значение 1
2745     Возвращает E_BUFFER_NOT_FULL
2748   Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
2750   Если (result < 0)
2751     Возвращает static_cast<long>(result)
2753   Если (result > 0)
2754     Возвращает E_BUFFER_NOT_FULL
2756   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
2757     Возвращает E_FILE_FORMAT_INVALID
2759   Если ((pos + len) > avail)
2760     Возвращает E_BUFFER_NOT_FULL
2762   Объявляет — const long long id = ReadUInt(m_pReader, pos, len);
2764   Если (id != mkvmuxer::kMkvCluster)
2765     Возвращает -1
2767   Обновляет pos операцией += с len
2771   Если ((pos + 1) > avail)
2772     Записывает в len значение 1
2773     Возвращает E_BUFFER_NOT_FULL
2776   Записывает в result значение GetUIntLength(m_pReader, pos, len)
2778   Если (result < 0)
2779     Возвращает static_cast<long>(result)
2781   Если (result > 0)
2782     Возвращает E_BUFFER_NOT_FULL
2784   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
2785     Возвращает E_FILE_FORMAT_INVALID
2787   Если ((pos + len) > avail)
2788     Возвращает E_BUFFER_NOT_FULL
2790   Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
2792   Если (size < 0)
2793     Возвращает static_cast<long>(size)
2795   Обновляет pos операцией += с len
2797   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
2799   Если (size == unknown_size)
2800     Возвращает E_FILE_FORMAT_INVALID
2804   Если ((segment_stop >= 0) && ((pos + size) > segment_stop))
2805     Возвращает E_FILE_FORMAT_INVALID
2809   Обновляет pos операцией += с size
2810   Если (segment_stop >= 0 && pos > segment_stop)
2811     Возвращает E_FILE_FORMAT_INVALID
2823 Цикл — for (;;)
2824   Объявляет — const long status = DoParseNext(pResult, pos, len);
2826   Если (status <= 1)
2827     Возвращает status
```

<a id="sym-473242"></a>

## mkvparser::Segment::DoParseNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 2831 · function

```
long mkvparser::Segment::DoParseNext(const Cluster * & pResult,long long & pos,long & len)
```

AST · строки 2831–3155

```
2832 Объявляет — long long total, avail;
2834 Объявляет — long status = m_pReader->Length(&total, &avail);
2836 Если (status < 0)
2837   Возвращает status
2839 Вызывает assert((total < 0) || (avail <= total))
2841 Объявляет — const long long segment_stop = (m_size < 0) ? -1 : m_start + m_size;
2847 Объявляет — long long off_next = 0;
2848 Объявляет — long long cluster_size = -1;
2850 Цикл — for (;;)
2851   Если ((total >= 0) && (pos >= total))
2852     Возвращает 1
2854   Если ((segment_stop >= 0) && (pos >= segment_stop))
2855     Возвращает 1
2857   Если ((pos + 1) > avail)
2858     Записывает в len значение 1
2859     Возвращает E_BUFFER_NOT_FULL
2862   Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
2864   Если (result < 0)
2865     Возвращает static_cast<long>(result)
2867   Если (result > 0)
2868     Возвращает E_BUFFER_NOT_FULL
2870   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
2871     Возвращает E_FILE_FORMAT_INVALID
2873   Если ((pos + len) > avail)
2874     Возвращает E_BUFFER_NOT_FULL
2876   Объявляет — const long long idpos = pos;
2877   Объявляет — const long long idoff = pos - m_start;
2879   Объявляет — const long long id = ReadID(m_pReader, idpos, len);
2881   Если (id < 0)
2882     Возвращает static_cast<long>(id)
2884   Если (id == 0)
2885     Возвращает -1
2887   Обновляет pos операцией += с len
2891   Если ((pos + 1) > avail)
2892     Записывает в len значение 1
2893     Возвращает E_BUFFER_NOT_FULL
2896   Записывает в result значение GetUIntLength(m_pReader, pos, len)
2898   Если (result < 0)
2899     Возвращает static_cast<long>(result)
2901   Если (result > 0)
2902     Возвращает E_BUFFER_NOT_FULL
2904   Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
2905     Возвращает E_FILE_FORMAT_INVALID
2907   Если ((pos + len) > avail)
2908     Возвращает E_BUFFER_NOT_FULL
2910   Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
2912   Если (size < 0)
2913     Возвращает static_cast<long>(size)
2915   Обновляет pos операцией += с len
2919   Если (size == 0)
2920     Переходит к следующей итерации — continue;
2922   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
2924   Если ((segment_stop >= 0) && (size != unknown_size) && ((pos + size) > segment_stop))
2926     Возвращает E_FILE_FORMAT_INVALID
2929   Если (id == mkvmuxer::kMkvCues)
2930     Если (size == unknown_size)
2931       Возвращает E_FILE_FORMAT_INVALID
2933     Объявляет — const long long element_stop = pos + size;
2935     Если ((segment_stop >= 0) && (element_stop > segment_stop))
2936       Возвращает E_FILE_FORMAT_INVALID
2938     Объявляет — const long long element_start = idpos;
2939     Объявляет — const long long element_size = element_stop - element_start;
2941     Если (m_pCues == NULL)
2942       Записывает в m_pCues значение new (std::nothrow) Cues(this, pos, size, element_start, element_size)
2944       Если (m_pCues == NULL)
2945         Возвращает false
2948     Обновляет pos операцией += с size
2949     Если (segment_stop >= 0 && pos > segment_stop)
2950       Возвращает E_FILE_FORMAT_INVALID
2952     Переходит к следующей итерации — continue;
2955   Если (id != mkvmuxer::kMkvCluster)
2956     Если (size == unknown_size)
2957       Возвращает E_FILE_FORMAT_INVALID
2959     Обновляет pos операцией += с size
2960     Если (segment_stop >= 0 && pos > segment_stop)
2961       Возвращает E_FILE_FORMAT_INVALID
2963     Переходит к следующей итерации — continue;
2967   Записывает в off_next значение idoff
2969   Если (size != unknown_size)
2970     Записывает в cluster_size значение size
2972   Выходит из ближайшего цикла или switch — break;
2975 Вызывает assert(off_next > 0)
2983 Объявляет — Cluster** const ii = m_clusters + m_clusterCount;
2984 Объявляет — Cluster** i = ii;
2986 Объявляет — Cluster** const jj = ii + m_clusterPreloadCount;
2987 Объявляет — Cluster** j = jj;
2989 Цикл с условием — while (i < j)
2995   Объявляет — Cluster** const k = i + (j - i) / 2;
2996   Вызывает assert(k < jj)
2998   Объявляет — const Cluster* const pNext = *k;
2999   Вызывает assert(pNext)
3000   Вызывает assert(pNext->m_index < 0)
3002   Записывает в pos значение pNext->GetPosition()
3003   Вызывает assert(pos >= 0)
3005   Если (pos < off_next)
3006     Записывает в i значение k + 1
3007   Иначе
3007     Если (pos > off_next)
3008       Записывает в j значение k
3009     Иначе
3010       Записывает в pResult значение pNext
3011       Возвращает 0
3015 Вызывает assert(i == j)
3017 Объявляет — long long pos_;
3018 Объявляет — long len_;
3020 Записывает в status значение Cluster::HasBlockEntries(this, off_next, pos_, len_)
3022 Если (status < 0)
3023   Записывает в pos значение pos_
3024   Записывает в len значение len_
3026   Возвращает status
3029 Если (status > 0)
3030   Объявляет — Cluster* const pNext = Cluster::Create(this, -1, // preloaded off_next);
3033   Если (pNext == NULL)
3034     Возвращает -1
3036   Объявляет — const ptrdiff_t idx_next = i - m_clusters;
3038   Если (!PreloadCluster(pNext, idx_next))
3039     Операция — delete pNext
3040     Возвращает -1
3042   Вызывает assert(m_clusters)
3043   Вызывает assert(idx_next < m_clusterSize)
3044   Вызывает assert(m_clusters[idx_next] == pNext)
3046   Записывает в pResult значение pNext
3047   Возвращает 0
3052 Если (cluster_size < 0)
3053   Объявляет — const long long payload_pos = pos;
3055   Цикл — for (;;)
3056     Если ((total >= 0) && (pos >= total))
3057       Выходит из ближайшего цикла или switch — break;
3059     Если ((segment_stop >= 0) && (pos >= segment_stop))
3060       Выходит из ближайшего цикла или switch — break;
3064     Если ((pos + 1) > avail)
3065       Записывает в len значение 1
3066       Возвращает E_BUFFER_NOT_FULL
3069     Объявляет — long long result = GetUIntLength(m_pReader, pos, len);
3071     Если (result < 0)
3072       Возвращает static_cast<long>(result)
3074     Если (result > 0)
3075       Возвращает E_BUFFER_NOT_FULL
3077     Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
3078       Возвращает E_FILE_FORMAT_INVALID
3080     Если ((pos + len) > avail)
3081       Возвращает E_BUFFER_NOT_FULL
3083     Объявляет — const long long idpos = pos;
3084     Объявляет — const long long id = ReadID(m_pReader, idpos, len);
3086     Если (id < 0)
3087       Возвращает static_cast<long>(id)
3093     Если (id == mkvmuxer::kMkvCluster || id == mkvmuxer::kMkvCues)
3094       Выходит из ближайшего цикла или switch — break;
3096     Обновляет pos операцией += с len
3100     Если ((pos + 1) > avail)
3101       Записывает в len значение 1
3102       Возвращает E_BUFFER_NOT_FULL
3105     Записывает в result значение GetUIntLength(m_pReader, pos, len)
3107     Если (result < 0)
3108       Возвращает static_cast<long>(result)
3110     Если (result > 0)
3111       Возвращает E_BUFFER_NOT_FULL
3113     Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
3114       Возвращает E_FILE_FORMAT_INVALID
3116     Если ((pos + len) > avail)
3117       Возвращает E_BUFFER_NOT_FULL
3119     Объявляет — const long long size = ReadUInt(m_pReader, pos, len);
3121     Если (size < 0)
3122       Возвращает static_cast<long>(size)
3124     Обновляет pos операцией += с len
3128     Если (size == 0)
3129       Переходит к следующей итерации — continue;
3131     Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
3133     Если (size == unknown_size)
3134       Возвращает E_FILE_FORMAT_INVALID
3136     Если ((segment_stop >= 0) && ((pos + size) > segment_stop))
3137       Возвращает E_FILE_FORMAT_INVALID
3139     Обновляет pos операцией += с size
3140     Если (segment_stop >= 0 && pos > segment_stop)
3141       Возвращает E_FILE_FORMAT_INVALID
3144   Записывает в cluster_size значение pos - payload_pos
3145   Вызывает assert(cluster_size >= 0)
3147   Записывает в pos значение payload_pos
3150 Обновляет pos операцией += с cluster_size
3151 Если (segment_stop >= 0 && pos > segment_stop)
3152   Возвращает E_FILE_FORMAT_INVALID
3154 Возвращает 2
```

<a id="sym-473243"></a>

## mkvparser::Segment::FindCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3157 · function

```
const Cluster * mkvparser::Segment::FindCluster(long long time_ns) const
```

AST · строки 3157–3210

```
3158 Если ((m_clusters == NULL) || (m_clusterCount <= 0))
3159   Возвращает &m_eos
3162 Объявляет — Cluster* const pCluster = m_clusters[0];
3163 Вызывает assert(pCluster)
3164 Вызывает assert(pCluster->m_index == 0)
3166 Если (time_ns <= pCluster->GetTime())
3167   Возвращает pCluster
3172 Объявляет — long i = 0;
3173 Объявляет — long j = m_clusterCount;
3175 Цикл с условием — while (i < j)
3181   Объявляет — const long k = i + (j - i) / 2;
3182   Вызывает assert(k < m_clusterCount)
3184   Объявляет — Cluster* const pCluster = m_clusters[k];
3185   Вызывает assert(pCluster)
3186   Вызывает assert(pCluster->m_index == k)
3188   Объявляет — const long long t = pCluster->GetTime();
3190   Если (t <= time_ns)
3191     Записывает в i значение k + 1
3192   Иначе
3193     Записывает в j значение k
3195   Вызывает assert(i <= j)
3198 Вызывает assert(i == j)
3199 Вызывает assert(i > 0)
3200 Вызывает assert(i <= m_clusterCount)
3202 Объявляет — const long k = i - 1;
3204 Объявляет — Cluster* const pCluster = m_clusters[k];
3205 Вызывает assert(pCluster)
3206 Вызывает assert(pCluster->m_index == k)
3207 Вызывает assert(pCluster->GetTime() <= time_ns)
3209 Возвращает pCluster
```

<a id="sym-473244"></a>

## mkvparser::Segment::GetTracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3212 · function

```
const Tracks * mkvparser::Segment::GetTracks() const
```

AST · строки 3212–3212

```
3212 Возвращает m_pTracks
```

<a id="sym-473245"></a>

## mkvparser::Segment::GetInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3213 · function

```
const SegmentInfo * mkvparser::Segment::GetInfo() const
```

AST · строки 3213–3213

```
3213 Возвращает m_pInfo
```

<a id="sym-473246"></a>

## mkvparser::Segment::GetCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3214 · function

```
const Cues * mkvparser::Segment::GetCues() const
```

AST · строки 3214–3214

```
3214 Возвращает m_pCues
```

<a id="sym-473247"></a>

## mkvparser::Segment::GetChapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3215 · function

```
const Chapters * mkvparser::Segment::GetChapters() const
```

AST · строки 3215–3215

```
3215 Возвращает m_pChapters
```

<a id="sym-473248"></a>

## mkvparser::Segment::GetTags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3216 · function

```
const Tags * mkvparser::Segment::GetTags() const
```

AST · строки 3216–3216

```
3216 Возвращает m_pTags
```

<a id="sym-473249"></a>

## mkvparser::Segment::GetSeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3217 · function

```
const SeekHead * mkvparser::Segment::GetSeekHead() const
```

AST · строки 3217–3217

```
3217 Возвращает m_pSeekHead
```

<a id="sym-473250"></a>

## mkvparser::Segment::GetDuration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3219 · function

```
long long mkvparser::Segment::GetDuration() const
```

AST · строки 3219–3222

```
3220 Вызывает assert(m_pInfo)
3221 Возвращает m_pInfo->GetDuration()
```

<a id="sym-473251"></a>

## mkvparser::Chapters::Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3224 · function

```
mkvparser::Chapters::Chapters(Segment * pSegment,long long payload_start,long long payload_size,long long element_start,long long element_size)
```

AST · строки 3224–3234

```
3227 Инициализирует — : m_pSegment(pSegment), m_start(payload_start), m_size(payload_size), m_element_start(element_start), m_element_size(element_size), m_editions(NULL), m_editions_size(0), m_editions_count(0)
3234 Пустое тело функции.
```

<a id="sym-473252"></a>

## mkvparser::Chapters::~Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3236 · function

```
mkvparser::Chapters::~Chapters()
```

AST · строки 3236–3242

```
3237 Цикл с условием — while (m_editions_count > 0)
3238   Объявляет — Edition& e = m_editions[--m_editions_count];
3239   Вызывает e.Clear()
3241 Операция — delete[] m_editions
```

<a id="sym-473253"></a>

## mkvparser::Chapters::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3244 · function

```
long mkvparser::Chapters::Parse()
```

AST · строки 3244–3276

```
3245 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
3247 Объявляет — long long pos = m_start;
3248 Объявляет — const long long stop = pos + m_size;
3250 Цикл с условием — while (pos < stop)
3251   Объявляет — long long id, size;
3253   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3255   Если (status < 0)
3256     Возвращает status
3258   Если (size == 0)
3259     Переходит к следующей итерации — continue;
3261   Если (id == mkvmuxer::kMkvEditionEntry)
3262     Записывает в status значение ParseEdition(pos, size)
3264     Если (status < 0)
3265       Возвращает status
3268   Обновляет pos операцией += с size
3269   Если (pos > stop)
3270     Возвращает E_FILE_FORMAT_INVALID
3273 Если (pos != stop)
3274   Возвращает E_FILE_FORMAT_INVALID
3275 Возвращает 0
```

<a id="sym-473254"></a>

## mkvparser::Chapters::GetEditionCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3278 · function

```
int mkvparser::Chapters::GetEditionCount() const
```

AST · строки 3278–3278

```
3278 Возвращает m_editions_count
```

<a id="sym-473255"></a>

## mkvparser::Chapters::GetEdition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3280 · function

```
const Chapters::Edition * mkvparser::Chapters::GetEdition(int idx) const
```

AST · строки 3280–3288

```
3281 Если (idx < 0)
3282   Возвращает NULL
3284 Если (idx >= m_editions_count)
3285   Возвращает NULL
3287 Возвращает m_editions + idx
```

<a id="sym-473256"></a>

## mkvparser::Chapters::ExpandEditionsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3290 · function

```
bool mkvparser::Chapters::ExpandEditionsArray()
```

AST · строки 3290–3310

```
3291 Если (m_editions_size > m_editions_count)
3292   Возвращает true
3294 Объявляет — const int size = (m_editions_size == 0) ? 1 : 2 * m_editions_size;
3296 Объявляет — Edition* const editions = new (std::nothrow) Edition[size];
3298 Если (editions == NULL)
3299   Возвращает false
3301 Цикл — for (int idx = 0; idx < m_editions_count; ++idx)
3302   Вызывает m_editions[idx].ShallowCopy(editions[idx])
3305 Операция — delete[] m_editions
3306 Записывает в m_editions значение editions
3308 Записывает в m_editions_size значение size
3309 Возвращает true
```

<a id="sym-473257"></a>

## mkvparser::Chapters::ParseEdition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3312 · function

```
long mkvparser::Chapters::ParseEdition(long long pos,long long size)
```

AST · строки 3312–3320

```
3313 Если (!ExpandEditionsArray())
3314   Возвращает -1
3316 Объявляет — Edition& e = m_editions[m_editions_count++];
3317 Вызывает e.Init()
3319 Возвращает e.Parse(m_pSegment->m_pReader, pos, size)
```

<a id="sym-473258"></a>

## mkvparser::Chapters::Edition::Edition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3322 · function

```
mkvparser::Chapters::Edition::Edition()
```

Границы Ctags · строки 3322–3322

```
3322 Пустое тело функции.
```

<a id="sym-473259"></a>

## mkvparser::Chapters::Edition::~Edition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3324 · function

```
mkvparser::Chapters::Edition::~Edition()
```

Границы Ctags · строки 3324–3324

```
3324 Пустое тело функции.
```

<a id="sym-473260"></a>

## mkvparser::Chapters::Edition::GetAtomCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3326 · function

```
int mkvparser::Chapters::Edition::GetAtomCount() const
```

Границы Ctags · строки 3326–3326

```
3326 Возвращает m_atoms_count
```

<a id="sym-473261"></a>

## mkvparser::Chapters::Edition::GetAtom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3328 · function

```
const Chapters::Atom * mkvparser::Chapters::Edition::GetAtom(int index) const
```

Границы Ctags · строки 3328–3336

```
3329 Если (index < 0)
3330   Возвращает NULL
3332 Если (index >= m_atoms_count)
3333   Возвращает NULL
3335 Возвращает m_atoms + index
```

<a id="sym-473262"></a>

## mkvparser::Chapters::Edition::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3338 · function

```
void mkvparser::Chapters::Edition::Init()
```

Границы Ctags · строки 3338–3342

```
3339 Записывает в m_atoms значение NULL
3340 Записывает в m_atoms_size значение 0
3341 Записывает в m_atoms_count значение 0
```

<a id="sym-473263"></a>

## mkvparser::Chapters::Edition::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3344 · function

```
void mkvparser::Chapters::Edition::ShallowCopy(Edition & rhs) const
```

Границы Ctags · строки 3344–3348

```
3345 Записывает в rhs.m_atoms значение m_atoms
3346 Записывает в rhs.m_atoms_size значение m_atoms_size
3347 Записывает в rhs.m_atoms_count значение m_atoms_count
```

<a id="sym-473264"></a>

## mkvparser::Chapters::Edition::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3350 · function

```
void mkvparser::Chapters::Edition::Clear()
```

Границы Ctags · строки 3350–3360

```
3351 Цикл с условием — while (m_atoms_count > 0)
3352   Объявляет — Atom& a = m_atoms[--m_atoms_count];
3353   Вызывает a.Clear()
3356 Операция — delete[] m_atoms
3357 Записывает в m_atoms значение NULL
3359 Записывает в m_atoms_size значение 0
```

<a id="sym-473265"></a>

## mkvparser::Chapters::Edition::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3362 · function

```
long mkvparser::Chapters::Edition::Parse(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3362–3392

```
3364 Объявляет — const long long stop = pos + size;
3366 Цикл с условием — while (pos < stop)
3367   Объявляет — long long id, size;
3369   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3371   Если (status < 0)
3372     Возвращает status
3374   Если (size == 0)
3375     Переходит к следующей итерации — continue;
3377   Если (id == mkvmuxer::kMkvChapterAtom)
3378     Записывает в status значение ParseAtom(pReader, pos, size)
3380     Если (status < 0)
3381       Возвращает status
3384   Обновляет pos операцией += с size
3385   Если (pos > stop)
3386     Возвращает E_FILE_FORMAT_INVALID
3389 Если (pos != stop)
3390   Возвращает E_FILE_FORMAT_INVALID
3391 Возвращает 0
```

<a id="sym-473266"></a>

## mkvparser::Chapters::Edition::ParseAtom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3394 · function

```
long mkvparser::Chapters::Edition::ParseAtom(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3394–3403

```
3396 Если (!ExpandAtomsArray())
3397   Возвращает -1
3399 Объявляет — Atom& a = m_atoms[m_atoms_count++];
3400 Вызывает a.Init()
3402 Возвращает a.Parse(pReader, pos, size)
```

<a id="sym-473267"></a>

## mkvparser::Chapters::Edition::ExpandAtomsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3405 · function

```
bool mkvparser::Chapters::Edition::ExpandAtomsArray()
```

Границы Ctags · строки 3405–3425

```
3406 Если (m_atoms_size > m_atoms_count)
3407   Возвращает true
3409 Объявляет — const int size = (m_atoms_size == 0) ? 1 : 2 * m_atoms_size;
3411 Объявляет — Atom* const atoms = new (std::nothrow) Atom[size];
3413 Если (atoms == NULL)
3414   Возвращает false
3416 Цикл — for (int idx = 0; idx < m_atoms_count; ++idx)
3417   Вызывает m_atoms[idx].ShallowCopy(atoms[idx])
3420 Операция — delete[] m_atoms
3421 Записывает в m_atoms значение atoms
3423 Записывает в m_atoms_size значение size
3424 Возвращает true
```

<a id="sym-473268"></a>

## mkvparser::Chapters::Atom::Atom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3427 · function

```
mkvparser::Chapters::Atom::Atom()
```

Границы Ctags · строки 3427–3427

```
3427 Пустое тело функции.
```

<a id="sym-473269"></a>

## mkvparser::Chapters::Atom::~Atom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3429 · function

```
mkvparser::Chapters::Atom::~Atom()
```

Границы Ctags · строки 3429–3429

```
3429 Пустое тело функции.
```

<a id="sym-473270"></a>

## mkvparser::Chapters::Atom::GetUID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3431 · function

```
unsigned long long mkvparser::Chapters::Atom::GetUID() const
```

Границы Ctags · строки 3431–3431

```
3431 Возвращает m_uid
```

<a id="sym-473271"></a>

## mkvparser::Chapters::Atom::GetStringUID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3433 · function

```
const char * mkvparser::Chapters::Atom::GetStringUID() const
```

Границы Ctags · строки 3433–3433

```
3433 Возвращает m_string_uid
```

<a id="sym-473272"></a>

## mkvparser::Chapters::Atom::GetStartTimecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3435 · function

```
long long mkvparser::Chapters::Atom::GetStartTimecode() const
```

Границы Ctags · строки 3435–3435

```
3435 Возвращает m_start_timecode
```

<a id="sym-473273"></a>

## mkvparser::Chapters::Atom::GetStopTimecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3437 · function

```
long long mkvparser::Chapters::Atom::GetStopTimecode() const
```

Границы Ctags · строки 3437–3437

```
3437 Возвращает m_stop_timecode
```

<a id="sym-473274"></a>

## mkvparser::Chapters::Atom::GetStartTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3439 · function

```
long long mkvparser::Chapters::Atom::GetStartTime(const Chapters * pChapters) const
```

Возвращает результат GetTime с аргументами pChapters, m_start_timecode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3439–3441

```
3440 Возвращает GetTime(pChapters, m_start_timecode)
```

<a id="sym-473275"></a>

## mkvparser::Chapters::Atom::GetStopTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3443 · function

```
long long mkvparser::Chapters::Atom::GetStopTime(const Chapters * pChapters) const
```

Возвращает результат GetTime с аргументами pChapters, m_stop_timecode. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 3443–3445

```
3444 Возвращает GetTime(pChapters, m_stop_timecode)
```

<a id="sym-473276"></a>

## mkvparser::Chapters::Atom::GetDisplayCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3447 · function

```
int mkvparser::Chapters::Atom::GetDisplayCount() const
```

Границы Ctags · строки 3447–3447

```
3447 Возвращает m_displays_count
```

<a id="sym-473277"></a>

## mkvparser::Chapters::Atom::GetDisplay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3449 · function

```
const Chapters::Display * mkvparser::Chapters::Atom::GetDisplay(int index) const
```

Границы Ctags · строки 3449–3457

```
3450 Если (index < 0)
3451   Возвращает NULL
3453 Если (index >= m_displays_count)
3454   Возвращает NULL
3456 Возвращает m_displays + index
```

<a id="sym-473278"></a>

## mkvparser::Chapters::Atom::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3459 · function

```
void mkvparser::Chapters::Atom::Init()
```

Границы Ctags · строки 3459–3468

```
3460 Записывает в m_string_uid значение NULL
3461 Записывает в m_uid значение 0
3462 Записывает в m_start_timecode значение -1
3463 Записывает в m_stop_timecode значение -1
3465 Записывает в m_displays значение NULL
3466 Записывает в m_displays_size значение 0
3467 Записывает в m_displays_count значение 0
```

<a id="sym-473279"></a>

## mkvparser::Chapters::Atom::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3470 · function

```
void mkvparser::Chapters::Atom::ShallowCopy(Atom & rhs) const
```

Границы Ctags · строки 3470–3479

```
3471 Записывает в rhs.m_string_uid значение m_string_uid
3472 Записывает в rhs.m_uid значение m_uid
3473 Записывает в rhs.m_start_timecode значение m_start_timecode
3474 Записывает в rhs.m_stop_timecode значение m_stop_timecode
3476 Записывает в rhs.m_displays значение m_displays
3477 Записывает в rhs.m_displays_size значение m_displays_size
3478 Записывает в rhs.m_displays_count значение m_displays_count
```

<a id="sym-473280"></a>

## mkvparser::Chapters::Atom::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3481 · function

```
void mkvparser::Chapters::Atom::Clear()
```

Границы Ctags · строки 3481–3494

```
3482 Операция — delete[] m_string_uid
3483 Записывает в m_string_uid значение NULL
3485 Цикл с условием — while (m_displays_count > 0)
3486   Объявляет — Display& d = m_displays[--m_displays_count];
3487   Вызывает d.Clear()
3490 Операция — delete[] m_displays
3491 Записывает в m_displays значение NULL
3493 Записывает в m_displays_size значение 0
```

<a id="sym-473281"></a>

## mkvparser::Chapters::Atom::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3496 · function

```
long mkvparser::Chapters::Atom::Parse(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3496–3552

```
3497 Объявляет — const long long stop = pos + size;
3499 Цикл с условием — while (pos < stop)
3500   Объявляет — long long id, size;
3502   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3504   Если (status < 0)
3505     Возвращает status
3507   Если (size == 0)
3508     Переходит к следующей итерации — continue;
3510   Если (id == mkvmuxer::kMkvChapterDisplay)
3511     Записывает в status значение ParseDisplay(pReader, pos, size)
3513     Если (status < 0)
3514       Возвращает status
3515   Иначе
3515     Если (id == mkvmuxer::kMkvChapterStringUID)
3516       Записывает в status значение UnserializeString(pReader, pos, size, m_string_uid)
3518       Если (status < 0)
3519         Возвращает status
3520     Иначе
3520       Если (id == mkvmuxer::kMkvChapterUID)
3521         Объявляет — long long val;
3522         Записывает в status значение UnserializeInt(pReader, pos, size, val)
3524         Если (status < 0)
3525           Возвращает status
3527         Записывает в m_uid значение static_cast<unsigned long long>(val)
3528       Иначе
3528         Если (id == mkvmuxer::kMkvChapterTimeStart)
3529           Объявляет — const long long val = UnserializeUInt(pReader, pos, size);
3531           Если (val < 0)
3532             Возвращает static_cast<long>(val)
3534           Записывает в m_start_timecode значение val
3535         Иначе
3535           Если (id == mkvmuxer::kMkvChapterTimeEnd)
3536             Объявляет — const long long val = UnserializeUInt(pReader, pos, size);
3538             Если (val < 0)
3539               Возвращает static_cast<long>(val)
3541             Записывает в m_stop_timecode значение val
3544   Обновляет pos операцией += с size
3545   Если (pos > stop)
3546     Возвращает E_FILE_FORMAT_INVALID
3549 Если (pos != stop)
3550   Возвращает E_FILE_FORMAT_INVALID
3551 Возвращает 0
```

<a id="sym-473282"></a>

## mkvparser::Chapters::Atom::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3554 · function

```
long long mkvparser::Chapters::Atom::GetTime(const Chapters * pChapters,long long timecode)
```

Границы Ctags · строки 3554–3580

```
3556 Если (pChapters == NULL)
3557   Возвращает -1
3559 Объявляет — Segment* const pSegment = pChapters->m_pSegment;
3561 Если (pSegment == NULL)
3562   Возвращает -1
3564 Объявляет — const SegmentInfo* const pInfo = pSegment->GetInfo();
3566 Если (pInfo == NULL)
3567   Возвращает -1
3569 Объявляет — const long long timecode_scale = pInfo->GetTimeCodeScale();
3571 Если (timecode_scale < 1)
3572   Возвращает -1
3574 Если (timecode < 0)
3575   Возвращает -1
3577 Объявляет — const long long result = timecode_scale * timecode;
3579 Возвращает result
```

<a id="sym-473283"></a>

## mkvparser::Chapters::Atom::ParseDisplay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3582 · function

```
long mkvparser::Chapters::Atom::ParseDisplay(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3582–3591

```
3584 Если (!ExpandDisplaysArray())
3585   Возвращает -1
3587 Объявляет — Display& d = m_displays[m_displays_count++];
3588 Вызывает d.Init()
3590 Возвращает d.Parse(pReader, pos, size)
```

<a id="sym-473284"></a>

## mkvparser::Chapters::Atom::ExpandDisplaysArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3593 · function

```
bool mkvparser::Chapters::Atom::ExpandDisplaysArray()
```

Границы Ctags · строки 3593–3613

```
3594 Если (m_displays_size > m_displays_count)
3595   Возвращает true
3597 Объявляет — const int size = (m_displays_size == 0) ? 1 : 2 * m_displays_size;
3599 Объявляет — Display* const displays = new (std::nothrow) Display[size];
3601 Если (displays == NULL)
3602   Возвращает false
3604 Цикл — for (int idx = 0; idx < m_displays_count; ++idx)
3605   Вызывает m_displays[idx].ShallowCopy(displays[idx])
3608 Операция — delete[] m_displays
3609 Записывает в m_displays значение displays
3611 Записывает в m_displays_size значение size
3612 Возвращает true
```

<a id="sym-473285"></a>

## mkvparser::Chapters::Display::Display

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3615 · function

```
mkvparser::Chapters::Display::Display()
```

Границы Ctags · строки 3615–3615

```
3615 Пустое тело функции.
```

<a id="sym-473286"></a>

## mkvparser::Chapters::Display::~Display

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3617 · function

```
mkvparser::Chapters::Display::~Display()
```

Границы Ctags · строки 3617–3617

```
3617 Пустое тело функции.
```

<a id="sym-473287"></a>

## mkvparser::Chapters::Display::GetString

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3619 · function

```
const char * mkvparser::Chapters::Display::GetString() const
```

Границы Ctags · строки 3619–3619

```
3619 Возвращает m_string
```

<a id="sym-473288"></a>

## mkvparser::Chapters::Display::GetLanguage

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3621 · function

```
const char * mkvparser::Chapters::Display::GetLanguage() const
```

Границы Ctags · строки 3621–3621

```
3621 Возвращает m_language
```

<a id="sym-473289"></a>

## mkvparser::Chapters::Display::GetCountry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3623 · function

```
const char * mkvparser::Chapters::Display::GetCountry() const
```

Границы Ctags · строки 3623–3623

```
3623 Возвращает m_country
```

<a id="sym-473290"></a>

## mkvparser::Chapters::Display::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3625 · function

```
void mkvparser::Chapters::Display::Init()
```

Границы Ctags · строки 3625–3629

```
3626 Записывает в m_string значение NULL
3627 Записывает в m_language значение NULL
3628 Записывает в m_country значение NULL
```

<a id="sym-473291"></a>

## mkvparser::Chapters::Display::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3631 · function

```
void mkvparser::Chapters::Display::ShallowCopy(Display & rhs) const
```

Границы Ctags · строки 3631–3635

```
3632 Записывает в rhs.m_string значение m_string
3633 Записывает в rhs.m_language значение m_language
3634 Записывает в rhs.m_country значение m_country
```

<a id="sym-473292"></a>

## mkvparser::Chapters::Display::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3637 · function

```
void mkvparser::Chapters::Display::Clear()
```

Границы Ctags · строки 3637–3646

```
3638 Операция — delete[] m_string
3639 Записывает в m_string значение NULL
3641 Операция — delete[] m_language
3642 Записывает в m_language значение NULL
3644 Операция — delete[] m_country
3645 Записывает в m_country значение NULL
```

<a id="sym-473293"></a>

## mkvparser::Chapters::Display::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3648 · function

```
long mkvparser::Chapters::Display::Parse(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3648–3688

```
3650 Объявляет — const long long stop = pos + size;
3652 Цикл с условием — while (pos < stop)
3653   Объявляет — long long id, size;
3655   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3657   Если (status < 0)
3658     Возвращает status
3660   Если (size == 0)
3661     Переходит к следующей итерации — continue;
3663   Если (id == mkvmuxer::kMkvChapString)
3664     Записывает в status значение UnserializeString(pReader, pos, size, m_string)
3666     Если (status)
3667       Возвращает status
3668   Иначе
3668     Если (id == mkvmuxer::kMkvChapLanguage)
3669       Записывает в status значение UnserializeString(pReader, pos, size, m_language)
3671       Если (status)
3672         Возвращает status
3673     Иначе
3673       Если (id == mkvmuxer::kMkvChapCountry)
3674         Записывает в status значение UnserializeString(pReader, pos, size, m_country)
3676         Если (status)
3677           Возвращает status
3680   Обновляет pos операцией += с size
3681   Если (pos > stop)
3682     Возвращает E_FILE_FORMAT_INVALID
3685 Если (pos != stop)
3686   Возвращает E_FILE_FORMAT_INVALID
3687 Возвращает 0
```

<a id="sym-473294"></a>

## mkvparser::Tags::Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3690 · function

```
mkvparser::Tags::Tags(Segment * pSegment,long long payload_start,long long payload_size,long long element_start,long long element_size)
```

AST · строки 3690–3699

```
3692 Инициализирует — : m_pSegment(pSegment), m_start(payload_start), m_size(payload_size), m_element_start(element_start), m_element_size(element_size), m_tags(NULL), m_tags_size(0), m_tags_count(0)
3699 Пустое тело функции.
```

<a id="sym-473295"></a>

## mkvparser::Tags::~Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3701 · function

```
mkvparser::Tags::~Tags()
```

AST · строки 3701–3707

```
3702 Цикл с условием — while (m_tags_count > 0)
3703   Объявляет — Tag& t = m_tags[--m_tags_count];
3704   Вызывает t.Clear()
3706 Операция — delete[] m_tags
```

<a id="sym-473296"></a>

## mkvparser::Tags::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3709 · function

```
long mkvparser::Tags::Parse()
```

AST · строки 3709–3742

```
3710 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
3712 Объявляет — long long pos = m_start;
3713 Объявляет — const long long stop = pos + m_size;
3715 Цикл с условием — while (pos < stop)
3716   Объявляет — long long id, size;
3718   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3720   Если (status < 0)
3721     Возвращает status
3723   Если (size == 0)
3724     Переходит к следующей итерации — continue;
3726   Если (id == mkvmuxer::kMkvTag)
3727     Записывает в status значение ParseTag(pos, size)
3729     Если (status < 0)
3730       Возвращает status
3733   Обновляет pos операцией += с size
3734   Если (pos > stop)
3735     Возвращает E_FILE_FORMAT_INVALID
3738 Если (pos != stop)
3739   Возвращает E_FILE_FORMAT_INVALID
3741 Возвращает 0
```

<a id="sym-473297"></a>

## mkvparser::Tags::GetTagCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3744 · function

```
int mkvparser::Tags::GetTagCount() const
```

AST · строки 3744–3744

```
3744 Возвращает m_tags_count
```

<a id="sym-473298"></a>

## mkvparser::Tags::GetTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3746 · function

```
const Tags::Tag * mkvparser::Tags::GetTag(int idx) const
```

AST · строки 3746–3754

```
3747 Если (idx < 0)
3748   Возвращает NULL
3750 Если (idx >= m_tags_count)
3751   Возвращает NULL
3753 Возвращает m_tags + idx
```

<a id="sym-473299"></a>

## mkvparser::Tags::ExpandTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3756 · function

```
bool mkvparser::Tags::ExpandTagsArray()
```

AST · строки 3756–3776

```
3757 Если (m_tags_size > m_tags_count)
3758   Возвращает true
3760 Объявляет — const int size = (m_tags_size == 0) ? 1 : 2 * m_tags_size;
3762 Объявляет — Tag* const tags = new (std::nothrow) Tag[size];
3764 Если (tags == NULL)
3765   Возвращает false
3767 Цикл — for (int idx = 0; idx < m_tags_count; ++idx)
3768   Вызывает m_tags[idx].ShallowCopy(tags[idx])
3771 Операция — delete[] m_tags
3772 Записывает в m_tags значение tags
3774 Записывает в m_tags_size значение size
3775 Возвращает true
```

<a id="sym-473300"></a>

## mkvparser::Tags::ParseTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3778 · function

```
long mkvparser::Tags::ParseTag(long long pos,long long size)
```

AST · строки 3778–3786

```
3779 Если (!ExpandTagsArray())
3780   Возвращает -1
3782 Объявляет — Tag& t = m_tags[m_tags_count++];
3783 Вызывает t.Init()
3785 Возвращает t.Parse(m_pSegment->m_pReader, pos, size)
```

<a id="sym-473301"></a>

## mkvparser::Tags::Tag::Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3788 · function

```
mkvparser::Tags::Tag::Tag()
```

Границы Ctags · строки 3788–3788

```
3788 Пустое тело функции.
```

<a id="sym-473302"></a>

## mkvparser::Tags::Tag::~Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3790 · function

```
mkvparser::Tags::Tag::~Tag()
```

Границы Ctags · строки 3790–3790

```
3790 Пустое тело функции.
```

<a id="sym-473303"></a>

## mkvparser::Tags::Tag::GetSimpleTagCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3792 · function

```
int mkvparser::Tags::Tag::GetSimpleTagCount() const
```

Границы Ctags · строки 3792–3792

```
3792 Возвращает m_simple_tags_count
```

<a id="sym-473304"></a>

## mkvparser::Tags::Tag::GetSimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3794 · function

```
const Tags::SimpleTag * mkvparser::Tags::Tag::GetSimpleTag(int index) const
```

Границы Ctags · строки 3794–3802

```
3795 Если (index < 0)
3796   Возвращает NULL
3798 Если (index >= m_simple_tags_count)
3799   Возвращает NULL
3801 Возвращает m_simple_tags + index
```

<a id="sym-473305"></a>

## mkvparser::Tags::Tag::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3804 · function

```
void mkvparser::Tags::Tag::Init()
```

Границы Ctags · строки 3804–3808

```
3805 Записывает в m_simple_tags значение NULL
3806 Записывает в m_simple_tags_size значение 0
3807 Записывает в m_simple_tags_count значение 0
```

<a id="sym-473306"></a>

## mkvparser::Tags::Tag::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3810 · function

```
void mkvparser::Tags::Tag::ShallowCopy(Tag & rhs) const
```

Границы Ctags · строки 3810–3814

```
3811 Записывает в rhs.m_simple_tags значение m_simple_tags
3812 Записывает в rhs.m_simple_tags_size значение m_simple_tags_size
3813 Записывает в rhs.m_simple_tags_count значение m_simple_tags_count
```

<a id="sym-473307"></a>

## mkvparser::Tags::Tag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3816 · function

```
void mkvparser::Tags::Tag::Clear()
```

Границы Ctags · строки 3816–3826

```
3817 Цикл с условием — while (m_simple_tags_count > 0)
3818   Объявляет — SimpleTag& d = m_simple_tags[--m_simple_tags_count];
3819   Вызывает d.Clear()
3822 Операция — delete[] m_simple_tags
3823 Записывает в m_simple_tags значение NULL
3825 Записывает в m_simple_tags_size значение 0
```

<a id="sym-473308"></a>

## mkvparser::Tags::Tag::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3828 · function

```
long mkvparser::Tags::Tag::Parse(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3828–3857

```
3829 Объявляет — const long long stop = pos + size;
3831 Цикл с условием — while (pos < stop)
3832   Объявляет — long long id, size;
3834   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3836   Если (status < 0)
3837     Возвращает status
3839   Если (size == 0)
3840     Переходит к следующей итерации — continue;
3842   Если (id == mkvmuxer::kMkvSimpleTag)
3843     Записывает в status значение ParseSimpleTag(pReader, pos, size)
3845     Если (status < 0)
3846       Возвращает status
3849   Обновляет pos операцией += с size
3850   Если (pos > stop)
3851     Возвращает E_FILE_FORMAT_INVALID
3854 Если (pos != stop)
3855   Возвращает E_FILE_FORMAT_INVALID
3856 Возвращает 0
```

<a id="sym-473309"></a>

## mkvparser::Tags::Tag::ParseSimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3859 · function

```
long mkvparser::Tags::Tag::ParseSimpleTag(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3859–3868

```
3861 Если (!ExpandSimpleTagsArray())
3862   Возвращает -1
3864 Объявляет — SimpleTag& st = m_simple_tags[m_simple_tags_count++];
3865 Вызывает st.Init()
3867 Возвращает st.Parse(pReader, pos, size)
```

<a id="sym-473310"></a>

## mkvparser::Tags::Tag::ExpandSimpleTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3870 · function

```
bool mkvparser::Tags::Tag::ExpandSimpleTagsArray()
```

Границы Ctags · строки 3870–3890

```
3871 Если (m_simple_tags_size > m_simple_tags_count)
3872   Возвращает true
3874 Объявляет — const int size = (m_simple_tags_size == 0) ? 1 : 2 * m_simple_tags_size;
3876 Объявляет — SimpleTag* const displays = new (std::nothrow) SimpleTag[size];
3878 Если (displays == NULL)
3879   Возвращает false
3881 Цикл — for (int idx = 0; idx < m_simple_tags_count; ++idx)
3882   Вызывает m_simple_tags[idx].ShallowCopy(displays[idx])
3885 Операция — delete[] m_simple_tags
3886 Записывает в m_simple_tags значение displays
3888 Записывает в m_simple_tags_size значение size
3889 Возвращает true
```

<a id="sym-473311"></a>

## mkvparser::Tags::SimpleTag::SimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3892 · function

```
mkvparser::Tags::SimpleTag::SimpleTag()
```

Границы Ctags · строки 3892–3892

```
3892 Пустое тело функции.
```

<a id="sym-473312"></a>

## mkvparser::Tags::SimpleTag::~SimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3894 · function

```
mkvparser::Tags::SimpleTag::~SimpleTag()
```

Границы Ctags · строки 3894–3894

```
3894 Пустое тело функции.
```

<a id="sym-473313"></a>

## mkvparser::Tags::SimpleTag::GetTagName

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3896 · function

```
const char * mkvparser::Tags::SimpleTag::GetTagName() const
```

Границы Ctags · строки 3896–3896

```
3896 Возвращает m_tag_name
```

<a id="sym-473314"></a>

## mkvparser::Tags::SimpleTag::GetTagString

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3898 · function

```
const char * mkvparser::Tags::SimpleTag::GetTagString() const
```

Границы Ctags · строки 3898–3898

```
3898 Возвращает m_tag_string
```

<a id="sym-473315"></a>

## mkvparser::Tags::SimpleTag::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3900 · function

```
void mkvparser::Tags::SimpleTag::Init()
```

Границы Ctags · строки 3900–3903

```
3901 Записывает в m_tag_name значение NULL
3902 Записывает в m_tag_string значение NULL
```

<a id="sym-473316"></a>

## mkvparser::Tags::SimpleTag::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3905 · function

```
void mkvparser::Tags::SimpleTag::ShallowCopy(SimpleTag & rhs) const
```

Границы Ctags · строки 3905–3908

```
3906 Записывает в rhs.m_tag_name значение m_tag_name
3907 Записывает в rhs.m_tag_string значение m_tag_string
```

<a id="sym-473317"></a>

## mkvparser::Tags::SimpleTag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3910 · function

```
void mkvparser::Tags::SimpleTag::Clear()
```

Границы Ctags · строки 3910–3916

```
3911 Операция — delete[] m_tag_name
3912 Записывает в m_tag_name значение NULL
3914 Операция — delete[] m_tag_string
3915 Записывает в m_tag_string значение NULL
```

<a id="sym-473318"></a>

## mkvparser::Tags::SimpleTag::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3918 · function

```
long mkvparser::Tags::SimpleTag::Parse(IMkvReader * pReader,long long pos,long long size)
```

Границы Ctags · строки 3918–3953

```
3920 Объявляет — const long long stop = pos + size;
3922 Цикл с условием — while (pos < stop)
3923   Объявляет — long long id, size;
3925   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
3927   Если (status < 0)
3928     Возвращает status
3930   Если (size == 0)
3931     Переходит к следующей итерации — continue;
3933   Если (id == mkvmuxer::kMkvTagName)
3934     Записывает в status значение UnserializeString(pReader, pos, size, m_tag_name)
3936     Если (status)
3937       Возвращает status
3938   Иначе
3938     Если (id == mkvmuxer::kMkvTagString)
3939       Записывает в status значение UnserializeString(pReader, pos, size, m_tag_string)
3941       Если (status)
3942         Возвращает status
3945   Обновляет pos операцией += с size
3946   Если (pos > stop)
3947     Возвращает E_FILE_FORMAT_INVALID
3950 Если (pos != stop)
3951   Возвращает E_FILE_FORMAT_INVALID
3952 Возвращает 0
```

<a id="sym-473319"></a>

## mkvparser::SegmentInfo::SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3955 · function

```
mkvparser::SegmentInfo::SegmentInfo(Segment * pSegment,long long start,long long size_,long long element_start,long long element_size)
```

AST · строки 3955–3964

```
3957 Инициализирует — : m_pSegment(pSegment), m_start(start), m_size(size_), m_element_start(element_start), m_element_size(element_size), m_pMuxingAppAsUTF8(NULL), m_pWritingAppAsUTF8(NULL), m_pTitleAsUTF8(NULL)
3964 Пустое тело функции.
```

<a id="sym-473320"></a>

## mkvparser::SegmentInfo::~SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3966 · function

```
mkvparser::SegmentInfo::~SegmentInfo()
```

AST · строки 3966–3975

```
3967 Операция — delete[] m_pMuxingAppAsUTF8
3968 Записывает в m_pMuxingAppAsUTF8 значение NULL
3970 Операция — delete[] m_pWritingAppAsUTF8
3971 Записывает в m_pWritingAppAsUTF8 значение NULL
3973 Операция — delete[] m_pTitleAsUTF8
3974 Записывает в m_pTitleAsUTF8 значение NULL
```

<a id="sym-473321"></a>

## mkvparser::SegmentInfo::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 3977 · function

```
long mkvparser::SegmentInfo::Parse()
```

AST · строки 3977–4044

```
3978 Вызывает assert(m_pMuxingAppAsUTF8 == NULL)
3979 Вызывает assert(m_pWritingAppAsUTF8 == NULL)
3980 Вызывает assert(m_pTitleAsUTF8 == NULL)
3982 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
3984 Объявляет — long long pos = m_start;
3985 Объявляет — const long long stop = m_start + m_size;
3987 Записывает в m_timecodeScale значение 1000000
3988 Записывает в m_duration значение -1
3990 Цикл с условием — while (pos < stop)
3991   Объявляет — long long id, size;
3993   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
3995   Если (status < 0)
3996     Возвращает status
3998   Если (id == mkvmuxer::kMkvTimecodeScale)
3999     Записывает в m_timecodeScale значение UnserializeUInt(pReader, pos, size)
4001     Если (m_timecodeScale <= 0)
4002       Возвращает E_FILE_FORMAT_INVALID
4003   Иначе
4003     Если (id == mkvmuxer::kMkvDuration)
4004       Объявляет — const long status = UnserializeFloat(pReader, pos, size, m_duration);
4006       Если (status < 0)
4007         Возвращает status
4009       Если (m_duration < 0)
4010         Возвращает E_FILE_FORMAT_INVALID
4011     Иначе
4011       Если (id == mkvmuxer::kMkvMuxingApp)
4012         Объявляет — const long status = UnserializeString(pReader, pos, size, m_pMuxingAppAsUTF8);
4015         Если (status)
4016           Возвращает status
4017       Иначе
4017         Если (id == mkvmuxer::kMkvWritingApp)
4018           Объявляет — const long status = UnserializeString(pReader, pos, size, m_pWritingAppAsUTF8);
4021           Если (status)
4022             Возвращает status
4023         Иначе
4023           Если (id == mkvmuxer::kMkvTitle)
4024             Объявляет — const long status = UnserializeString(pReader, pos, size, m_pTitleAsUTF8);
4026             Если (status)
4027               Возвращает status
4030   Обновляет pos операцией += с size
4032   Если (pos > stop)
4033     Возвращает E_FILE_FORMAT_INVALID
4036 Объявляет — const double rollover_check = m_duration * m_timecodeScale;
4037 Если (rollover_check > LLONG_MAX)
4038   Возвращает E_FILE_FORMAT_INVALID
4040 Если (pos != stop)
4041   Возвращает E_FILE_FORMAT_INVALID
4043 Возвращает 0
```

<a id="sym-473322"></a>

## mkvparser::SegmentInfo::GetTimeCodeScale

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4046 · function

```
long long mkvparser::SegmentInfo::GetTimeCodeScale() const
```

AST · строки 4046–4046

```
4046 Возвращает m_timecodeScale
```

<a id="sym-473323"></a>

## mkvparser::SegmentInfo::GetDuration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4048 · function

```
long long mkvparser::SegmentInfo::GetDuration() const
```

AST · строки 4048–4058

```
4049 Если (m_duration < 0)
4050   Возвращает -1
4052 Вызывает assert(m_timecodeScale >= 1)
4054 Объявляет — const double dd = double(m_duration) * double(m_timecodeScale);
4055 Объявляет — const long long d = static_cast<long long>(dd);
4057 Возвращает d
```

<a id="sym-473324"></a>

## mkvparser::SegmentInfo::GetMuxingAppAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4060 · function

```
const char * mkvparser::SegmentInfo::GetMuxingAppAsUTF8() const
```

AST · строки 4060–4062

```
4061 Возвращает m_pMuxingAppAsUTF8
```

<a id="sym-473325"></a>

## mkvparser::SegmentInfo::GetWritingAppAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4064 · function

```
const char * mkvparser::SegmentInfo::GetWritingAppAsUTF8() const
```

AST · строки 4064–4066

```
4065 Возвращает m_pWritingAppAsUTF8
```

<a id="sym-473326"></a>

## mkvparser::SegmentInfo::GetTitleAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4068 · function

```
const char * mkvparser::SegmentInfo::GetTitleAsUTF8() const
```

AST · строки 4068–4068

```
4068 Возвращает m_pTitleAsUTF8
```

<a id="sym-473327"></a>

## mkvparser::ContentEncoding::ContentCompression::ContentCompression

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4072 · function

```
mkvparser::ContentEncoding::ContentCompression::ContentCompression()
```

Границы Ctags · строки 4072–4073

```
4073 Пустое тело функции.
```

<a id="sym-473328"></a>

## mkvparser::ContentEncoding::ContentCompression::~ContentCompression

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4075 · function

```
mkvparser::ContentEncoding::ContentCompression::~ContentCompression()
```

Границы Ctags · строки 4075–4077

```
4076 Операция — delete[] settings
```

<a id="sym-473329"></a>

## mkvparser::ContentEncoding::ContentEncryption::ContentEncryption

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4079 · function

```
mkvparser::ContentEncoding::ContentEncryption::ContentEncryption()
```

Границы Ctags · строки 4079–4088

```
4088 Пустое тело функции.
```

<a id="sym-473330"></a>

## mkvparser::ContentEncoding::ContentEncryption::~ContentEncryption

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4090 · function

```
mkvparser::ContentEncoding::ContentEncryption::~ContentEncryption()
```

Границы Ctags · строки 4090–4094

```
4091 Операция — delete[] key_id
4092 Операция — delete[] signature
4093 Операция — delete[] sig_key_id
```

<a id="sym-473331"></a>

## mkvparser::ContentEncoding::ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4096 · function

```
mkvparser::ContentEncoding::ContentEncoding()
```

AST · строки 4096–4103

```
4097 Инициализирует — : compression_entries_(NULL), compression_entries_end_(NULL), encryption_entries_(NULL), encryption_entries_end_(NULL), encoding_order_(0), encoding_scope_(1), encoding_type_(0)
4103 Пустое тело функции.
```

<a id="sym-473332"></a>

## mkvparser::ContentEncoding::~ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4105 · function

```
mkvparser::ContentEncoding::~ContentEncoding()
```

AST · строки 4105–4125

```
4106 Объявляет — ContentCompression** comp_i = compression_entries_;
4107 Объявляет — ContentCompression** const comp_j = compression_entries_end_;
4109 Цикл с условием — while (comp_i != comp_j)
4110   Объявляет — ContentCompression* const comp = *comp_i++;
4111   Операция — delete comp
4114 Операция — delete[] compression_entries_
4116 Объявляет — ContentEncryption** enc_i = encryption_entries_;
4117 Объявляет — ContentEncryption** const enc_j = encryption_entries_end_;
4119 Цикл с условием — while (enc_i != enc_j)
4120   Объявляет — ContentEncryption* const enc = *enc_i++;
4121   Операция — delete enc
4124 Операция — delete[] encryption_entries_
```

<a id="sym-473333"></a>

## mkvparser::ContentEncoding::GetCompressionByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4128 · function

```
const ContentEncoding::ContentCompression * mkvparser::ContentEncoding::GetCompressionByIndex(unsigned long idx) const
```

AST · строки 4128–4136

```
4129 Объявляет — const ptrdiff_t count = compression_entries_end_ - compression_entries_;
4130 Вызывает assert(count >= 0)
4132 Если (idx >= static_cast<unsigned long>(count))
4133   Возвращает NULL
4135 Возвращает compression_entries_[idx]
```

<a id="sym-473334"></a>

## mkvparser::ContentEncoding::GetCompressionCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4138 · function

```
unsigned long mkvparser::ContentEncoding::GetCompressionCount() const
```

AST · строки 4138–4143

```
4139 Объявляет — const ptrdiff_t count = compression_entries_end_ - compression_entries_;
4140 Вызывает assert(count >= 0)
4142 Возвращает static_cast<unsigned long>(count)
```

<a id="sym-473335"></a>

## mkvparser::ContentEncoding::GetEncryptionByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4145 · function

```
const ContentEncoding::ContentEncryption * mkvparser::ContentEncoding::GetEncryptionByIndex(unsigned long idx) const
```

AST · строки 4145–4154

```
4147 Объявляет — const ptrdiff_t count = encryption_entries_end_ - encryption_entries_;
4148 Вызывает assert(count >= 0)
4150 Если (idx >= static_cast<unsigned long>(count))
4151   Возвращает NULL
4153 Возвращает encryption_entries_[idx]
```

<a id="sym-473336"></a>

## mkvparser::ContentEncoding::GetEncryptionCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4156 · function

```
unsigned long mkvparser::ContentEncoding::GetEncryptionCount() const
```

AST · строки 4156–4161

```
4157 Объявляет — const ptrdiff_t count = encryption_entries_end_ - encryption_entries_;
4158 Вызывает assert(count >= 0)
4160 Возвращает static_cast<unsigned long>(count)
```

<a id="sym-473337"></a>

## mkvparser::ContentEncoding::ParseContentEncAESSettingsEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4163 · function

```
long mkvparser::ContentEncoding::ParseContentEncAESSettingsEntry(long long start,long long size,IMkvReader * pReader,ContentEncAESSettings * aes)
```

AST · строки 4163–4190

```
4166 Вызывает assert(pReader)
4167 Вызывает assert(aes)
4169 Объявляет — long long pos = start;
4170 Объявляет — const long long stop = start + size;
4172 Цикл с условием — while (pos < stop)
4173   Объявляет — long long id, size;
4174   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
4175   Если (status < 0)
4176     Возвращает status
4178   Если (id == mkvmuxer::kMkvAESSettingsCipherMode)
4179     Записывает в aes->cipher_mode значение UnserializeUInt(pReader, pos, size)
4180     Если (aes->cipher_mode != 1)
4181       Возвращает E_FILE_FORMAT_INVALID
4184   Обновляет pos операцией += с size
4185   Если (pos > stop)
4186     Возвращает E_FILE_FORMAT_INVALID
4189 Возвращает 0
```

<a id="sym-473338"></a>

## mkvparser::ContentEncoding::ParseContentEncodingEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4192 · function

```
long mkvparser::ContentEncoding::ParseContentEncodingEntry(long long start,long long size,IMkvReader * pReader)
```

AST с фрагментами · строки 4192–4290

```
4194 Вызывает assert(pReader)
4196 Объявляет — long long pos = start;
4197 Объявляет — const long long stop = start + size;
4200 Объявляет — int compression_count = 0;
4201 Объявляет — int encryption_count = 0;
4203 Цикл с условием — while (pos < stop)
4204   Объявляет — long long id, size;
4205   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
4206   Если (status < 0)
4207     Возвращает status
4209   Если (id == mkvmuxer::kMkvContentCompression)
4210     Операция — ++compression_count
4212   Если (id == mkvmuxer::kMkvContentEncryption)
4213     Операция — ++encryption_count
4215   Обновляет pos операцией += с size
4216   Если (pos > stop)
4217     Возвращает E_FILE_FORMAT_INVALID
4220 Если (compression_count <= 0 && encryption_count <= 0)
4221   Возвращает -1
4223 Если (compression_count > 0)
4224   Записывает в compression_entries_ значение new (std::nothrow) ContentCompression
4226   Если (!compression_entries_)
4227     Возвращает -1
4228   Записывает в compression_entries_end_ значение compression_entries_
4231 Если (encryption_count > 0)
4232   Записывает в encryption_entries_ значение new (std::nothrow) ContentEncryption
4234   Если (!encryption_entries_)
4235     Операция — delete[] compression_entries_
4236     Возвращает -1
4238   Записывает в encryption_entries_end_ значение encryption_entries_
4241 Записывает в pos значение start
4242 Цикл с условием — while (pos < stop)
4243   Объявляет — long long id, size;
4244   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
4245   Если (status < 0)
4246     Возвращает status
4248   Если (id == mkvmuxer::kMkvContentEncodingOrder)
4249     Записывает в encoding_order_ значение UnserializeUInt(pReader, pos, size)
4250   Иначе
4250     Если (id == mkvmuxer::kMkvContentEncodingScope)
4251       Записывает в encoding_scope_ значение UnserializeUInt(pReader, pos, size)
4252       Если (encoding_scope_ < 1)
4253         Возвращает -1
4254     Иначе
4254       Если (id == mkvmuxer::kMkvContentEncodingType)
4255         Записывает в encoding_type_ значение UnserializeUInt(pReader, pos, size)
4256       Иначе
4256         Если (id == mkvmuxer::kMkvContentCompression)
4257           Объявляет — ContentCompression* const compression = new (std::nothrow) ContentCompression();
4259           Если (!compression)
4260             Возвращает -1
4262           Записывает в status значение ParseCompressionEntry(pos, size, pReader, compression)
4263           Если (status)
4264             Операция — delete compression
4265             Возвращает status
4267           Записывает в *compression_entries_end_++ значение compression
4268         Иначе
4268           Если (id == mkvmuxer::kMkvContentEncryption)
4269             Объявляет — ContentEncryption* const encryption = new (std::nothrow) ContentEncryption();
4271             Если (!encryption)
4272               Возвращает -1
4274             Записывает в status значение ParseEncryptionEntry(pos, size, pReader, encryption)
4275             Если (status)
4276               Операция — delete encryption
4277               Возвращает status
4279             Записывает в *encryption_entries_end_++ значение encryption
4282   Обновляет pos операцией += с size
4283   Если (pos > stop)
4284     Возвращает E_FILE_FORMAT_INVALID
4287 Если (pos != stop)
4288   Возвращает E_FILE_FORMAT_INVALID
4289 Возвращает 0
```

<a id="sym-473339"></a>

## mkvparser::ContentEncoding::ParseCompressionEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4292 · function

```
long mkvparser::ContentEncoding::ParseCompressionEntry(long long start,long long size,IMkvReader * pReader,ContentCompression * compression)
```

AST · строки 4292–4345

```
4295 Вызывает assert(pReader)
4296 Вызывает assert(compression)
4298 Объявляет — long long pos = start;
4299 Объявляет — const long long stop = start + size;
4301 Объявляет — bool valid = false;
4303 Цикл с условием — while (pos < stop)
4304   Объявляет — long long id, size;
4305   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
4306   Если (status < 0)
4307     Возвращает status
4309   Если (id == mkvmuxer::kMkvContentCompAlgo)
4310     Объявляет — long long algo = UnserializeUInt(pReader, pos, size);
4311     Если (algo < 0)
4312       Возвращает E_FILE_FORMAT_INVALID
4313     Записывает в compression->algo значение algo
4314     Записывает в valid значение true
4315   Иначе
4315     Если (id == mkvmuxer::kMkvContentCompSettings)
4316       Если (size <= 0)
4317         Возвращает E_FILE_FORMAT_INVALID
4319       Объявляет — const size_t buflen = static_cast<size_t>(size);
4320       Объявляет — unsigned char* buf = SafeArrayAlloc<unsigned char>(1, buflen);
4321       Если (buf == NULL)
4322         Возвращает -1
4324       Объявляет — const int read_status = pReader->Read(pos, static_cast<long>(buflen), buf);
4326       Если (read_status)
4327         Операция — delete[] buf
4328         Возвращает status
4331       Записывает в compression->settings значение buf
4332       Записывает в compression->settings_len значение buflen
4335   Обновляет pos операцией += с size
4336   Если (pos > stop)
4337     Возвращает E_FILE_FORMAT_INVALID
4341 Если (!valid)
4342   Возвращает E_FILE_FORMAT_INVALID
4344 Возвращает 0
```

<a id="sym-473340"></a>

## mkvparser::ContentEncoding::ParseEncryptionEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4347 · function

```
long mkvparser::ContentEncoding::ParseEncryptionEntry(long long start,long long size,IMkvReader * pReader,ContentEncryption * encryption)
```

AST · строки 4347–4449

```
4350 Вызывает assert(pReader)
4351 Вызывает assert(encryption)
4353 Объявляет — long long pos = start;
4354 Объявляет — const long long stop = start + size;
4356 Цикл с условием — while (pos < stop)
4357   Объявляет — long long id, size;
4358   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
4359   Если (status < 0)
4360     Возвращает status
4362   Если (id == mkvmuxer::kMkvContentEncAlgo)
4363     Записывает в encryption->algo значение UnserializeUInt(pReader, pos, size)
4364     Если (encryption->algo != 5)
4365       Возвращает E_FILE_FORMAT_INVALID
4366   Иначе
4366     Если (id == mkvmuxer::kMkvContentEncKeyID)
4367       Операция — delete[] encryption->key_id
4368       Записывает в encryption->key_id значение NULL
4369       Записывает в encryption->key_id_len значение 0
4371       Если (size <= 0)
4372         Возвращает E_FILE_FORMAT_INVALID
4374       Объявляет — const size_t buflen = static_cast<size_t>(size);
4375       Объявляет — unsigned char* buf = SafeArrayAlloc<unsigned char>(1, buflen);
4376       Если (buf == NULL)
4377         Возвращает -1
4379       Объявляет — const int read_status = pReader->Read(pos, static_cast<long>(buflen), buf);
4381       Если (read_status)
4382         Операция — delete[] buf
4383         Возвращает status
4386       Записывает в encryption->key_id значение buf
4387       Записывает в encryption->key_id_len значение buflen
4388     Иначе
4388       Если (id == mkvmuxer::kMkvContentSignature)
4389         Операция — delete[] encryption->signature
4390         Записывает в encryption->signature значение NULL
4391         Записывает в encryption->signature_len значение 0
4393         Если (size <= 0)
4394           Возвращает E_FILE_FORMAT_INVALID
4396         Объявляет — const size_t buflen = static_cast<size_t>(size);
4397         Объявляет — unsigned char* buf = SafeArrayAlloc<unsigned char>(1, buflen);
4398         Если (buf == NULL)
4399           Возвращает -1
4401         Объявляет — const int read_status = pReader->Read(pos, static_cast<long>(buflen), buf);
4403         Если (read_status)
4404           Операция — delete[] buf
4405           Возвращает status
4408         Записывает в encryption->signature значение buf
4409         Записывает в encryption->signature_len значение buflen
4410       Иначе
4410         Если (id == mkvmuxer::kMkvContentSigKeyID)
4411           Операция — delete[] encryption->sig_key_id
4412           Записывает в encryption->sig_key_id значение NULL
4413           Записывает в encryption->sig_key_id_len значение 0
4415           Если (size <= 0)
4416             Возвращает E_FILE_FORMAT_INVALID
4418           Объявляет — const size_t buflen = static_cast<size_t>(size);
4419           Объявляет — unsigned char* buf = SafeArrayAlloc<unsigned char>(1, buflen);
4420           Если (buf == NULL)
4421             Возвращает -1
4423           Объявляет — const int read_status = pReader->Read(pos, static_cast<long>(buflen), buf);
4425           Если (read_status)
4426             Операция — delete[] buf
4427             Возвращает status
4430           Записывает в encryption->sig_key_id значение buf
4431           Записывает в encryption->sig_key_id_len значение buflen
4432         Иначе
4432           Если (id == mkvmuxer::kMkvContentSigAlgo)
4433             Записывает в encryption->sig_algo значение UnserializeUInt(pReader, pos, size)
4434           Иначе
4434             Если (id == mkvmuxer::kMkvContentSigHashAlgo)
4435               Записывает в encryption->sig_hash_algo значение UnserializeUInt(pReader, pos, size)
4436             Иначе
4436               Если (id == mkvmuxer::kMkvContentEncAESSettings)
4437                 Объявляет — const long status = ParseContentEncAESSettingsEntry( pos, size, pReader, &encryption->aes_settings);
4439                 Если (status)
4440                   Возвращает status
4443   Обновляет pos операцией += с size
4444   Если (pos > stop)
4445     Возвращает E_FILE_FORMAT_INVALID
4448 Возвращает 0
```

<a id="sym-473341"></a>

## mkvparser::Track::Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4451 · function

```
mkvparser::Track::Track(Segment * pSegment,long long element_start,long long element_size)
```

AST · строки 4451–4456

```
4452 Инициализирует — : m_pSegment(pSegment), m_element_start(element_start), m_element_size(element_size), content_encoding_entries_(NULL), content_encoding_entries_end_(NULL)
4456 Пустое тело функции.
```

<a id="sym-473342"></a>

## mkvparser::Track::~Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4458 · function

```
mkvparser::Track::~Track()
```

AST · строки 4458–4471

```
4459 Объявляет — Info& info = const_cast<Info&>(m_info);
4460 Вызывает info.Clear()
4462 Объявляет — ContentEncoding** i = content_encoding_entries_;
4463 Объявляет — ContentEncoding** const j = content_encoding_entries_end_;
4465 Цикл с условием — while (i != j)
4466   Объявляет — ContentEncoding* const encoding = *i++;
4467   Операция — delete encoding
4470 Операция — delete[] content_encoding_entries_
```

<a id="sym-473343"></a>

## mkvparser::Track::Create

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4473 · function

```
long mkvparser::Track::Create(Segment * pSegment,const Info & info,long long element_start,long long element_size,Track * & pResult)
```

AST · строки 4473–4493

```
4475 Если (pResult)
4476   Возвращает -1
4478 Объявляет — Track* const pTrack = new (std::nothrow) Track(pSegment, element_start, element_size);
4481 Если (pTrack == NULL)
4482   Возвращает -1
4484 Объявляет — const int status = info.Copy(pTrack->m_info);
4486 Если (status)
4487   Операция — delete pTrack
4488   Возвращает status
4491 Записывает в pResult значение pTrack
4492 Возвращает 0
```

<a id="sym-473344"></a>

## mkvparser::Track::Info::Info

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4495 · function

```
mkvparser::Track::Info::Info()
```

Границы Ctags · строки 4495–4506

```
4506 Пустое тело функции.
```

<a id="sym-473345"></a>

## mkvparser::Track::Info::~Info

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4508 · function

```
mkvparser::Track::Info::~Info()
```

Передаёт управление Clear без аргументов. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 4508–4508

```
4508 Вызывает Clear()
```

<a id="sym-473346"></a>

## mkvparser::Track::Info::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4510 · function

```
void mkvparser::Track::Info::Clear()
```

Границы Ctags · строки 4510–4526

```
4511 Операция — delete[] nameAsUTF8
4512 Записывает в nameAsUTF8 значение NULL
4514 Операция — delete[] language
4515 Записывает в language значение NULL
4517 Операция — delete[] codecId
4518 Записывает в codecId значение NULL
4520 Операция — delete[] codecPrivate
4521 Записывает в codecPrivate значение NULL
4522 Записывает в codecPrivateSize значение 0
4524 Операция — delete[] codecNameAsUTF8
4525 Записывает в codecNameAsUTF8 значение NULL
```

<a id="sym-473347"></a>

## mkvparser::Track::Info::CopyStr

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4528 · function

```
int mkvparser::Track::Info::CopyStr(char * Info::* str,Info & dst_) const
```

Границы Ctags с фрагментами · строки 4528–4552

```
4529 Если (str == static_cast<char * Info::*>(NULL))
4530   Возвращает -1
4532 Объявляет — char*& dst = dst_.*str;
4534 Если (dst)
4535   Возвращает -1
4537 Объявляет — const char* const src = this->*str;
4539 Если (src == NULL)
4540   Возвращает 0
4542 Объявляет — const size_t len = strlen(src);
4544 Записывает в dst значение SafeArrayAlloc<char>(1, len + 1)
4546 Если (dst == NULL)
4547   Возвращает -1
4549 Вызывает strcpy(dst, src)
4551 Возвращает 0
```

<a id="sym-473348"></a>

## mkvparser::Track::Info::Copy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4554 · function

```
int mkvparser::Track::Info::Copy(Info & dst) const
```

Границы Ctags · строки 4554–4605

```
4555 Если (&dst == this)
4556   Возвращает 0
4558 Записывает в dst.type значение type
4559 Записывает в dst.number значение number
4560 Записывает в dst.defaultDuration значение defaultDuration
4561 Записывает в dst.codecDelay значение codecDelay
4562 Записывает в dst.seekPreRoll значение seekPreRoll
4563 Записывает в dst.uid значение uid
4564 Записывает в dst.lacing значение lacing
4565 Записывает в dst.settings значение settings
4573 Если (int status = CopyStr(&Info::nameAsUTF8, dst))
4574   Возвращает status
4576 Если (int status = CopyStr(&Info::language, dst))
4577   Возвращает status
4579 Если (int status = CopyStr(&Info::codecId, dst))
4580   Возвращает status
4582 Если (int status = CopyStr(&Info::codecNameAsUTF8, dst))
4583   Возвращает status
4585 Если (codecPrivateSize > 0)
4586   Если (codecPrivate == NULL)
4587     Возвращает -1
4589   Если (dst.codecPrivate)
4590     Возвращает -1
4592   Если (dst.codecPrivateSize != 0)
4593     Возвращает -1
4595   Записывает в dst.codecPrivate значение SafeArrayAlloc<unsigned char>(1, codecPrivateSize)
4597   Если (dst.codecPrivate == NULL)
4598     Возвращает -1
4600   Вызывает memcpy(dst.codecPrivate, codecPrivate, codecPrivateSize)
4601   Записывает в dst.codecPrivateSize значение codecPrivateSize
4604 Возвращает 0
```

<a id="sym-473349"></a>

## mkvparser::Track::GetEOS

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4607 · function

```
const BlockEntry * mkvparser::Track::GetEOS() const
```

Применяет унарный оператор & к m_eos и возвращает результат.

AST · строки 4607–4607

```
4607 Возвращает &m_eos
```

<a id="sym-473350"></a>

## mkvparser::Track::GetType

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4609 · function

```
long mkvparser::Track::GetType() const
```

AST · строки 4609–4609

```
4609 Возвращает m_info.type
```

<a id="sym-473351"></a>

## mkvparser::Track::GetNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4611 · function

```
long mkvparser::Track::GetNumber() const
```

AST · строки 4611–4611

```
4611 Возвращает m_info.number
```

<a id="sym-473352"></a>

## mkvparser::Track::GetUid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4613 · function

```
unsigned long long mkvparser::Track::GetUid() const
```

AST · строки 4613–4613

```
4613 Возвращает m_info.uid
```

<a id="sym-473353"></a>

## mkvparser::Track::GetNameAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4615 · function

```
const char * mkvparser::Track::GetNameAsUTF8() const
```

AST · строки 4615–4615

```
4615 Возвращает m_info.nameAsUTF8
```

<a id="sym-473354"></a>

## mkvparser::Track::GetLanguage

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4617 · function

```
const char * mkvparser::Track::GetLanguage() const
```

AST · строки 4617–4617

```
4617 Возвращает m_info.language
```

<a id="sym-473355"></a>

## mkvparser::Track::GetCodecNameAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4619 · function

```
const char * mkvparser::Track::GetCodecNameAsUTF8() const
```

AST · строки 4619–4619

```
4619 Возвращает m_info.codecNameAsUTF8
```

<a id="sym-473356"></a>

## mkvparser::Track::GetCodecId

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4621 · function

```
const char * mkvparser::Track::GetCodecId() const
```

AST · строки 4621–4621

```
4621 Возвращает m_info.codecId
```

<a id="sym-473357"></a>

## mkvparser::Track::GetCodecPrivate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4623 · function

```
const unsigned char * mkvparser::Track::GetCodecPrivate(size_t & size) const
```

AST · строки 4623–4626

```
4624 Записывает в size значение m_info.codecPrivateSize
4625 Возвращает m_info.codecPrivate
```

<a id="sym-473358"></a>

## mkvparser::Track::GetLacing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4628 · function

```
bool mkvparser::Track::GetLacing() const
```

AST · строки 4628–4628

```
4628 Возвращает m_info.lacing
```

<a id="sym-473359"></a>

## mkvparser::Track::GetDefaultDuration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4630 · function

```
unsigned long long mkvparser::Track::GetDefaultDuration() const
```

AST · строки 4630–4632

```
4631 Возвращает m_info.defaultDuration
```

<a id="sym-473360"></a>

## mkvparser::Track::GetCodecDelay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4634 · function

```
unsigned long long mkvparser::Track::GetCodecDelay() const
```

AST · строки 4634–4634

```
4634 Возвращает m_info.codecDelay
```

<a id="sym-473361"></a>

## mkvparser::Track::GetSeekPreRoll

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4636 · function

```
unsigned long long mkvparser::Track::GetSeekPreRoll() const
```

AST · строки 4636–4636

```
4636 Возвращает m_info.seekPreRoll
```

<a id="sym-473362"></a>

## mkvparser::Track::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4638 · function

```
long mkvparser::Track::GetFirst(const BlockEntry * & pBlockEntry) const
```

AST · строки 4638–4703

```
4639 Объявляет — const Cluster* pCluster = m_pSegment->GetFirst();
4641 Цикл — for (int i = 0;;)
4642   Если (pCluster == NULL)
4643     Записывает в pBlockEntry значение GetEOS()
4644     Возвращает 1
4647   Если (pCluster->EOS())
4648     Если (m_pSegment->DoneParsing())
4649       Записывает в pBlockEntry значение GetEOS()
4650       Возвращает 1
4653     Записывает в pBlockEntry значение 0
4654     Возвращает E_BUFFER_NOT_FULL
4657   Объявляет — long status = pCluster->GetFirst(pBlockEntry);
4659   Если (status < 0)
4660     Возвращает status
4662   Если (pBlockEntry == 0)
4663     Записывает в pCluster значение m_pSegment->GetNext(pCluster)
4664     Переходит к следующей итерации — continue;
4667   Цикл — for (;;)
4668     Объявляет — const Block* const pBlock = pBlockEntry->GetBlock();
4669     Вызывает assert(pBlock)
4671     Объявляет — const long long tn = pBlock->GetTrackNumber();
4673     Если ((tn == m_info.number) && VetEntry(pBlockEntry))
4674       Возвращает 0
4676     Объявляет — const BlockEntry* pNextEntry;
4678     Записывает в status значение pCluster->GetNext(pBlockEntry, pNextEntry)
4680     Если (status < 0)
4681       Возвращает status
4683     Если (pNextEntry == 0)
4684       Выходит из ближайшего цикла или switch — break;
4686     Записывает в pBlockEntry значение pNextEntry
4689   Операция — ++i
4691   Если (i >= 100)
4692     Выходит из ближайшего цикла или switch — break;
4694   Записывает в pCluster значение m_pSegment->GetNext(pCluster)
4701 Записывает в pBlockEntry значение GetEOS()
4702 Возвращает 1
```

<a id="sym-473363"></a>

## mkvparser::Track::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4705 · function

```
long mkvparser::Track::GetNext(const BlockEntry * pCurrEntry,const BlockEntry * & pNextEntry) const
```

AST · строки 4705–4789

```
4707 Вызывает assert(pCurrEntry)
4708 Вызывает assert(!pCurrEntry->EOS())
4710 Объявляет — const Block* const pCurrBlock = pCurrEntry->GetBlock();
4711 Вызывает assert(pCurrBlock && pCurrBlock->GetTrackNumber() == m_info.number)
4712 Если (!pCurrBlock || pCurrBlock->GetTrackNumber() != m_info.number)
4713   Возвращает -1
4715 Объявляет — const Cluster* pCluster = pCurrEntry->GetCluster();
4716 Вызывает assert(pCluster)
4717 Вызывает assert(!pCluster->EOS())
4719 Объявляет — long status = pCluster->GetNext(pCurrEntry, pNextEntry);
4721 Если (status < 0)
4722   Возвращает status
4724 Цикл — for (int i = 0;;)
4725   Цикл с условием — while (pNextEntry)
4726     Объявляет — const Block* const pNextBlock = pNextEntry->GetBlock();
4727     Вызывает assert(pNextBlock)
4729     Если (pNextBlock->GetTrackNumber() == m_info.number)
4730       Возвращает 0
4732     Записывает в pCurrEntry значение pNextEntry
4734     Записывает в status значение pCluster->GetNext(pCurrEntry, pNextEntry)
4736     Если (status < 0)
4737       Возвращает status
4740   Записывает в pCluster значение m_pSegment->GetNext(pCluster)
4742   Если (pCluster == NULL)
4743     Записывает в pNextEntry значение GetEOS()
4744     Возвращает 1
4747   Если (pCluster->EOS())
4748     Если (m_pSegment->DoneParsing())
4749       Записывает в pNextEntry значение GetEOS()
4750       Возвращает 1
4765     Записывает в pNextEntry значение NULL
4766     Возвращает E_BUFFER_NOT_FULL
4769   Записывает в status значение pCluster->GetFirst(pNextEntry)
4771   Если (status < 0)
4772     Возвращает status
4774   Если (pNextEntry == NULL)
4775     Переходит к следующей итерации — continue;
4777   Операция — ++i
4779   Если (i >= 100)
4780     Выходит из ближайшего цикла или switch — break;
4787 Записывает в pNextEntry значение GetEOS()
4788 Возвращает 1
```

<a id="sym-473364"></a>

## mkvparser::Track::VetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4791 · function

```
bool mkvparser::Track::VetEntry(const BlockEntry * pBlockEntry) const
```

AST · строки 4791–4806

```
4792 Вызывает assert(pBlockEntry)
4793 Объявляет — const Block* const pBlock = pBlockEntry->GetBlock();
4794 Вызывает assert(pBlock)
4795 Вызывает assert(pBlock->GetTrackNumber() == m_info.number)
4796 Если (!pBlock || pBlock->GetTrackNumber() != m_info.number)
4797   Возвращает false
4805 Возвращает true
```

<a id="sym-473365"></a>

## mkvparser::Track::Seek

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4808 · function

```
long mkvparser::Track::Seek(long long time_ns,const BlockEntry * & pResult) const
```

AST · строки 4808–4885

```
4809 Объявляет — const long status = GetFirst(pResult);
4811 Если (status < 0)
4812   Возвращает status
4814 Вызывает assert(pResult)
4816 Если (pResult->EOS())
4817   Возвращает 0
4819 Объявляет — const Cluster* pCluster = pResult->GetCluster();
4820 Вызывает assert(pCluster)
4821 Вызывает assert(pCluster->GetIndex() >= 0)
4823 Если (time_ns <= pResult->GetBlock()->GetTime(pCluster))
4824   Возвращает 0
4826 Объявляет — Cluster** const clusters = m_pSegment->m_clusters;
4827 Вызывает assert(clusters)
4829 Объявляет — const long count = m_pSegment->GetCount();
4830 Вызывает assert(count > 0)
4832 Объявляет — Cluster** const i = clusters + pCluster->GetIndex();
4833 Вызывает assert(i)
4834 Вызывает assert(*i == pCluster)
4835 Вызывает assert(pCluster->GetTime() <= time_ns)
4837 Объявляет — Cluster** const j = clusters + count;
4839 Объявляет — Cluster** lo = i;
4840 Объявляет — Cluster** hi = j;
4842 Цикл с условием — while (lo < hi)
4848   Объявляет — Cluster** const mid = lo + (hi - lo) / 2;
4849   Вызывает assert(mid < hi)
4851   Записывает в pCluster значение *mid
4852   Вызывает assert(pCluster)
4853   Вызывает assert(pCluster->GetIndex() >= 0)
4854   Вызывает assert(pCluster->GetIndex() == long(mid - m_pSegment->m_clusters))
4856   Объявляет — const long long t = pCluster->GetTime();
4858   Если (t <= time_ns)
4859     Записывает в lo значение mid + 1
4860   Иначе
4861     Записывает в hi значение mid
4863   Вызывает assert(lo <= hi)
4866 Вызывает assert(lo == hi)
4867 Вызывает assert(lo > i)
4868 Вызывает assert(lo <= j)
4870 Цикл с условием — while (lo > i)
4871   Записывает в pCluster значение *--lo
4872   Вызывает assert(pCluster)
4873   Вызывает assert(pCluster->GetTime() <= time_ns)
4875   Записывает в pResult значение pCluster->GetEntry(this)
4877   Если ((pResult != 0) && !pResult->EOS())
4878     Возвращает 0
4883 Записывает в pResult значение GetEOS()
4884 Возвращает 0
```

<a id="sym-473366"></a>

## mkvparser::Track::GetContentEncodingByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4887 · function

```
const ContentEncoding * mkvparser::Track::GetContentEncodingByIndex(unsigned long idx) const
```

AST · строки 4887–4897

```
4889 Объявляет — const ptrdiff_t count = content_encoding_entries_end_ - content_encoding_entries_;
4891 Вызывает assert(count >= 0)
4893 Если (idx >= static_cast<unsigned long>(count))
4894   Возвращает NULL
4896 Возвращает content_encoding_entries_[idx]
```

<a id="sym-473367"></a>

## mkvparser::Track::GetContentEncodingCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4899 · function

```
unsigned long mkvparser::Track::GetContentEncodingCount() const
```

AST · строки 4899–4905

```
4900 Объявляет — const ptrdiff_t count = content_encoding_entries_end_ - content_encoding_entries_;
4902 Вызывает assert(count >= 0)
4904 Возвращает static_cast<unsigned long>(count)
```

<a id="sym-473368"></a>

## mkvparser::Track::ParseContentEncodingsEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4907 · function

```
long mkvparser::Track::ParseContentEncodingsEntry(long long start,long long size)
```

AST с фрагментами · строки 4907–4972

```
4908 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
4909 Вызывает assert(pReader)
4911 Объявляет — long long pos = start;
4912 Объявляет — const long long stop = start + size;
4915 Объявляет — int count = 0;
4916 Цикл с условием — while (pos < stop)
4917   Объявляет — long long id, size;
4918   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
4919   Если (status < 0)
4920     Возвращает status
4923   Если (id == mkvmuxer::kMkvContentEncoding)
4924     Операция — ++count
4926   Обновляет pos операцией += с size
4927   Если (pos > stop)
4928     Возвращает E_FILE_FORMAT_INVALID
4931 Если (count <= 0)
4932   Возвращает -1
4934 Записывает в content_encoding_entries_ значение new (std::nothrow) ContentEncoding
4935 Если (!content_encoding_entries_)
4936   Возвращает -1
4938 Записывает в content_encoding_entries_end_ значение content_encoding_entries_
4940 Записывает в pos значение start
4941 Цикл с условием — while (pos < stop)
4942   Объявляет — long long id, size;
4943   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
4944   Если (status < 0)
4945     Возвращает status
4948   Если (id == mkvmuxer::kMkvContentEncoding)
4949     Объявляет — ContentEncoding* const content_encoding = new (std::nothrow) ContentEncoding();
4951     Если (!content_encoding)
4952       Возвращает -1
4954     Записывает в status значение content_encoding->ParseContentEncodingEntry(pos, size, pReader)
4955     Если (status)
4956       Операция — delete content_encoding
4957       Возвращает status
4960     Записывает в *content_encoding_entries_end_++ значение content_encoding
4963   Обновляет pos операцией += с size
4964   Если (pos > stop)
4965     Возвращает E_FILE_FORMAT_INVALID
4968 Если (pos != stop)
4969   Возвращает E_FILE_FORMAT_INVALID
4971 Возвращает 0
```

<a id="sym-473369"></a>

## mkvparser::Track::EOSBlock::EOSBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4974 · function

```
mkvparser::Track::EOSBlock::EOSBlock()
```

Границы Ctags · строки 4974–4974

```
4974 Пустое тело функции.
```

<a id="sym-473370"></a>

## mkvparser::Track::EOSBlock::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4976 · function

```
BlockEntry::Kind mkvparser::Track::EOSBlock::GetKind() const
```

Границы Ctags · строки 4976–4976

```
4976 Возвращает kBlockEOS
```

<a id="sym-473371"></a>

## mkvparser::Track::EOSBlock::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4978 · function

```
const Block * mkvparser::Track::EOSBlock::GetBlock() const
```

Границы Ctags · строки 4978–4978

```
4978 Возвращает NULL
```

<a id="sym-473372"></a>

## mkvparser::VideoTrack::VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4980 · function

```
mkvparser::VideoTrack::VideoTrack(Segment * pSegment,long long element_start,long long element_size)
```

AST · строки 4980–4982

```
4982 Инициализирует — : Track(pSegment, element_start, element_size)
4982 Пустое тело функции.
```

<a id="sym-473373"></a>

## mkvparser::VideoTrack::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 4984 · function

```
long mkvparser::VideoTrack::Parse(Segment * pSegment,const Info & info,long long element_start,long long element_size,VideoTrack * & pResult)
```

AST · строки 4984–5092

```
4987 Если (pResult)
4988   Возвращает -1
4990 Если (info.type != Track::kVideo)
4991   Возвращает -1
4993 Объявляет — long long width = 0;
4994 Объявляет — long long height = 0;
4995 Объявляет — long long display_width = 0;
4996 Объявляет — long long display_height = 0;
4997 Объявляет — long long display_unit = 0;
4998 Объявляет — long long stereo_mode = 0;
5000 Объявляет — double rate = 0.0;
5002 Объявляет — IMkvReader* const pReader = pSegment->m_pReader;
5004 Объявляет — const Settings& s = info.settings;
5005 Вызывает assert(s.start >= 0)
5006 Вызывает assert(s.size >= 0)
5008 Объявляет — long long pos = s.start;
5009 Вызывает assert(pos >= 0)
5011 Объявляет — const long long stop = pos + s.size;
5013 Цикл с условием — while (pos < stop)
5014   Объявляет — long long id, size;
5016   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
5018   Если (status < 0)
5019     Возвращает status
5021   Если (id == mkvmuxer::kMkvPixelWidth)
5022     Записывает в width значение UnserializeUInt(pReader, pos, size)
5024     Если (width <= 0)
5025       Возвращает E_FILE_FORMAT_INVALID
5026   Иначе
5026     Если (id == mkvmuxer::kMkvPixelHeight)
5027       Записывает в height значение UnserializeUInt(pReader, pos, size)
5029       Если (height <= 0)
5030         Возвращает E_FILE_FORMAT_INVALID
5031     Иначе
5031       Если (id == mkvmuxer::kMkvDisplayWidth)
5032         Записывает в display_width значение UnserializeUInt(pReader, pos, size)
5034         Если (display_width <= 0)
5035           Возвращает E_FILE_FORMAT_INVALID
5036       Иначе
5036         Если (id == mkvmuxer::kMkvDisplayHeight)
5037           Записывает в display_height значение UnserializeUInt(pReader, pos, size)
5039           Если (display_height <= 0)
5040             Возвращает E_FILE_FORMAT_INVALID
5041         Иначе
5041           Если (id == mkvmuxer::kMkvDisplayUnit)
5042             Записывает в display_unit значение UnserializeUInt(pReader, pos, size)
5044             Если (display_unit < 0)
5045               Возвращает E_FILE_FORMAT_INVALID
5046           Иначе
5046             Если (id == mkvmuxer::kMkvStereoMode)
5047               Записывает в stereo_mode значение UnserializeUInt(pReader, pos, size)
5049               Если (stereo_mode < 0)
5050                 Возвращает E_FILE_FORMAT_INVALID
5051             Иначе
5051               Если (id == mkvmuxer::kMkvFrameRate)
5052                 Объявляет — const long status = UnserializeFloat(pReader, pos, size, rate);
5054                 Если (status < 0)
5055                   Возвращает status
5057                 Если (rate <= 0)
5058                   Возвращает E_FILE_FORMAT_INVALID
5061   Обновляет pos операцией += с size
5062   Если (pos > stop)
5063     Возвращает E_FILE_FORMAT_INVALID
5066 Если (pos != stop)
5067   Возвращает E_FILE_FORMAT_INVALID
5069 Объявляет — VideoTrack* const pTrack = new (std::nothrow) VideoTrack(pSegment, element_start, element_size);
5072 Если (pTrack == NULL)
5073   Возвращает -1
5075 Объявляет — const int status = info.Copy(pTrack->m_info);
5077 Если (status)
5078   Операция — delete pTrack
5079   Возвращает status
5082 Записывает в pTrack->m_width значение width
5083 Записывает в pTrack->m_height значение height
5084 Записывает в pTrack->m_display_width значение display_width
5085 Записывает в pTrack->m_display_height значение display_height
5086 Записывает в pTrack->m_display_unit значение display_unit
5087 Записывает в pTrack->m_stereo_mode значение stereo_mode
5088 Записывает в pTrack->m_rate значение rate
5090 Записывает в pResult значение pTrack
5091 Возвращает 0
```

<a id="sym-473374"></a>

## mkvparser::VideoTrack::VetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5094 · function

```
bool mkvparser::VideoTrack::VetEntry(const BlockEntry * pBlockEntry) const
```

AST · строки 5094–5096

```
5095 Возвращает Track::VetEntry(pBlockEntry) && pBlockEntry->GetBlock()->IsKey()
```

<a id="sym-473375"></a>

## mkvparser::VideoTrack::Seek

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5098 · function

```
long mkvparser::VideoTrack::Seek(long long time_ns,const BlockEntry * & pResult) const
```

AST · строки 5098–5185

```
5099 Объявляет — const long status = GetFirst(pResult);
5101 Если (status < 0)
5102   Возвращает status
5104 Вызывает assert(pResult)
5106 Если (pResult->EOS())
5107   Возвращает 0
5109 Объявляет — const Cluster* pCluster = pResult->GetCluster();
5110 Вызывает assert(pCluster)
5111 Вызывает assert(pCluster->GetIndex() >= 0)
5113 Если (time_ns <= pResult->GetBlock()->GetTime(pCluster))
5114   Возвращает 0
5116 Объявляет — Cluster** const clusters = m_pSegment->m_clusters;
5117 Вызывает assert(clusters)
5119 Объявляет — const long count = m_pSegment->GetCount();
5120 Вызывает assert(count > 0)
5122 Объявляет — Cluster** const i = clusters + pCluster->GetIndex();
5123 Вызывает assert(i)
5124 Вызывает assert(*i == pCluster)
5125 Вызывает assert(pCluster->GetTime() <= time_ns)
5127 Объявляет — Cluster** const j = clusters + count;
5129 Объявляет — Cluster** lo = i;
5130 Объявляет — Cluster** hi = j;
5132 Цикл с условием — while (lo < hi)
5138   Объявляет — Cluster** const mid = lo + (hi - lo) / 2;
5139   Вызывает assert(mid < hi)
5141   Записывает в pCluster значение *mid
5142   Вызывает assert(pCluster)
5143   Вызывает assert(pCluster->GetIndex() >= 0)
5144   Вызывает assert(pCluster->GetIndex() == long(mid - m_pSegment->m_clusters))
5146   Объявляет — const long long t = pCluster->GetTime();
5148   Если (t <= time_ns)
5149     Записывает в lo значение mid + 1
5150   Иначе
5151     Записывает в hi значение mid
5153   Вызывает assert(lo <= hi)
5156 Вызывает assert(lo == hi)
5157 Вызывает assert(lo > i)
5158 Вызывает assert(lo <= j)
5160 Записывает в pCluster значение *--lo
5161 Вызывает assert(pCluster)
5162 Вызывает assert(pCluster->GetTime() <= time_ns)
5164 Записывает в pResult значение pCluster->GetEntry(this, time_ns)
5166 Если ((pResult != 0) && !pResult->EOS())
5167   Возвращает 0
5169 Цикл с условием — while (lo != i)
5170   Записывает в pCluster значение *--lo
5171   Вызывает assert(pCluster)
5172   Вызывает assert(pCluster->GetTime() <= time_ns)
5174   Записывает в pResult значение pCluster->GetEntry(this, time_ns)
5176   Если ((pResult != 0) && !pResult->EOS())
5177     Возвращает 0
5183 Записывает в pResult значение GetEOS()
5184 Возвращает 0
```

<a id="sym-473376"></a>

## mkvparser::VideoTrack::GetWidth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5187 · function

```
long long mkvparser::VideoTrack::GetWidth() const
```

AST · строки 5187–5187

```
5187 Возвращает m_width
```

<a id="sym-473377"></a>

## mkvparser::VideoTrack::GetHeight

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5189 · function

```
long long mkvparser::VideoTrack::GetHeight() const
```

AST · строки 5189–5189

```
5189 Возвращает m_height
```

<a id="sym-473378"></a>

## mkvparser::VideoTrack::GetDisplayWidth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5191 · function

```
long long mkvparser::VideoTrack::GetDisplayWidth() const
```

AST · строки 5191–5193

```
5192 Возвращает m_display_width > 0 ? m_display_width : GetWidth()
```

<a id="sym-473379"></a>

## mkvparser::VideoTrack::GetDisplayHeight

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5195 · function

```
long long mkvparser::VideoTrack::GetDisplayHeight() const
```

AST · строки 5195–5197

```
5196 Возвращает m_display_height > 0 ? m_display_height : GetHeight()
```

<a id="sym-473380"></a>

## mkvparser::VideoTrack::GetDisplayUnit

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5199 · function

```
long long mkvparser::VideoTrack::GetDisplayUnit() const
```

AST · строки 5199–5199

```
5199 Возвращает m_display_unit
```

<a id="sym-473381"></a>

## mkvparser::VideoTrack::GetStereoMode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5201 · function

```
long long mkvparser::VideoTrack::GetStereoMode() const
```

AST · строки 5201–5201

```
5201 Возвращает m_stereo_mode
```

<a id="sym-473382"></a>

## mkvparser::VideoTrack::GetFrameRate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5203 · function

```
double mkvparser::VideoTrack::GetFrameRate() const
```

AST · строки 5203–5203

```
5203 Возвращает m_rate
```

<a id="sym-473383"></a>

## mkvparser::AudioTrack::AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5205 · function

```
mkvparser::AudioTrack::AudioTrack(Segment * pSegment,long long element_start,long long element_size)
```

AST · строки 5205–5207

```
5207 Инициализирует — : Track(pSegment, element_start, element_size)
5207 Пустое тело функции.
```

<a id="sym-473384"></a>

## mkvparser::AudioTrack::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5209 · function

```
long mkvparser::AudioTrack::Parse(Segment * pSegment,const Info & info,long long element_start,long long element_size,AudioTrack * & pResult)
```

AST · строки 5209–5288

```
5212 Если (pResult)
5213   Возвращает -1
5215 Если (info.type != Track::kAudio)
5216   Возвращает -1
5218 Объявляет — IMkvReader* const pReader = pSegment->m_pReader;
5220 Объявляет — const Settings& s = info.settings;
5221 Вызывает assert(s.start >= 0)
5222 Вызывает assert(s.size >= 0)
5224 Объявляет — long long pos = s.start;
5225 Вызывает assert(pos >= 0)
5227 Объявляет — const long long stop = pos + s.size;
5229 Объявляет — double rate = 8000.0;
5230 Объявляет — long long channels = 1;
5231 Объявляет — long long bit_depth = 0;
5233 Цикл с условием — while (pos < stop)
5234   Объявляет — long long id, size;
5236   Объявляет — long status = ParseElementHeader(pReader, pos, stop, id, size);
5238   Если (status < 0)
5239     Возвращает status
5241   Если (id == mkvmuxer::kMkvSamplingFrequency)
5242     Записывает в status значение UnserializeFloat(pReader, pos, size, rate)
5244     Если (status < 0)
5245       Возвращает status
5247     Если (rate <= 0)
5248       Возвращает E_FILE_FORMAT_INVALID
5249   Иначе
5249     Если (id == mkvmuxer::kMkvChannels)
5250       Записывает в channels значение UnserializeUInt(pReader, pos, size)
5252       Если (channels <= 0)
5253         Возвращает E_FILE_FORMAT_INVALID
5254     Иначе
5254       Если (id == mkvmuxer::kMkvBitDepth)
5255         Записывает в bit_depth значение UnserializeUInt(pReader, pos, size)
5257         Если (bit_depth <= 0)
5258           Возвращает E_FILE_FORMAT_INVALID
5261   Обновляет pos операцией += с size
5262   Если (pos > stop)
5263     Возвращает E_FILE_FORMAT_INVALID
5266 Если (pos != stop)
5267   Возвращает E_FILE_FORMAT_INVALID
5269 Объявляет — AudioTrack* const pTrack = new (std::nothrow) AudioTrack(pSegment, element_start, element_size);
5272 Если (pTrack == NULL)
5273   Возвращает -1
5275 Объявляет — const int status = info.Copy(pTrack->m_info);
5277 Если (status)
5278   Операция — delete pTrack
5279   Возвращает status
5282 Записывает в pTrack->m_rate значение rate
5283 Записывает в pTrack->m_channels значение channels
5284 Записывает в pTrack->m_bitDepth значение bit_depth
5286 Записывает в pResult значение pTrack
5287 Возвращает 0
```

<a id="sym-473385"></a>

## mkvparser::AudioTrack::GetSamplingRate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5290 · function

```
double mkvparser::AudioTrack::GetSamplingRate() const
```

AST · строки 5290–5290

```
5290 Возвращает m_rate
```

<a id="sym-473386"></a>

## mkvparser::AudioTrack::GetChannels

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5292 · function

```
long long mkvparser::AudioTrack::GetChannels() const
```

AST · строки 5292–5292

```
5292 Возвращает m_channels
```

<a id="sym-473387"></a>

## mkvparser::AudioTrack::GetBitDepth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5294 · function

```
long long mkvparser::AudioTrack::GetBitDepth() const
```

AST · строки 5294–5294

```
5294 Возвращает m_bitDepth
```

<a id="sym-473388"></a>

## mkvparser::Tracks::Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5296 · function

```
mkvparser::Tracks::Tracks(Segment * pSegment,long long start,long long size_,long long element_start,long long element_size)
```

AST · строки 5296–5304

```
5298 Инициализирует — : m_pSegment(pSegment), m_start(start), m_size(size_), m_element_start(element_start), m_element_size(element_size), m_trackEntries(NULL), m_trackEntriesEnd(NULL)
5304 Пустое тело функции.
```

<a id="sym-473389"></a>

## mkvparser::Tracks::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5306 · function

```
long mkvparser::Tracks::Parse()
```

AST с фрагментами · строки 5306–5391

```
5307 Вызывает assert(m_trackEntries == NULL)
5308 Вызывает assert(m_trackEntriesEnd == NULL)
5310 Объявляет — const long long stop = m_start + m_size;
5311 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
5313 Объявляет — int count = 0;
5314 Объявляет — long long pos = m_start;
5316 Цикл с условием — while (pos < stop)
5317   Объявляет — long long id, size;
5319   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, size);
5321   Если (status < 0)
5322     Возвращает status
5324   Если (size == 0)
5325     Переходит к следующей итерации — continue;
5327   Если (id == mkvmuxer::kMkvTrackEntry)
5328     Операция — ++count
5330   Обновляет pos операцией += с size
5331   Если (pos > stop)
5332     Возвращает E_FILE_FORMAT_INVALID
5335 Если (pos != stop)
5336   Возвращает E_FILE_FORMAT_INVALID
5338 Если (count <= 0)
5339   Возвращает 0
5341 Записывает в m_trackEntries значение new (std::nothrow) Track
5343 Если (m_trackEntries == NULL)
5344   Возвращает -1
5346 Записывает в m_trackEntriesEnd значение m_trackEntries
5348 Записывает в pos значение m_start
5350 Цикл с условием — while (pos < stop)
5351   Объявляет — const long long element_start = pos;
5353   Объявляет — long long id, payload_size;
5355   Объявляет — const long status = ParseElementHeader(pReader, pos, stop, id, payload_size);
5358   Если (status < 0)
5359     Возвращает status
5361   Если (payload_size == 0)
5362     Переходит к следующей итерации — continue;
5364   Объявляет — const long long payload_stop = pos + payload_size;
5365   Вызывает assert(payload_stop <= stop)
5367   Объявляет — const long long element_size = payload_stop - element_start;
5369   Если (id == mkvmuxer::kMkvTrackEntry)
5370     Объявляет — Track*& pTrack = *m_trackEntriesEnd;
5371     Записывает в pTrack значение NULL
5373     Объявляет — const long status = ParseTrackEntry(pos, payload_size, element_start, element_size, pTrack);
5375     Если (status)
5376       Возвращает status
5378     Если (pTrack)
5379       Операция — ++m_trackEntriesEnd
5382   Записывает в pos значение payload_stop
5383   Если (pos > stop)
5384     Возвращает E_FILE_FORMAT_INVALID
5387 Если (pos != stop)
5388   Возвращает E_FILE_FORMAT_INVALID
5390 Возвращает 0
```

<a id="sym-473390"></a>

## mkvparser::Tracks::GetTracksCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5393 · function

```
unsigned long mkvparser::Tracks::GetTracksCount() const
```

AST · строки 5393–5398

```
5394 Объявляет — const ptrdiff_t result = m_trackEntriesEnd - m_trackEntries;
5395 Вызывает assert(result >= 0)
5397 Возвращает static_cast<unsigned long>(result)
```

<a id="sym-473391"></a>

## mkvparser::Tracks::ParseTrackEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5400 · function

```
long mkvparser::Tracks::ParseTrackEntry(long long track_start,long long track_size,long long element_start,long long element_size,Track * & pResult) const
```

AST · строки 5400–5644

```
5403 Если (pResult)
5404   Возвращает -1
5406 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
5408 Объявляет — long long pos = track_start;
5409 Объявляет — const long long track_stop = track_start + track_size;
5411 Объявляет — Track::Info info;
5413 Записывает в info.type значение 0
5414 Записывает в info.number значение 0
5415 Записывает в info.uid значение 0
5416 Записывает в info.defaultDuration значение 0
5418 Объявляет — Track::Settings v;
5419 Записывает в v.start значение -1
5420 Записывает в v.size значение -1
5422 Объявляет — Track::Settings a;
5423 Записывает в a.start значение -1
5424 Записывает в a.size значение -1
5426 Объявляет — Track::Settings e;
5427 Записывает в e.start значение -1
5428 Записывает в e.size значение -1
5430 Объявляет — long long lacing = 1;
5432 Цикл с условием — while (pos < track_stop)
5433   Объявляет — long long id, size;
5435   Объявляет — const long status = ParseElementHeader(pReader, pos, track_stop, id, size);
5437   Если (status < 0)
5438     Возвращает status
5440   Если (size < 0)
5441     Возвращает E_FILE_FORMAT_INVALID
5443   Объявляет — const long long start = pos;
5445   Если (id == mkvmuxer::kMkvVideo)
5446     Записывает в v.start значение start
5447     Записывает в v.size значение size
5448   Иначе
5448     Если (id == mkvmuxer::kMkvAudio)
5449       Записывает в a.start значение start
5450       Записывает в a.size значение size
5451     Иначе
5451       Если (id == mkvmuxer::kMkvContentEncodings)
5452         Записывает в e.start значение start
5453         Записывает в e.size значение size
5454       Иначе
5454         Если (id == mkvmuxer::kMkvTrackUID)
5455           Если (size > 8)
5456             Возвращает E_FILE_FORMAT_INVALID
5458           Записывает в info.uid значение 0
5460           Объявляет — long long pos_ = start;
5461           Объявляет — const long long pos_end = start + size;
5463           Цикл с условием — while (pos_ != pos_end)
5464             Объявляет — unsigned char b;
5466             Объявляет — const int status = pReader->Read(pos_, 1, &b);
5468             Если (status)
5469               Возвращает status
5471             Обновляет info.uid операцией <<= с 8
5472             Обновляет info.uid операцией |= с b
5474             Операция — ++pos_
5476         Иначе
5476           Если (id == mkvmuxer::kMkvTrackNumber)
5477             Объявляет — const long long num = UnserializeUInt(pReader, pos, size);
5479             Если ((num <= 0) || (num > 127))
5480               Возвращает E_FILE_FORMAT_INVALID
5482             Записывает в info.number значение static_cast<long>(num)
5483           Иначе
5483             Если (id == mkvmuxer::kMkvTrackType)
5484               Объявляет — const long long type = UnserializeUInt(pReader, pos, size);
5486               Если ((type <= 0) || (type > 254))
5487                 Возвращает E_FILE_FORMAT_INVALID
5489               Записывает в info.type значение static_cast<long>(type)
5490             Иначе
5490               Если (id == mkvmuxer::kMkvName)
5491                 Объявляет — const long status = UnserializeString(pReader, pos, size, info.nameAsUTF8);
5494                 Если (status)
5495                   Возвращает status
5496               Иначе
5496                 Если (id == mkvmuxer::kMkvLanguage)
5497                   Объявляет — const long status = UnserializeString(pReader, pos, size, info.language);
5499                   Если (status)
5500                     Возвращает status
5501                 Иначе
5501                   Если (id == mkvmuxer::kMkvDefaultDuration)
5502                     Объявляет — const long long duration = UnserializeUInt(pReader, pos, size);
5504                     Если (duration < 0)
5505                       Возвращает E_FILE_FORMAT_INVALID
5507                     Записывает в info.defaultDuration значение static_cast<unsigned long long>(duration)
5508                   Иначе
5508                     Если (id == mkvmuxer::kMkvCodecID)
5509                       Объявляет — const long status = UnserializeString(pReader, pos, size, info.codecId);
5511                       Если (status)
5512                         Возвращает status
5513                     Иначе
5513                       Если (id == mkvmuxer::kMkvFlagLacing)
5514                         Записывает в lacing значение UnserializeUInt(pReader, pos, size)
5516                         Если ((lacing < 0) || (lacing > 1))
5517                           Возвращает E_FILE_FORMAT_INVALID
5518                       Иначе
5518                         Если (id == mkvmuxer::kMkvCodecPrivate)
5519                           Операция — delete[] info.codecPrivate
5520                           Записывает в info.codecPrivate значение NULL
5521                           Записывает в info.codecPrivateSize значение 0
5523                           Объявляет — const size_t buflen = static_cast<size_t>(size);
5525                           Если (buflen)
5526                             Объявляет — unsigned char* buf = SafeArrayAlloc<unsigned char>(1, buflen);
5528                             Если (buf == NULL)
5529                               Возвращает -1
5531                             Объявляет — const int status = pReader->Read(pos, static_cast<long>(buflen), buf);
5533                             Если (status)
5534                               Операция — delete[] buf
5535                               Возвращает status
5538                             Записывает в info.codecPrivate значение buf
5539                             Записывает в info.codecPrivateSize значение buflen
5541                         Иначе
5541                           Если (id == mkvmuxer::kMkvCodecName)
5542                             Объявляет — const long status = UnserializeString(pReader, pos, size, info.codecNameAsUTF8);
5545                             Если (status)
5546                               Возвращает status
5547                           Иначе
5547                             Если (id == mkvmuxer::kMkvCodecDelay)
5548                               Записывает в info.codecDelay значение UnserializeUInt(pReader, pos, size)
5549                             Иначе
5549                               Если (id == mkvmuxer::kMkvSeekPreRoll)
5550                                 Записывает в info.seekPreRoll значение UnserializeUInt(pReader, pos, size)
5553   Обновляет pos операцией += с size
5554   Если (pos > track_stop)
5555     Возвращает E_FILE_FORMAT_INVALID
5558 Если (pos != track_stop)
5559   Возвращает E_FILE_FORMAT_INVALID
5561 Если (info.number <= 0)
5562   Возвращает E_FILE_FORMAT_INVALID
5564 Если (GetTrackByNumber(info.number))
5565   Возвращает E_FILE_FORMAT_INVALID
5567 Если (info.type <= 0)
5568   Возвращает E_FILE_FORMAT_INVALID
5570 Записывает в info.lacing значение (lacing > 0) ? true : false
5572 Если (info.type == Track::kVideo)
5573   Если (v.start < 0)
5574     Возвращает E_FILE_FORMAT_INVALID
5576   Если (a.start >= 0)
5577     Возвращает E_FILE_FORMAT_INVALID
5579   Записывает в info.settings значение v
5581   Объявляет — VideoTrack* pTrack = NULL;
5583   Объявляет — const long status = VideoTrack::Parse(m_pSegment, info, element_start, element_size, pTrack);
5586   Если (status)
5587     Возвращает status
5589   Записывает в pResult значение pTrack
5590   Вызывает assert(pResult)
5592   Если (e.start >= 0)
5593     Вызывает pResult->ParseContentEncodingsEntry(e.start, e.size)
5594 Иначе
5594   Если (info.type == Track::kAudio)
5595     Если (a.start < 0)
5596       Возвращает E_FILE_FORMAT_INVALID
5598     Если (v.start >= 0)
5599       Возвращает E_FILE_FORMAT_INVALID
5601     Записывает в info.settings значение a
5603     Объявляет — AudioTrack* pTrack = NULL;
5605     Объявляет — const long status = AudioTrack::Parse(m_pSegment, info, element_start, element_size, pTrack);
5608     Если (status)
5609       Возвращает status
5611     Записывает в pResult значение pTrack
5612     Вызывает assert(pResult)
5614     Если (e.start >= 0)
5615       Вызывает pResult->ParseContentEncodingsEntry(e.start, e.size)
5616   Иначе
5619     Если (a.start >= 0)
5620       Возвращает E_FILE_FORMAT_INVALID
5622     Если (v.start >= 0)
5623       Возвращает E_FILE_FORMAT_INVALID
5625     Если (info.type == Track::kMetadata && e.start >= 0)
5626       Возвращает E_FILE_FORMAT_INVALID
5628     Записывает в info.settings.start значение -1
5629     Записывает в info.settings.size значение 0
5631     Объявляет — Track* pTrack = NULL;
5633     Объявляет — const long status = Track::Create(m_pSegment, info, element_start, element_size, pTrack);
5636     Если (status)
5637       Возвращает status
5639     Записывает в pResult значение pTrack
5640     Вызывает assert(pResult)
5643 Возвращает 0
```

<a id="sym-473392"></a>

## mkvparser::Tracks::~Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5646 · function

```
mkvparser::Tracks::~Tracks()
```

AST · строки 5646–5656

```
5647 Объявляет — Track** i = m_trackEntries;
5648 Объявляет — Track** const j = m_trackEntriesEnd;
5650 Цикл с условием — while (i != j)
5651   Объявляет — Track* const pTrack = *i++;
5652   Операция — delete pTrack
5655 Операция — delete[] m_trackEntries
```

<a id="sym-473393"></a>

## mkvparser::Tracks::GetTrackByNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5658 · function

```
const Track * mkvparser::Tracks::GetTrackByNumber(long tn) const
```

AST · строки 5658–5676

```
5659 Если (tn < 0)
5660   Возвращает NULL
5662 Объявляет — Track** i = m_trackEntries;
5663 Объявляет — Track** const j = m_trackEntriesEnd;
5665 Цикл с условием — while (i != j)
5666   Объявляет — Track* const pTrack = *i++;
5668   Если (pTrack == NULL)
5669     Переходит к следующей итерации — continue;
5671   Если (tn == pTrack->GetNumber())
5672     Возвращает pTrack
5675 Возвращает NULL
```

<a id="sym-473394"></a>

## mkvparser::Tracks::GetTrackByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5678 · function

```
const Track * mkvparser::Tracks::GetTrackByIndex(unsigned long idx) const
```

AST · строки 5678–5685

```
5679 Объявляет — const ptrdiff_t count = m_trackEntriesEnd - m_trackEntries;
5681 Если (idx >= static_cast<unsigned long>(count))
5682   Возвращает NULL
5684 Возвращает m_trackEntries[idx]
```

<a id="sym-473395"></a>

## mkvparser::Cluster::Load

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5687 · function

```
long mkvparser::Cluster::Load(long long & pos,long & len) const
```

AST · строки 5687–5910

```
5688 Если (m_pSegment == NULL)
5689   Возвращает E_PARSE_FAILED
5691 Если (m_timecode >= 0)
5692   Возвращает 0
5694 Если (m_pos != m_element_start || m_element_size >= 0)
5695   Возвращает E_PARSE_FAILED
5697 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
5698 Объявляет — long long total, avail;
5699 Объявляет — const int status = pReader->Length(&total, &avail);
5701 Если (status < 0)
5702   Возвращает status
5704 Если (total >= 0 && (avail > total || m_pos > total))
5705   Возвращает E_FILE_FORMAT_INVALID
5707 Записывает в pos значение m_pos
5709 Объявляет — long long cluster_size = -1;
5711 Если ((pos + 1) > avail)
5712   Записывает в len значение 1
5713   Возвращает E_BUFFER_NOT_FULL
5716 Объявляет — long long result = GetUIntLength(pReader, pos, len);
5718 Если (result < 0)
5719   Возвращает static_cast<long>(result)
5721 Если (result > 0)
5722   Возвращает E_BUFFER_NOT_FULL
5724 Если ((pos + len) > avail)
5725   Возвращает E_BUFFER_NOT_FULL
5727 Объявляет — const long long id_ = ReadID(pReader, pos, len);
5729 Если (id_ < 0)
5730   Возвращает static_cast<long>(id_)
5732 Если (id_ != mkvmuxer::kMkvCluster)
5733   Возвращает E_FILE_FORMAT_INVALID
5735 Обновляет pos операцией += с len
5739 Если ((pos + 1) > avail)
5740   Записывает в len значение 1
5741   Возвращает E_BUFFER_NOT_FULL
5744 Записывает в result значение GetUIntLength(pReader, pos, len)
5746 Если (result < 0)
5747   Возвращает static_cast<long>(result)
5749 Если (result > 0)
5750   Возвращает E_BUFFER_NOT_FULL
5752 Если ((pos + len) > avail)
5753   Возвращает E_BUFFER_NOT_FULL
5755 Объявляет — const long long size = ReadUInt(pReader, pos, len);
5757 Если (size < 0)
5758   Возвращает static_cast<long>(cluster_size)
5760 Если (size == 0)
5761   Возвращает E_FILE_FORMAT_INVALID
5763 Обновляет pos операцией += с len
5765 Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
5767 Если (size != unknown_size)
5768   Записывает в cluster_size значение size
5771 Объявляет — long long timecode = -1;
5772 Объявляет — long long new_pos = -1;
5773 Объявляет — bool bBlock = false;
5775 Объявляет — long long cluster_stop = (cluster_size < 0) ? -1 : pos + cluster_size;
5777 Цикл — for (;;)
5778   Если ((cluster_stop >= 0) && (pos >= cluster_stop))
5779     Выходит из ближайшего цикла или switch — break;
5783   Если ((pos + 1) > avail)
5784     Записывает в len значение 1
5785     Возвращает E_BUFFER_NOT_FULL
5788   Объявляет — long long result = GetUIntLength(pReader, pos, len);
5790   Если (result < 0)
5791     Возвращает static_cast<long>(result)
5793   Если (result > 0)
5794     Возвращает E_BUFFER_NOT_FULL
5796   Если ((cluster_stop >= 0) && ((pos + len) > cluster_stop))
5797     Возвращает E_FILE_FORMAT_INVALID
5799   Если ((pos + len) > avail)
5800     Возвращает E_BUFFER_NOT_FULL
5802   Объявляет — const long long id = ReadID(pReader, pos, len);
5804   Если (id < 0)
5805     Возвращает static_cast<long>(id)
5807   Если (id == 0)
5808     Возвращает E_FILE_FORMAT_INVALID
5814   Если (id == mkvmuxer::kMkvCluster)
5815     Выходит из ближайшего цикла или switch — break;
5817   Если (id == mkvmuxer::kMkvCues)
5818     Выходит из ближайшего цикла или switch — break;
5820   Обновляет pos операцией += с len
5824   Если ((pos + 1) > avail)
5825     Записывает в len значение 1
5826     Возвращает E_BUFFER_NOT_FULL
5829   Записывает в result значение GetUIntLength(pReader, pos, len)
5831   Если (result < 0)
5832     Возвращает static_cast<long>(result)
5834   Если (result > 0)
5835     Возвращает E_BUFFER_NOT_FULL
5837   Если ((cluster_stop >= 0) && ((pos + len) > cluster_stop))
5838     Возвращает E_FILE_FORMAT_INVALID
5840   Если ((pos + len) > avail)
5841     Возвращает E_BUFFER_NOT_FULL
5843   Объявляет — const long long size = ReadUInt(pReader, pos, len);
5845   Если (size < 0)
5846     Возвращает static_cast<long>(size)
5848   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
5850   Если (size == unknown_size)
5851     Возвращает E_FILE_FORMAT_INVALID
5853   Обновляет pos операцией += с len
5855   Если ((cluster_stop >= 0) && (pos > cluster_stop))
5856     Возвращает E_FILE_FORMAT_INVALID
5860   Если (size == 0)
5861     Переходит к следующей итерации — continue;
5863   Если ((cluster_stop >= 0) && ((pos + size) > cluster_stop))
5864     Возвращает E_FILE_FORMAT_INVALID
5866   Если (id == mkvmuxer::kMkvTimecode)
5867     Записывает в len значение static_cast<long>(size)
5869     Если ((pos + size) > avail)
5870       Возвращает E_BUFFER_NOT_FULL
5872     Записывает в timecode значение UnserializeUInt(pReader, pos, size)
5874     Если (timecode < 0)
5875       Возвращает static_cast<long>(timecode)
5877     Записывает в new_pos значение pos + size
5879     Если (bBlock)
5880       Выходит из ближайшего цикла или switch — break;
5881   Иначе
5881     Если (id == mkvmuxer::kMkvBlockGroup)
5882       Записывает в bBlock значение true
5883       Выходит из ближайшего цикла или switch — break;
5884     Иначе
5884       Если (id == mkvmuxer::kMkvSimpleBlock)
5885         Записывает в bBlock значение true
5886         Выходит из ближайшего цикла или switch — break;
5889   Обновляет pos операцией += с size
5890   Если (cluster_stop >= 0 && pos > cluster_stop)
5891     Возвращает E_FILE_FORMAT_INVALID
5894 Если (cluster_stop >= 0 && pos > cluster_stop)
5895   Возвращает E_FILE_FORMAT_INVALID
5897 Если (timecode < 0)
5898   Возвращает E_FILE_FORMAT_INVALID
5900 Если (!bBlock)
5901   Возвращает E_FILE_FORMAT_INVALID
5903 Записывает в m_pos значение new_pos
5904 Записывает в m_timecode значение timecode
5906 Если (cluster_size >= 0)
5907   Записывает в m_element_size значение cluster_stop - m_element_start
5909 Возвращает 0
```

<a id="sym-473396"></a>

## mkvparser::Cluster::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 5912 · function

```
long mkvparser::Cluster::Parse(long long & pos,long & len) const
```

AST · строки 5912–6101

```
5913 Объявляет — long status = Load(pos, len);
5915 Если (status < 0)
5916   Возвращает status
5918 Если (m_pos < m_element_start || m_timecode < 0)
5919   Возвращает E_PARSE_FAILED
5921 Объявляет — const long long cluster_stop = (m_element_size < 0) ? -1 : m_element_start + m_element_size;
5924 Если ((cluster_stop >= 0) && (m_pos >= cluster_stop))
5925   Возвращает 1
5927 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
5929 Объявляет — long long total, avail;
5931 Записывает в status значение pReader->Length(&total, &avail)
5933 Если (status < 0)
5934   Возвращает status
5936 Если (total >= 0 && avail > total)
5937   Возвращает E_FILE_FORMAT_INVALID
5939 Записывает в pos значение m_pos
5941 Цикл — for (;;)
5942   Если ((cluster_stop >= 0) && (pos >= cluster_stop))
5943     Выходит из ближайшего цикла или switch — break;
5945   Если ((total >= 0) && (pos >= total))
5946     Если (m_element_size < 0)
5947       Записывает в m_element_size значение pos - m_element_start
5949     Выходит из ближайшего цикла или switch — break;
5954   Если ((pos + 1) > avail)
5955     Записывает в len значение 1
5956     Возвращает E_BUFFER_NOT_FULL
5959   Объявляет — long long result = GetUIntLength(pReader, pos, len);
5961   Если (result < 0)
5962     Возвращает static_cast<long>(result)
5964   Если (result > 0)
5965     Возвращает E_BUFFER_NOT_FULL
5967   Если ((cluster_stop >= 0) && ((pos + len) > cluster_stop))
5968     Возвращает E_FILE_FORMAT_INVALID
5970   Если ((pos + len) > avail)
5971     Возвращает E_BUFFER_NOT_FULL
5973   Объявляет — const long long id = ReadID(pReader, pos, len);
5975   Если (id < 0)
5976     Возвращает E_FILE_FORMAT_INVALID
5982   Если ((id == mkvmuxer::kMkvCluster) || (id == mkvmuxer::kMkvCues))
5983     Если (m_element_size < 0)
5984       Записывает в m_element_size значение pos - m_element_start
5986     Выходит из ближайшего цикла или switch — break;
5989   Обновляет pos операцией += с len
5993   Если ((pos + 1) > avail)
5994     Записывает в len значение 1
5995     Возвращает E_BUFFER_NOT_FULL
5998   Записывает в result значение GetUIntLength(pReader, pos, len)
6000   Если (result < 0)
6001     Возвращает static_cast<long>(result)
6003   Если (result > 0)
6004     Возвращает E_BUFFER_NOT_FULL
6006   Если ((cluster_stop >= 0) && ((pos + len) > cluster_stop))
6007     Возвращает E_FILE_FORMAT_INVALID
6009   Если ((pos + len) > avail)
6010     Возвращает E_BUFFER_NOT_FULL
6012   Объявляет — const long long size = ReadUInt(pReader, pos, len);
6014   Если (size < 0)
6015     Возвращает static_cast<long>(size)
6017   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
6019   Если (size == unknown_size)
6020     Возвращает E_FILE_FORMAT_INVALID
6022   Обновляет pos операцией += с len
6024   Если ((cluster_stop >= 0) && (pos > cluster_stop))
6025     Возвращает E_FILE_FORMAT_INVALID
6029   Если (size == 0)
6030     Переходит к следующей итерации — continue;
6033   Объявляет — const long long block_stop = pos + size;
6035   Если (cluster_stop >= 0)
6036     Если (block_stop > cluster_stop)
6037       Если (id == mkvmuxer::kMkvBlockGroup || id == mkvmuxer::kMkvSimpleBlock)
6039         Возвращает E_FILE_FORMAT_INVALID
6042       Записывает в pos значение cluster_stop
6043       Выходит из ближайшего цикла или switch — break;
6045   Иначе
6045     Если ((total >= 0) && (block_stop > total))
6046       Записывает в m_element_size значение total - m_element_start
6047       Записывает в pos значение total
6048       Выходит из ближайшего цикла или switch — break;
6049     Иначе
6049       Если (block_stop > avail)
6050         Записывает в len значение static_cast<long>(size)
6051         Возвращает E_BUFFER_NOT_FULL
6054   Объявляет — Cluster* const this_ = const_cast<Cluster*>(this);
6056   Если (id == mkvmuxer::kMkvBlockGroup)
6057     Возвращает this_->ParseBlockGroup(size, pos, len)
6059   Если (id == mkvmuxer::kMkvSimpleBlock)
6060     Возвращает this_->ParseSimpleBlock(size, pos, len)
6062   Обновляет pos операцией += с size
6063   Если (cluster_stop >= 0 && pos > cluster_stop)
6064     Возвращает E_FILE_FORMAT_INVALID
6067 Если (m_element_size < 1)
6068   Возвращает E_FILE_FORMAT_INVALID
6070 Записывает в m_pos значение pos
6071 Если (cluster_stop >= 0 && m_pos > cluster_stop)
6072   Возвращает E_FILE_FORMAT_INVALID
6074 Если (m_entries_count > 0)
6075   Объявляет — const long idx = m_entries_count - 1;
6077   Объявляет — const BlockEntry* const pLast = m_entries[idx];
6078   Если (pLast == NULL)
6079     Возвращает E_PARSE_FAILED
6081   Объявляет — const Block* const pBlock = pLast->GetBlock();
6082   Если (pBlock == NULL)
6083     Возвращает E_PARSE_FAILED
6085   Объявляет — const long long start = pBlock->m_start;
6087   Если ((total >= 0) && (start > total))
6088     Возвращает E_PARSE_FAILED
6090   Объявляет — const long long size = pBlock->m_size;
6092   Объявляет — const long long stop = start + size;
6093   Если (cluster_stop >= 0 && stop > cluster_stop)
6094     Возвращает E_FILE_FORMAT_INVALID
6096   Если ((total >= 0) && (stop > total))
6097     Возвращает E_PARSE_FAILED
6100 Возвращает 1
```

<a id="sym-473397"></a>

## mkvparser::Cluster::ParseSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6103 · function

```
long mkvparser::Cluster::ParseSimpleBlock(long long block_size,long long & pos,long & len)
```

AST · строки 6103–6200

```
6105 Объявляет — const long long block_start = pos;
6106 Объявляет — const long long block_stop = pos + block_size;
6108 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
6110 Объявляет — long long total, avail;
6112 Объявляет — long status = pReader->Length(&total, &avail);
6114 Если (status < 0)
6115   Возвращает status
6117 Вызывает assert((total < 0) || (avail <= total))
6121 Если ((pos + 1) > avail)
6122   Записывает в len значение 1
6123   Возвращает E_BUFFER_NOT_FULL
6126 Объявляет — long long result = GetUIntLength(pReader, pos, len);
6128 Если (result < 0)
6129   Возвращает static_cast<long>(result)
6131 Если (result > 0)
6132   Возвращает E_BUFFER_NOT_FULL
6134 Если ((pos + len) > block_stop)
6135   Возвращает E_FILE_FORMAT_INVALID
6137 Если ((pos + len) > avail)
6138   Возвращает E_BUFFER_NOT_FULL
6140 Объявляет — const long long track = ReadUInt(pReader, pos, len);
6142 Если (track < 0)
6143   Возвращает static_cast<long>(track)
6145 Если (track == 0)
6146   Возвращает E_FILE_FORMAT_INVALID
6148 Обновляет pos операцией += с len
6150 Если ((pos + 2) > block_stop)
6151   Возвращает E_FILE_FORMAT_INVALID
6153 Если ((pos + 2) > avail)
6154   Записывает в len значение 2
6155   Возвращает E_BUFFER_NOT_FULL
6158 Обновляет pos операцией += с 2
6160 Если ((pos + 1) > block_stop)
6161   Возвращает E_FILE_FORMAT_INVALID
6163 Если ((pos + 1) > avail)
6164   Записывает в len значение 1
6165   Возвращает E_BUFFER_NOT_FULL
6168 Объявляет — unsigned char flags;
6170 Записывает в status значение pReader->Read(pos, 1, &flags)
6172 Если (status < 0)
6173   Записывает в len значение 1
6174   Возвращает status
6177 Операция — ++pos
6178 Вызывает assert(pos <= avail)
6180 Если (pos >= block_stop)
6181   Возвращает E_FILE_FORMAT_INVALID
6183 Объявляет — const int lacing = int(flags & 0x06) >> 1;
6185 Если ((lacing != 0) && (block_stop > avail))
6186   Записывает в len значение static_cast<long>(block_stop - pos)
6187   Возвращает E_BUFFER_NOT_FULL
6190 Записывает в status значение CreateBlock(mkvmuxer::kMkvSimpleBlock, block_start, block_size, 0)
6194 Если (status != 0)
6195   Возвращает status
6197 Записывает в m_pos значение block_stop
6199 Возвращает 0
```

<a id="sym-473398"></a>

## mkvparser::Cluster::ParseBlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6202 · function

```
long mkvparser::Cluster::ParseBlockGroup(long long payload_size,long long & pos,long & len)
```

AST · строки 6202–6409

```
6204 Объявляет — const long long payload_start = pos;
6205 Объявляет — const long long payload_stop = pos + payload_size;
6207 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
6209 Объявляет — long long total, avail;
6211 Объявляет — long status = pReader->Length(&total, &avail);
6213 Если (status < 0)
6214   Возвращает status
6216 Вызывает assert((total < 0) || (avail <= total))
6218 Если ((total >= 0) && (payload_stop > total))
6219   Возвращает E_FILE_FORMAT_INVALID
6221 Если (payload_stop > avail)
6222   Записывает в len значение static_cast<long>(payload_size)
6223   Возвращает E_BUFFER_NOT_FULL
6226 Объявляет — long long discard_padding = 0;
6228 Цикл с условием — while (pos < payload_stop)
6231   Если ((pos + 1) > avail)
6232     Записывает в len значение 1
6233     Возвращает E_BUFFER_NOT_FULL
6236   Объявляет — long long result = GetUIntLength(pReader, pos, len);
6238   Если (result < 0)
6239     Возвращает static_cast<long>(result)
6241   Если (result > 0)
6242     Возвращает E_BUFFER_NOT_FULL
6244   Если ((pos + len) > payload_stop)
6245     Возвращает E_FILE_FORMAT_INVALID
6247   Если ((pos + len) > avail)
6248     Возвращает E_BUFFER_NOT_FULL
6250   Объявляет — const long long id = ReadID(pReader, pos, len);
6252   Если (id < 0)
6253     Возвращает static_cast<long>(id)
6255   Если (id == 0)
6256     Возвращает E_FILE_FORMAT_INVALID
6258   Обновляет pos операцией += с len
6262   Если ((pos + 1) > avail)
6263     Записывает в len значение 1
6264     Возвращает E_BUFFER_NOT_FULL
6267   Записывает в result значение GetUIntLength(pReader, pos, len)
6269   Если (result < 0)
6270     Возвращает static_cast<long>(result)
6272   Если (result > 0)
6273     Возвращает E_BUFFER_NOT_FULL
6275   Если ((pos + len) > payload_stop)
6276     Возвращает E_FILE_FORMAT_INVALID
6278   Если ((pos + len) > avail)
6279     Возвращает E_BUFFER_NOT_FULL
6281   Объявляет — const long long size = ReadUInt(pReader, pos, len);
6283   Если (size < 0)
6284     Возвращает static_cast<long>(size)
6286   Обновляет pos операцией += с len
6290   Если (pos > payload_stop)
6291     Возвращает E_FILE_FORMAT_INVALID
6293   Если (size == 0)
6294     Переходит к следующей итерации — continue;
6296   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
6298   Если (size == unknown_size)
6299     Возвращает E_FILE_FORMAT_INVALID
6301   Если (id == mkvmuxer::kMkvDiscardPadding)
6302     Записывает в status значение UnserializeInt(pReader, pos, size, discard_padding)
6304     Если (status < 0)
6305       Возвращает status
6308   Если (id != mkvmuxer::kMkvBlock)
6309     Обновляет pos операцией += с size
6311     Если (pos > payload_stop)
6312       Возвращает E_FILE_FORMAT_INVALID
6314     Переходит к следующей итерации — continue;
6317   Объявляет — const long long block_stop = pos + size;
6319   Если (block_stop > payload_stop)
6320     Возвращает E_FILE_FORMAT_INVALID
6324   Если ((pos + 1) > avail)
6325     Записывает в len значение 1
6326     Возвращает E_BUFFER_NOT_FULL
6329   Записывает в result значение GetUIntLength(pReader, pos, len)
6331   Если (result < 0)
6332     Возвращает static_cast<long>(result)
6334   Если (result > 0)
6335     Возвращает E_BUFFER_NOT_FULL
6337   Если ((pos + len) > block_stop)
6338     Возвращает E_FILE_FORMAT_INVALID
6340   Если ((pos + len) > avail)
6341     Возвращает E_BUFFER_NOT_FULL
6343   Объявляет — const long long track = ReadUInt(pReader, pos, len);
6345   Если (track < 0)
6346     Возвращает static_cast<long>(track)
6348   Если (track == 0)
6349     Возвращает E_FILE_FORMAT_INVALID
6351   Обновляет pos операцией += с len
6353   Если ((pos + 2) > block_stop)
6354     Возвращает E_FILE_FORMAT_INVALID
6356   Если ((pos + 2) > avail)
6357     Записывает в len значение 2
6358     Возвращает E_BUFFER_NOT_FULL
6361   Обновляет pos операцией += с 2
6363   Если ((pos + 1) > block_stop)
6364     Возвращает E_FILE_FORMAT_INVALID
6366   Если ((pos + 1) > avail)
6367     Записывает в len значение 1
6368     Возвращает E_BUFFER_NOT_FULL
6371   Объявляет — unsigned char flags;
6373   Записывает в status значение pReader->Read(pos, 1, &flags)
6375   Если (status < 0)
6376     Записывает в len значение 1
6377     Возвращает status
6380   Операция — ++pos
6381   Вызывает assert(pos <= avail)
6383   Если (pos >= block_stop)
6384     Возвращает E_FILE_FORMAT_INVALID
6386   Объявляет — const int lacing = int(flags & 0x06) >> 1;
6388   Если ((lacing != 0) && (block_stop > avail))
6389     Записывает в len значение static_cast<long>(block_stop - pos)
6390     Возвращает E_BUFFER_NOT_FULL
6393   Записывает в pos значение block_stop
6394   Если (pos > payload_stop)
6395     Возвращает E_FILE_FORMAT_INVALID
6398 Если (pos != payload_stop)
6399   Возвращает E_FILE_FORMAT_INVALID
6401 Записывает в status значение CreateBlock(mkvmuxer::kMkvBlockGroup, payload_start, payload_size, discard_padding)
6403 Если (status != 0)
6404   Возвращает status
6406 Записывает в m_pos значение payload_stop
6408 Возвращает 0
```

<a id="sym-473399"></a>

## mkvparser::Cluster::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6411 · function

```
long mkvparser::Cluster::GetEntry(long index,const mkvparser::BlockEntry * & pEntry) const
```

AST · строки 6411–6442

```
6412 Вызывает assert(m_pos >= m_element_start)
6414 Записывает в pEntry значение NULL
6416 Если (index < 0)
6417   Возвращает -1
6419 Если (m_entries_count < 0)
6420   Возвращает E_BUFFER_NOT_FULL
6422 Вызывает assert(m_entries)
6423 Вызывает assert(m_entries_size > 0)
6424 Вызывает assert(m_entries_count <= m_entries_size)
6426 Если (index < m_entries_count)
6427   Записывает в pEntry значение m_entries[index]
6428   Вызывает assert(pEntry)
6430   Возвращает 1
6433 Если (m_element_size < 0)
6434   Возвращает E_BUFFER_NOT_FULL
6436 Объявляет — const long long element_stop = m_element_start + m_element_size;
6438 Если (m_pos >= element_stop)
6439   Возвращает 0
6441 Возвращает E_BUFFER_NOT_FULL
```

<a id="sym-473400"></a>

## mkvparser::Cluster::Create

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6444 · function

```
Cluster * mkvparser::Cluster::Create(Segment * pSegment,long idx,long long off)
```

AST · строки 6444–6454

```
6445 Если (!pSegment || off < 0)
6446   Возвращает NULL
6448 Объявляет — const long long element_start = pSegment->m_start + off;
6450 Объявляет — Cluster* const pCluster = new (std::nothrow) Cluster(pSegment, idx, element_start);
6453 Возвращает pCluster
```

<a id="sym-473401"></a>

## mkvparser::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6456 · function

```
mkvparser::Cluster::Cluster()
```

AST · строки 6456–6466

```
6457 Инициализирует — : m_pSegment(NULL), m_element_start(0), m_index(0), m_pos(0), m_element_size(0), m_timecode(0), m_entries(NULL), m_entries_size(0), m_entries_count(0)
6466 Пустое тело функции.
```

<a id="sym-473402"></a>

## mkvparser::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6468 · function

```
mkvparser::Cluster::Cluster(Segment * pSegment,long idx,long long element_start)
```

AST · строки 6468–6479

```
6470 Инициализирует — : m_pSegment(pSegment), m_element_start(element_start), m_index(idx), m_pos(element_start), m_element_size(-1 /* element_size */), m_timecode(-1), m_entries(NULL), m_entries_size(0), m_entries_count(-1)
6479 Пустое тело функции.
```

<a id="sym-473403"></a>

## mkvparser::Cluster::~Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6481 · function

```
mkvparser::Cluster::~Cluster()
```

AST · строки 6481–6496

```
6482 Если (m_entries_count <= 0)
6483   Завершает вызов без значения
6485 Объявляет — BlockEntry** i = m_entries;
6486 Объявляет — BlockEntry** const j = m_entries + m_entries_count;
6488 Цикл с условием — while (i != j)
6489   Объявляет — BlockEntry* p = *i++;
6490   Вызывает assert(p)
6492   Операция — delete p
6495 Операция — delete[] m_entries
```

<a id="sym-473404"></a>

## mkvparser::Cluster::EOS

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6498 · function

```
bool mkvparser::Cluster::EOS() const
```

AST · строки 6498–6498

```
6498 Возвращает (m_pSegment == NULL)
```

<a id="sym-473405"></a>

## mkvparser::Cluster::GetIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6500 · function

```
long mkvparser::Cluster::GetIndex() const
```

AST · строки 6500–6500

```
6500 Возвращает m_index
```

<a id="sym-473406"></a>

## mkvparser::Cluster::GetPosition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6502 · function

```
long long mkvparser::Cluster::GetPosition() const
```

AST · строки 6502–6507

```
6503 Объявляет — const long long pos = m_element_start - m_pSegment->m_start;
6504 Вызывает assert(pos >= 0)
6506 Возвращает pos
```

<a id="sym-473407"></a>

## mkvparser::Cluster::GetElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6509 · function

```
long long mkvparser::Cluster::GetElementSize() const
```

AST · строки 6509–6509

```
6509 Возвращает m_element_size
```

<a id="sym-473408"></a>

## mkvparser::Cluster::HasBlockEntries

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6511 · function

```
long mkvparser::Cluster::HasBlockEntries(const Segment * pSegment,long long off,long long & pos,long & len)
```

AST · строки 6511–6720

```
6515 Вызывает assert(pSegment)
6516 Вызывает assert(off >= 0)
6518 Объявляет — IMkvReader* const pReader = pSegment->m_pReader;
6520 Объявляет — long long total, avail;
6522 Объявляет — long status = pReader->Length(&total, &avail);
6524 Если (status < 0)
6525   Возвращает status
6527 Вызывает assert((total < 0) || (avail <= total))
6529 Записывает в pos значение pSegment->m_start + off
6531 Если ((total >= 0) && (pos >= total))
6532   Возвращает 0
6534 Объявляет — const long long segment_stop = (pSegment->m_size < 0) ? -1 : pSegment->m_start + pSegment->m_size;
6537 Объявляет — long long cluster_stop = -1;
6540 Если ((pos + 1) > avail)
6541   Записывает в len значение 1
6542   Возвращает E_BUFFER_NOT_FULL
6545 Объявляет — long long result = GetUIntLength(pReader, pos, len);
6547 Если (result < 0)
6548   Возвращает static_cast<long>(result)
6550 Если (result > 0)
6551   Возвращает E_BUFFER_NOT_FULL
6553 Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
6554   Возвращает E_FILE_FORMAT_INVALID
6556 Если ((total >= 0) && ((pos + len) > total))
6557   Возвращает 0
6559 Если ((pos + len) > avail)
6560   Возвращает E_BUFFER_NOT_FULL
6562 Объявляет — const long long id = ReadID(pReader, pos, len);
6564 Если (id < 0)
6565   Возвращает static_cast<long>(id)
6567 Если (id != mkvmuxer::kMkvCluster)
6568   Возвращает E_PARSE_FAILED
6570 Обновляет pos операцией += с len
6574 Если ((pos + 1) > avail)
6575   Записывает в len значение 1
6576   Возвращает E_BUFFER_NOT_FULL
6579 Записывает в result значение GetUIntLength(pReader, pos, len)
6581 Если (result < 0)
6582   Возвращает static_cast<long>(result)
6584 Если (result > 0)
6585   Возвращает E_BUFFER_NOT_FULL
6587 Если ((segment_stop >= 0) && ((pos + len) > segment_stop))
6588   Возвращает E_FILE_FORMAT_INVALID
6590 Если ((total >= 0) && ((pos + len) > total))
6591   Возвращает 0
6593 Если ((pos + len) > avail)
6594   Возвращает E_BUFFER_NOT_FULL
6596 Объявляет — const long long size = ReadUInt(pReader, pos, len);
6598 Если (size < 0)
6599   Возвращает static_cast<long>(size)
6601 Если (size == 0)
6602   Возвращает 0
6604 Обновляет pos операцией += с len
6608 Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
6610 Если (size != unknown_size)
6611   Записывает в cluster_stop значение pos + size
6612   Вызывает assert(cluster_stop >= 0)
6614   Если ((segment_stop >= 0) && (cluster_stop > segment_stop))
6615     Возвращает E_FILE_FORMAT_INVALID
6617   Если ((total >= 0) && (cluster_stop > total))
6619     Возвращает 0
6623 Цикл — for (;;)
6624   Если ((cluster_stop >= 0) && (pos >= cluster_stop))
6625     Возвращает 0
6627   Если ((pos + 1) > avail)
6628     Записывает в len значение 1
6629     Возвращает E_BUFFER_NOT_FULL
6632   Объявляет — long long result = GetUIntLength(pReader, pos, len);
6634   Если (result < 0)
6635     Возвращает static_cast<long>(result)
6637   Если (result > 0)
6638     Возвращает E_BUFFER_NOT_FULL
6640   Если ((cluster_stop >= 0) && ((pos + len) > cluster_stop))
6641     Возвращает E_FILE_FORMAT_INVALID
6643   Если ((pos + len) > avail)
6644     Возвращает E_BUFFER_NOT_FULL
6646   Объявляет — const long long id = ReadID(pReader, pos, len);
6648   Если (id < 0)
6649     Возвращает static_cast<long>(id)
6655   Если (id == mkvmuxer::kMkvCluster)
6656     Возвращает 0
6658   Если (id == mkvmuxer::kMkvCues)
6659     Возвращает 0
6661   Обновляет pos операцией += с len
6663   Если ((cluster_stop >= 0) && (pos >= cluster_stop))
6664     Возвращает E_FILE_FORMAT_INVALID
6668   Если ((pos + 1) > avail)
6669     Записывает в len значение 1
6670     Возвращает E_BUFFER_NOT_FULL
6673   Записывает в result значение GetUIntLength(pReader, pos, len)
6675   Если (result < 0)
6676     Возвращает static_cast<long>(result)
6678   Если (result > 0)
6679     Возвращает E_BUFFER_NOT_FULL
6681   Если ((cluster_stop >= 0) && ((pos + len) > cluster_stop))
6682     Возвращает E_FILE_FORMAT_INVALID
6684   Если ((pos + len) > avail)
6685     Возвращает E_BUFFER_NOT_FULL
6687   Объявляет — const long long size = ReadUInt(pReader, pos, len);
6689   Если (size < 0)
6690     Возвращает static_cast<long>(size)
6692   Обновляет pos операцией += с len
6696   Если ((cluster_stop >= 0) && (pos > cluster_stop))
6697     Возвращает E_FILE_FORMAT_INVALID
6699   Если (size == 0)
6700     Переходит к следующей итерации — continue;
6702   Объявляет — const long long unknown_size = (1LL << (7 * len)) - 1;
6704   Если (size == unknown_size)
6705     Возвращает E_FILE_FORMAT_INVALID
6707   Если ((cluster_stop >= 0) && ((pos + size) > cluster_stop))
6708     Возвращает E_FILE_FORMAT_INVALID
6710   Если (id == mkvmuxer::kMkvBlockGroup)
6711     Возвращает 1
6713   Если (id == mkvmuxer::kMkvSimpleBlock)
6714     Возвращает 1
6716   Обновляет pos операцией += с size
6717   Если (cluster_stop >= 0 && pos > cluster_stop)
6718     Возвращает E_FILE_FORMAT_INVALID
```

<a id="sym-473409"></a>

## mkvparser::Cluster::GetTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6722 · function

```
long long mkvparser::Cluster::GetTimeCode() const
```

AST · строки 6722–6732

```
6723 Объявляет — long long pos;
6724 Объявляет — long len;
6726 Объявляет — const long status = Load(pos, len);
6728 Если (status < 0)
6729   Возвращает status
6731 Возвращает m_timecode
```

<a id="sym-473410"></a>

## mkvparser::Cluster::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6734 · function

```
long long mkvparser::Cluster::GetTime() const
```

AST · строки 6734–6749

```
6735 Объявляет — const long long tc = GetTimeCode();
6737 Если (tc < 0)
6738   Возвращает tc
6740 Объявляет — const SegmentInfo* const pInfo = m_pSegment->GetInfo();
6741 Вызывает assert(pInfo)
6743 Объявляет — const long long scale = pInfo->GetTimeCodeScale();
6744 Вызывает assert(scale >= 1)
6746 Объявляет — const long long t = m_timecode * scale;
6748 Возвращает t
```

<a id="sym-473411"></a>

## mkvparser::Cluster::GetFirstTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6751 · function

```
long long mkvparser::Cluster::GetFirstTime() const
```

AST · строки 6751–6766

```
6752 Объявляет — const BlockEntry* pEntry;
6754 Объявляет — const long status = GetFirst(pEntry);
6756 Если (status < 0)
6757   Возвращает status
6759 Если (pEntry == NULL)
6760   Возвращает GetTime()
6762 Объявляет — const Block* const pBlock = pEntry->GetBlock();
6763 Вызывает assert(pBlock)
6765 Возвращает pBlock->GetTime(this)
```

<a id="sym-473412"></a>

## mkvparser::Cluster::GetLastTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6768 · function

```
long long mkvparser::Cluster::GetLastTime() const
```

AST · строки 6768–6783

```
6769 Объявляет — const BlockEntry* pEntry;
6771 Объявляет — const long status = GetLast(pEntry);
6773 Если (status < 0)
6774   Возвращает status
6776 Если (pEntry == NULL)
6777   Возвращает GetTime()
6779 Объявляет — const Block* const pBlock = pEntry->GetBlock();
6780 Вызывает assert(pBlock)
6782 Возвращает pBlock->GetTime(this)
```

<a id="sym-473413"></a>

## mkvparser::Cluster::CreateBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6785 · function

```
long mkvparser::Cluster::CreateBlock(long long id,long long pos,long long size,long long discard_padding)
```

AST с фрагментами · строки 6785–6832

```
6788 Если (id != mkvmuxer::kMkvBlockGroup && id != mkvmuxer::kMkvSimpleBlock)
6789   Возвращает E_PARSE_FAILED
6791 Если (m_entries_count < 0)
6792   Вызывает assert(m_entries == NULL)
6793   Вызывает assert(m_entries_size == 0)
6795   Записывает в m_entries_size значение 1024
6796   Записывает в m_entries значение new (std::nothrow) BlockEntry
6797   Если (m_entries == NULL)
6798     Возвращает -1
6800   Записывает в m_entries_count значение 0
6801 Иначе
6802   Вызывает assert(m_entries)
6803   Вызывает assert(m_entries_size > 0)
6804   Вызывает assert(m_entries_count <= m_entries_size)
6806   Если (m_entries_count >= m_entries_size)
6807     Объявляет — const long entries_size = 2 * m_entries_size;
6809     Объявляет — BlockEntry** const entries = new (std::nothrow) BlockEntry*[entries_size];
6810     Если (entries == NULL)
6811       Возвращает -1
6813     Объявляет — BlockEntry** src = m_entries;
6814     Объявляет — BlockEntry** const src_end = src + m_entries_count;
6816     Объявляет — BlockEntry** dst = entries;
6818     Цикл с условием — while (src != src_end)
6819       Записывает в *dst++ значение *src++
6821     Операция — delete[] m_entries
6823     Записывает в m_entries значение entries
6824     Записывает в m_entries_size значение entries_size
6828 Если (id == mkvmuxer::kMkvBlockGroup)
6829   Возвращает CreateBlockGroup(pos, size, discard_padding)
6830 Иначе
6831   Возвращает CreateSimpleBlock(pos, size)
```

<a id="sym-473414"></a>

## mkvparser::Cluster::CreateBlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6834 · function

```
long mkvparser::Cluster::CreateBlockGroup(long long start_offset,long long size,long long discard_padding)
```

AST · строки 6834–6939

```
6836 Вызывает assert(m_entries)
6837 Вызывает assert(m_entries_size > 0)
6838 Вызывает assert(m_entries_count >= 0)
6839 Вызывает assert(m_entries_count < m_entries_size)
6841 Объявляет — IMkvReader* const pReader = m_pSegment->m_pReader;
6843 Объявляет — long long pos = start_offset;
6844 Объявляет — const long long stop = start_offset + size;
6852 Объявляет — long long prev = 1;
6853 Объявляет — long long next = 0;
6854 Объявляет — long long duration = -1;
6856 Объявляет — long long bpos = -1;
6857 Объявляет — long long bsize = -1;
6859 Цикл с условием — while (pos < stop)
6860   Объявляет — long len;
6861   Объявляет — const long long id = ReadID(pReader, pos, len);
6862   Если (id < 0 || (pos + len) > stop)
6863     Возвращает E_FILE_FORMAT_INVALID
6865   Обновляет pos операцией += с len
6867   Объявляет — const long long size = ReadUInt(pReader, pos, len);
6868   Вызывает assert(size >= 0)
6869   Вызывает assert((pos + len) <= stop)
6871   Обновляет pos операцией += с len
6873   Если (id == mkvmuxer::kMkvBlock)
6874     Если (bpos < 0)
6875       Записывает в bpos значение pos
6876       Записывает в bsize значение size
6878   Иначе
6878     Если (id == mkvmuxer::kMkvBlockDuration)
6879       Если (size > 8)
6880         Возвращает E_FILE_FORMAT_INVALID
6882       Записывает в duration значение UnserializeUInt(pReader, pos, size)
6884       Если (duration < 0)
6885         Возвращает E_FILE_FORMAT_INVALID
6886     Иначе
6886       Если (id == mkvmuxer::kMkvReferenceBlock)
6887         Если (size > 8 || size <= 0)
6888           Возвращает E_FILE_FORMAT_INVALID
6889         Объявляет — const long size_ = static_cast<long>(size);
6891         Объявляет — long long time;
6893         Объявляет — long status = UnserializeInt(pReader, pos, size_, time);
6894         Вызывает assert(status == 0)
6895         Если (status != 0)
6896           Возвращает -1
6898         Если (time <= 0)
6899           Записывает в prev значение time
6900         Иначе
6901           Записывает в next значение time
6904   Обновляет pos операцией += с size
6905   Если (pos > stop)
6906     Возвращает E_FILE_FORMAT_INVALID
6908 Если (bpos < 0)
6909   Возвращает E_FILE_FORMAT_INVALID
6911 Если (pos != stop)
6912   Возвращает E_FILE_FORMAT_INVALID
6913 Вызывает assert(bsize >= 0)
6915 Объявляет — const long idx = m_entries_count;
6917 Объявляет — BlockEntry** const ppEntry = m_entries + idx;
6918 Объявляет — BlockEntry*& pEntry = *ppEntry;
6920 Записывает в pEntry значение new (std::nothrow) BlockGroup(this, idx, bpos, bsize, prev, next, duration, discard_padding)
6923 Если (pEntry == NULL)
6924   Возвращает -1
6926 Объявляет — BlockGroup* const p = static_cast<BlockGroup*>(pEntry);
6928 Объявляет — const long status = p->Parse();
6930 Если (status == 0)
6931   Операция — ++m_entries_count
6932   Возвращает 0
6935 Операция — delete pEntry
6936 Записывает в pEntry значение 0
6938 Возвращает status
```

<a id="sym-473415"></a>

## mkvparser::Cluster::CreateSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6941 · function

```
long mkvparser::Cluster::CreateSimpleBlock(long long st,long long sz)
```

AST · строки 6941–6970

```
6942 Вызывает assert(m_entries)
6943 Вызывает assert(m_entries_size > 0)
6944 Вызывает assert(m_entries_count >= 0)
6945 Вызывает assert(m_entries_count < m_entries_size)
6947 Объявляет — const long idx = m_entries_count;
6949 Объявляет — BlockEntry** const ppEntry = m_entries + idx;
6950 Объявляет — BlockEntry*& pEntry = *ppEntry;
6952 Записывает в pEntry значение new (std::nothrow) SimpleBlock(this, idx, st, sz)
6954 Если (pEntry == NULL)
6955   Возвращает -1
6957 Объявляет — SimpleBlock* const p = static_cast<SimpleBlock*>(pEntry);
6959 Объявляет — const long status = p->Parse();
6961 Если (status == 0)
6962   Операция — ++m_entries_count
6963   Возвращает 0
6966 Операция — delete pEntry
6967 Записывает в pEntry значение 0
6969 Возвращает status
```

<a id="sym-473416"></a>

## mkvparser::Cluster::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6972 · function

```
long mkvparser::Cluster::GetFirst(const BlockEntry * & pFirst) const
```

AST · строки 6972–6996

```
6973 Если (m_entries_count <= 0)
6974   Объявляет — long long pos;
6975   Объявляет — long len;
6977   Объявляет — const long status = Parse(pos, len);
6979   Если (status < 0)
6980     Записывает в pFirst значение NULL
6981     Возвращает status
6984   Если (m_entries_count <= 0)
6985     Записывает в pFirst значение NULL
6986     Возвращает 0
6990 Вызывает assert(m_entries)
6992 Записывает в pFirst значение m_entries[0]
6993 Вызывает assert(pFirst)
6995 Возвращает 0
```

<a id="sym-473417"></a>

## mkvparser::Cluster::GetLast

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 6998 · function

```
long mkvparser::Cluster::GetLast(const BlockEntry * & pLast) const
```

AST · строки 6998–7027

```
6999 Цикл — for (;;)
7000   Объявляет — long long pos;
7001   Объявляет — long len;
7003   Объявляет — const long status = Parse(pos, len);
7005   Если (status < 0)
7006     Записывает в pLast значение NULL
7007     Возвращает status
7010   Если (status > 0)
7011     Выходит из ближайшего цикла или switch — break;
7014 Если (m_entries_count <= 0)
7015   Записывает в pLast значение NULL
7016   Возвращает 0
7019 Вызывает assert(m_entries)
7021 Объявляет — const long idx = m_entries_count - 1;
7023 Записывает в pLast значение m_entries[idx]
7024 Вызывает assert(pLast)
7026 Возвращает 0
```

<a id="sym-473418"></a>

## mkvparser::Cluster::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7029 · function

```
long mkvparser::Cluster::GetNext(const BlockEntry * pCurr,const BlockEntry * & pNext) const
```

AST · строки 7029–7065

```
7030 Вызывает assert(pCurr)
7031 Вызывает assert(m_entries)
7032 Вызывает assert(m_entries_count > 0)
7034 Объявляет — size_t idx = pCurr->GetIndex();
7035 Вызывает assert(idx < size_t(m_entries_count))
7036 Вызывает assert(m_entries[idx] == pCurr)
7038 Операция — ++idx
7040 Если (idx >= size_t(m_entries_count))
7041   Объявляет — long long pos;
7042   Объявляет — long len;
7044   Объявляет — const long status = Parse(pos, len);
7046   Если (status < 0)
7047     Записывает в pNext значение NULL
7048     Возвращает status
7051   Если (status > 0)
7052     Записывает в pNext значение NULL
7053     Возвращает 0
7056   Вызывает assert(m_entries)
7057   Вызывает assert(m_entries_count > 0)
7058   Вызывает assert(idx < size_t(m_entries_count))
7061 Записывает в pNext значение m_entries[idx]
7062 Вызывает assert(pNext)
7064 Возвращает 0
```

<a id="sym-473419"></a>

## mkvparser::Cluster::GetEntryCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7067 · function

```
long mkvparser::Cluster::GetEntryCount() const
```

AST · строки 7067–7067

```
7067 Возвращает m_entries_count
```

<a id="sym-473420"></a>

## mkvparser::Cluster::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7069 · function

```
const BlockEntry * mkvparser::Cluster::GetEntry(const Track * pTrack,long long time_ns) const
```

AST · строки 7069–7129

```
7071 Вызывает assert(pTrack)
7073 Если (m_pSegment == NULL)
7074   Возвращает pTrack->GetEOS()
7076 Объявляет — const BlockEntry* pResult = pTrack->GetEOS();
7078 Объявляет — long index = 0;
7080 Цикл — for (;;)
7081   Если (index >= m_entries_count)
7082     Объявляет — long long pos;
7083     Объявляет — long len;
7085     Объявляет — const long status = Parse(pos, len);
7086     Вызывает assert(status >= 0)
7088     Если (status > 0)
7089       Возвращает pResult
7091     Если (status < 0)
7092       Возвращает 0
7094     Вызывает assert(m_entries)
7095     Вызывает assert(index < m_entries_count)
7098   Объявляет — const BlockEntry* const pEntry = m_entries[index];
7099   Вызывает assert(pEntry)
7100   Вызывает assert(!pEntry->EOS())
7102   Объявляет — const Block* const pBlock = pEntry->GetBlock();
7103   Вызывает assert(pBlock)
7105   Если (pBlock->GetTrackNumber() != pTrack->GetNumber())
7106     Операция — ++index
7107     Переходит к следующей итерации — continue;
7110   Если (pTrack->VetEntry(pEntry))
7111     Если (time_ns < 0)
7112       Возвращает pEntry
7114     Объявляет — const long long ns = pBlock->GetTime(this);
7116     Если (ns > time_ns)
7117       Возвращает pResult
7119     Записывает в pResult значение pEntry
7120   Иначе
7120     Если (time_ns >= 0)
7121       Объявляет — const long long ns = pBlock->GetTime(this);
7123       Если (ns > time_ns)
7124         Возвращает pResult
7127   Операция — ++index
```

<a id="sym-473421"></a>

## mkvparser::Cluster::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7131 · function

```
const BlockEntry * mkvparser::Cluster::GetEntry(const CuePoint & cp,const CuePoint::TrackPosition & tp) const
```

AST · строки 7131–7229

```
7133 Вызывает assert(m_pSegment)
7134 Объявляет — const long long tc = cp.GetTimeCode();
7136 Если (tp.m_block > 0)
7137   Объявляет — const long block = static_cast<long>(tp.m_block);
7138   Объявляет — const long index = block - 1;
7140   Цикл с условием — while (index >= m_entries_count)
7141     Объявляет — long long pos;
7142     Объявляет — long len;
7144     Объявляет — const long status = Parse(pos, len);
7146     Если (status < 0)
7147       Возвращает NULL
7149     Если (status > 0)
7150       Возвращает NULL
7153   Объявляет — const BlockEntry* const pEntry = m_entries[index];
7154   Вызывает assert(pEntry)
7155   Вызывает assert(!pEntry->EOS())
7157   Объявляет — const Block* const pBlock = pEntry->GetBlock();
7158   Вызывает assert(pBlock)
7160   Если ((pBlock->GetTrackNumber() == tp.m_track) && (pBlock->GetTimeCode(this) == tc))
7162     Возвращает pEntry
7166 Объявляет — long index = 0;
7168 Цикл — for (;;)
7169   Если (index >= m_entries_count)
7170     Объявляет — long long pos;
7171     Объявляет — long len;
7173     Объявляет — const long status = Parse(pos, len);
7175     Если (status < 0)
7176       Возвращает NULL
7178     Если (status > 0)
7179       Возвращает NULL
7181     Вызывает assert(m_entries)
7182     Вызывает assert(index < m_entries_count)
7185   Объявляет — const BlockEntry* const pEntry = m_entries[index];
7186   Вызывает assert(pEntry)
7187   Вызывает assert(!pEntry->EOS())
7189   Объявляет — const Block* const pBlock = pEntry->GetBlock();
7190   Вызывает assert(pBlock)
7192   Если (pBlock->GetTrackNumber() != tp.m_track)
7193     Операция — ++index
7194     Переходит к следующей итерации — continue;
7197   Объявляет — const long long tc_ = pBlock->GetTimeCode(this);
7199   Если (tc_ < tc)
7200     Операция — ++index
7201     Переходит к следующей итерации — continue;
7204   Если (tc_ > tc)
7205     Возвращает NULL
7207   Объявляет — const Tracks* const pTracks = m_pSegment->GetTracks();
7208   Вызывает assert(pTracks)
7210   Объявляет — const long tn = static_cast<long>(tp.m_track);
7211   Объявляет — const Track* const pTrack = pTracks->GetTrackByNumber(tn);
7213   Если (pTrack == NULL)
7214     Возвращает NULL
7216   Объявляет — const long long type = pTrack->GetType();
7218   Если (type == 2)
7219     Возвращает pEntry
7221   Если (type != 1)
7222     Возвращает NULL
7224   Если (!pBlock->IsKey())
7225     Возвращает NULL
7227   Возвращает pEntry
```

<a id="sym-473422"></a>

## mkvparser::BlockEntry::BlockEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7231 · function

```
mkvparser::BlockEntry::BlockEntry(Cluster * p,long idx)
```

AST · строки 7231–7231

```
7231 Инициализирует — : m_pCluster(p), m_index(idx)
7231 Пустое тело функции.
```

<a id="sym-473423"></a>

## mkvparser::BlockEntry::~BlockEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7232 · function

```
mkvparser::BlockEntry::~BlockEntry()
```

AST · строки 7232–7232

```
7232 Пустое тело функции.
```

<a id="sym-473424"></a>

## mkvparser::BlockEntry::EOS

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7233 · function

```
bool mkvparser::BlockEntry::EOS() const
```

AST · строки 7233–7233

```
7233 Возвращает (GetKind() == kBlockEOS)
```

<a id="sym-473425"></a>

## mkvparser::BlockEntry::GetCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7234 · function

```
const Cluster * mkvparser::BlockEntry::GetCluster() const
```

AST · строки 7234–7234

```
7234 Возвращает m_pCluster
```

<a id="sym-473426"></a>

## mkvparser::BlockEntry::GetIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7235 · function

```
long mkvparser::BlockEntry::GetIndex() const
```

AST · строки 7235–7235

```
7235 Возвращает m_index
```

<a id="sym-473427"></a>

## mkvparser::SimpleBlock::SimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7237 · function

```
mkvparser::SimpleBlock::SimpleBlock(Cluster * pCluster,long idx,long long start,long long size)
```

AST · строки 7237–7239

```
7239 Инициализирует — : BlockEntry(pCluster, idx), m_block(start, size, 0)
7239 Пустое тело функции.
```

<a id="sym-473428"></a>

## mkvparser::SimpleBlock::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7241 · function

```
long mkvparser::SimpleBlock::Parse()
```

Возвращает результат m_block.Parse с аргументами m_pCluster. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 7241–7241

```
7241 Возвращает m_block.Parse(m_pCluster)
```

<a id="sym-473429"></a>

## mkvparser::SimpleBlock::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7242 · function

```
BlockEntry::Kind mkvparser::SimpleBlock::GetKind() const
```

AST · строки 7242–7242

```
7242 Возвращает kBlockSimple
```

<a id="sym-473430"></a>

## mkvparser::SimpleBlock::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7243 · function

```
const Block * mkvparser::SimpleBlock::GetBlock() const
```

Применяет унарный оператор & к m_block и возвращает результат.

AST · строки 7243–7243

```
7243 Возвращает &m_block
```

<a id="sym-473431"></a>

## mkvparser::BlockGroup::BlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7245 · function

```
mkvparser::BlockGroup::BlockGroup(Cluster * pCluster,long idx,long long block_start,long long block_size,long long prev,long long next,long long duration,long long discard_padding)
```

AST · строки 7245–7252

```
7248 Инициализирует — : BlockEntry(pCluster, idx), m_block(block_start, block_size, discard_padding), m_prev(prev), m_next(next), m_duration(duration)
7252 Пустое тело функции.
```

<a id="sym-473432"></a>

## mkvparser::BlockGroup::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7254 · function

```
long mkvparser::BlockGroup::Parse()
```

AST · строки 7254–7263

```
7255 Объявляет — const long status = m_block.Parse(m_pCluster);
7257 Если (status)
7258   Возвращает status
7260 Вызывает m_block.SetKey((m_prev > 0) && (m_next <= 0))
7262 Возвращает 0
```

<a id="sym-473433"></a>

## mkvparser::BlockGroup::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7265 · function

```
BlockEntry::Kind mkvparser::BlockGroup::GetKind() const
```

AST · строки 7265–7265

```
7265 Возвращает kBlockGroup
```

<a id="sym-473434"></a>

## mkvparser::BlockGroup::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7266 · function

```
const Block * mkvparser::BlockGroup::GetBlock() const
```

Применяет унарный оператор & к m_block и возвращает результат.

AST · строки 7266–7266

```
7266 Возвращает &m_block
```

<a id="sym-473435"></a>

## mkvparser::BlockGroup::GetPrevTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7267 · function

```
long long mkvparser::BlockGroup::GetPrevTimeCode() const
```

AST · строки 7267–7267

```
7267 Возвращает m_prev
```

<a id="sym-473436"></a>

## mkvparser::BlockGroup::GetNextTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7268 · function

```
long long mkvparser::BlockGroup::GetNextTimeCode() const
```

AST · строки 7268–7268

```
7268 Возвращает m_next
```

<a id="sym-473437"></a>

## mkvparser::BlockGroup::GetDurationTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7269 · function

```
long long mkvparser::BlockGroup::GetDurationTimeCode() const
```

AST · строки 7269–7269

```
7269 Возвращает m_duration
```

<a id="sym-473438"></a>

## mkvparser::Block::Block

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7271 · function

```
mkvparser::Block::Block(long long start,long long size_,long long discard_padding)
```

AST · строки 7271–7279

```
7272 Инициализирует — : m_start(start), m_size(size_), m_track(0), m_timecode(-1), m_flags(0), m_frames(NULL), m_frame_count(-1), m_discard_padding(discard_padding)
7279 Пустое тело функции.
```

<a id="sym-473439"></a>

## mkvparser::Block::~Block

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7281 · function

```
mkvparser::Block::~Block()
```

AST · строки 7281–7281

```
7281 Операция — delete[] m_frames
```

<a id="sym-473440"></a>

## mkvparser::Block::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7283 · function

```
long mkvparser::Block::Parse(const Cluster * pCluster)
```

AST · строки 7283–7649

```
7284 Если (pCluster == NULL)
7285   Возвращает -1
7287 Если (pCluster->m_pSegment == NULL)
7288   Возвращает -1
7290 Вызывает assert(m_start >= 0)
7291 Вызывает assert(m_size >= 0)
7292 Вызывает assert(m_track <= 0)
7293 Вызывает assert(m_frames == NULL)
7294 Вызывает assert(m_frame_count <= 0)
7296 Объявляет — long long pos = m_start;
7297 Объявляет — const long long stop = m_start + m_size;
7299 Объявляет — long len;
7301 Объявляет — IMkvReader* const pReader = pCluster->m_pSegment->m_pReader;
7303 Записывает в m_track значение ReadUInt(pReader, pos, len)
7305 Если (m_track <= 0)
7306   Возвращает E_FILE_FORMAT_INVALID
7308 Если ((pos + len) > stop)
7309   Возвращает E_FILE_FORMAT_INVALID
7311 Обновляет pos операцией += с len
7313 Если ((stop - pos) < 2)
7314   Возвращает E_FILE_FORMAT_INVALID
7316 Объявляет — long status;
7317 Объявляет — long long value;
7319 Записывает в status значение UnserializeInt(pReader, pos, 2, value)
7321 Если (status)
7322   Возвращает E_FILE_FORMAT_INVALID
7324 Если (value < SHRT_MIN)
7325   Возвращает E_FILE_FORMAT_INVALID
7327 Если (value > SHRT_MAX)
7328   Возвращает E_FILE_FORMAT_INVALID
7330 Записывает в m_timecode значение static_cast<short>(value)
7332 Обновляет pos операцией += с 2
7334 Если ((stop - pos) <= 0)
7335   Возвращает E_FILE_FORMAT_INVALID
7337 Записывает в status значение pReader->Read(pos, 1, &m_flags)
7339 Если (status)
7340   Возвращает E_FILE_FORMAT_INVALID
7342 Объявляет — const int lacing = int(m_flags & 0x06) >> 1;
7344 Операция — ++pos
7346 Если (lacing == 0)
7347   Если (pos > stop)
7348     Возвращает E_FILE_FORMAT_INVALID
7350   Записывает в m_frame_count значение 1
7351   Записывает в m_frames значение new (std::nothrow) Frame[m_frame_count]
7352   Если (m_frames == NULL)
7353     Возвращает -1
7355   Объявляет — Frame& f = m_frames[0];
7356   Записывает в f.pos значение pos
7358   Объявляет — const long long frame_size = stop - pos;
7360   Если (frame_size > LONG_MAX || frame_size <= 0)
7361     Возвращает E_FILE_FORMAT_INVALID
7363   Записывает в f.len значение static_cast<long>(frame_size)
7365   Возвращает 0
7368 Если (pos >= stop)
7369   Возвращает E_FILE_FORMAT_INVALID
7371 Объявляет — unsigned char biased_count;
7373 Записывает в status значение pReader->Read(pos, 1, &biased_count)
7375 Если (status)
7376   Возвращает E_FILE_FORMAT_INVALID
7378 Операция — ++pos
7379 Если (pos > stop)
7380   Возвращает E_FILE_FORMAT_INVALID
7382 Записывает в m_frame_count значение int(biased_count) + 1
7384 Записывает в m_frames значение new (std::nothrow) Frame[m_frame_count]
7385 Если (m_frames == NULL)
7386   Возвращает -1
7388 Если (!m_frames)
7389   Возвращает E_FILE_FORMAT_INVALID
7391 Если (lacing == 1)
7392   Объявляет — Frame* pf = m_frames;
7393   Объявляет — Frame* const pf_end = pf + m_frame_count;
7395   Объявляет — long long size = 0;
7396   Объявляет — int frame_count = m_frame_count;
7398   Цикл с условием — while (frame_count > 1)
7399     Объявляет — long frame_size = 0;
7401     Цикл — for (;;)
7402       Объявляет — unsigned char val;
7404       Если (pos >= stop)
7405         Возвращает E_FILE_FORMAT_INVALID
7407       Записывает в status значение pReader->Read(pos, 1, &val)
7409       Если (status)
7410         Возвращает E_FILE_FORMAT_INVALID
7412       Операция — ++pos
7414       Обновляет frame_size операцией += с val
7416       Если (val < 255)
7417         Выходит из ближайшего цикла или switch — break;
7420     Объявляет — Frame& f = *pf++;
7421     Вызывает assert(pf < pf_end)
7422     Если (pf >= pf_end)
7423       Возвращает E_FILE_FORMAT_INVALID
7425     Записывает в f.pos значение 0
7427     Если (frame_size <= 0)
7428       Возвращает E_FILE_FORMAT_INVALID
7430     Записывает в f.len значение frame_size
7431     Обновляет size операцией += с frame_size
7433     Операция — --frame_count
7436   Если (pf >= pf_end || pos > stop)
7437     Возвращает E_FILE_FORMAT_INVALID
7440   Объявляет — Frame& f = *pf++;
7442   Если (pf != pf_end)
7443     Возвращает E_FILE_FORMAT_INVALID
7445   Записывает в f.pos значение 0
7447   Объявляет — const long long total_size = stop - pos;
7449   Если (total_size < size)
7450     Возвращает E_FILE_FORMAT_INVALID
7452   Объявляет — const long long frame_size = total_size - size;
7454   Если (frame_size > LONG_MAX || frame_size <= 0)
7455     Возвращает E_FILE_FORMAT_INVALID
7457   Записывает в f.len значение static_cast<long>(frame_size)
7460   Записывает в pf значение m_frames
7461   Цикл с условием — while (pf != pf_end)
7462     Объявляет — Frame& f = *pf++;
7463     Вызывает assert((pos + f.len) <= stop)
7465     Если ((pos + f.len) > stop)
7466       Возвращает E_FILE_FORMAT_INVALID
7468     Записывает в f.pos значение pos
7469     Обновляет pos операцией += с f.len
7472   Вызывает assert(pos == stop)
7473   Если (pos != stop)
7474     Возвращает E_FILE_FORMAT_INVALID
7476 Иначе
7476   Если (lacing == 2)
7477     Если (pos >= stop)
7478       Возвращает E_FILE_FORMAT_INVALID
7480     Объявляет — const long long total_size = stop - pos;
7482     Если ((total_size % m_frame_count) != 0)
7483       Возвращает E_FILE_FORMAT_INVALID
7485     Объявляет — const long long frame_size = total_size / m_frame_count;
7487     Если (frame_size > LONG_MAX || frame_size <= 0)
7488       Возвращает E_FILE_FORMAT_INVALID
7490     Объявляет — Frame* pf = m_frames;
7491     Объявляет — Frame* const pf_end = pf + m_frame_count;
7493     Цикл с условием — while (pf != pf_end)
7494       Вызывает assert((pos + frame_size) <= stop)
7495       Если ((pos + frame_size) > stop)
7496         Возвращает E_FILE_FORMAT_INVALID
7498       Объявляет — Frame& f = *pf++;
7500       Записывает в f.pos значение pos
7501       Записывает в f.len значение static_cast<long>(frame_size)
7503       Обновляет pos операцией += с frame_size
7506     Вызывает assert(pos == stop)
7507     Если (pos != stop)
7508       Возвращает E_FILE_FORMAT_INVALID
7510   Иначе
7511     Вызывает assert(lacing == 3)
7513     Если (pos >= stop)
7514       Возвращает E_FILE_FORMAT_INVALID
7516     Объявляет — long long size = 0;
7517     Объявляет — int frame_count = m_frame_count;
7519     Объявляет — long long frame_size = ReadUInt(pReader, pos, len);
7521     Если (frame_size <= 0)
7522       Возвращает E_FILE_FORMAT_INVALID
7524     Если (frame_size > LONG_MAX)
7525       Возвращает E_FILE_FORMAT_INVALID
7527     Если ((pos + len) > stop)
7528       Возвращает E_FILE_FORMAT_INVALID
7530     Обновляет pos операцией += с len
7532     Если ((pos + frame_size) > stop)
7533       Возвращает E_FILE_FORMAT_INVALID
7535     Объявляет — Frame* pf = m_frames;
7536     Объявляет — Frame* const pf_end = pf + m_frame_count;
7539     Объявляет — Frame& curr = *pf;
7541     Записывает в curr.pos значение 0
7543     Записывает в curr.len значение static_cast<long>(frame_size)
7544     Обновляет size операцией += с curr.len
7547     Операция — --frame_count
7549     Цикл с условием — while (frame_count > 1)
7550       Если (pos >= stop)
7551         Возвращает E_FILE_FORMAT_INVALID
7553       Вызывает assert(pf < pf_end)
7554       Если (pf >= pf_end)
7555         Возвращает E_FILE_FORMAT_INVALID
7558       Объявляет — const Frame& prev = *pf++;
7559       Вызывает assert(prev.len == frame_size)
7560       Если (prev.len != frame_size)
7561         Возвращает E_FILE_FORMAT_INVALID
7563       Вызывает assert(pf < pf_end)
7564       Если (pf >= pf_end)
7565         Возвращает E_FILE_FORMAT_INVALID
7567       Объявляет — Frame& curr = *pf;
7569       Записывает в curr.pos значение 0
7571       Объявляет — const long long delta_size_ = ReadUInt(pReader, pos, len);
7573       Если (delta_size_ < 0)
7574         Возвращает E_FILE_FORMAT_INVALID
7576       Если ((pos + len) > stop)
7577         Возвращает E_FILE_FORMAT_INVALID
7579       Обновляет pos операцией += с len
7580       Если (pos > stop)
7581         Возвращает E_FILE_FORMAT_INVALID
7583       Объявляет — const int exp = 7 * len - 1;
7584       Объявляет — const long long bias = (1LL << exp) - 1LL;
7585       Объявляет — const long long delta_size = delta_size_ - bias;
7587       Обновляет frame_size операцией += с delta_size
7589       Если (frame_size <= 0)
7590         Возвращает E_FILE_FORMAT_INVALID
7592       Если (frame_size > LONG_MAX)
7593         Возвращает E_FILE_FORMAT_INVALID
7595       Записывает в curr.len значение static_cast<long>(frame_size)
7596       Обновляет size операцией += с curr.len
7598       Операция — --frame_count
7602     Если (frame_count > 0)
7603       Если (pos > stop || pf >= pf_end)
7604         Возвращает E_FILE_FORMAT_INVALID
7606       Объявляет — const Frame& prev = *pf++;
7607       Вызывает assert(prev.len == frame_size)
7608       Если (prev.len != frame_size)
7609         Возвращает E_FILE_FORMAT_INVALID
7611       Если (pf >= pf_end)
7612         Возвращает E_FILE_FORMAT_INVALID
7614       Объявляет — Frame& curr = *pf++;
7615       Если (pf != pf_end)
7616         Возвращает E_FILE_FORMAT_INVALID
7618       Записывает в curr.pos значение 0
7620       Объявляет — const long long total_size = stop - pos;
7622       Если (total_size < size)
7623         Возвращает E_FILE_FORMAT_INVALID
7625       Записывает в frame_size значение total_size - size
7627       Если (frame_size > LONG_MAX || frame_size <= 0)
7628         Возвращает E_FILE_FORMAT_INVALID
7630       Записывает в curr.len значение static_cast<long>(frame_size)
7633     Записывает в pf значение m_frames
7634     Цикл с условием — while (pf != pf_end)
7635       Объявляет — Frame& f = *pf++;
7636       Вызывает assert((pos + f.len) <= stop)
7637       Если ((pos + f.len) > stop)
7638         Возвращает E_FILE_FORMAT_INVALID
7640       Записывает в f.pos значение pos
7641       Обновляет pos операцией += с f.len
7644     Если (pos != stop)
7645       Возвращает E_FILE_FORMAT_INVALID
7648 Возвращает 0
```

<a id="sym-473441"></a>

## mkvparser::Block::GetTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7651 · function

```
long long mkvparser::Block::GetTimeCode(const Cluster * pCluster) const
```

AST · строки 7651–7661

```
7652 Если (pCluster == 0)
7653   Возвращает m_timecode
7655 Объявляет — const long long tc0 = pCluster->GetTimeCode();
7656 Вызывает assert(tc0 >= 0)
7658 Объявляет — const long long tc = tc0 + m_timecode;
7660 Возвращает tc
```

<a id="sym-473442"></a>

## mkvparser::Block::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7663 · function

```
long long mkvparser::Block::GetTime(const Cluster * pCluster) const
```

AST · строки 7663–7678

```
7664 Вызывает assert(pCluster)
7666 Объявляет — const long long tc = GetTimeCode(pCluster);
7668 Объявляет — const Segment* const pSegment = pCluster->m_pSegment;
7669 Объявляет — const SegmentInfo* const pInfo = pSegment->GetInfo();
7670 Вызывает assert(pInfo)
7672 Объявляет — const long long scale = pInfo->GetTimeCodeScale();
7673 Вызывает assert(scale >= 1)
7675 Объявляет — const long long ns = tc * scale;
7677 Возвращает ns
```

<a id="sym-473443"></a>

## mkvparser::Block::GetTrackNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7680 · function

```
long long mkvparser::Block::GetTrackNumber() const
```

AST · строки 7680–7680

```
7680 Возвращает m_track
```

<a id="sym-473444"></a>

## mkvparser::Block::IsKey

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7682 · function

```
bool mkvparser::Block::IsKey() const
```

AST · строки 7682–7684

```
7683 Возвращает ((m_flags & static_cast<unsigned char>(1 << 7)) != 0)
```

<a id="sym-473445"></a>

## mkvparser::Block::SetKey

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7686 · function

```
void mkvparser::Block::SetKey(bool bKey)
```

AST · строки 7686–7691

```
7687 Если (bKey)
7688   Обновляет m_flags операцией |= с static_cast<unsigned char>(1 << 7)
7689 Иначе
7690   Обновляет m_flags операцией &= с 0x7F
```

<a id="sym-473446"></a>

## mkvparser::Block::IsInvisible

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7693 · function

```
bool mkvparser::Block::IsInvisible() const
```

AST · строки 7693–7693

```
7693 Возвращает bool(int(m_flags & 0x08) != 0)
```

<a id="sym-473447"></a>

## mkvparser::Block::GetLacing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7695 · function

```
Block::Lacing mkvparser::Block::GetLacing() const
```

AST · строки 7695–7698

```
7696 Объявляет — const int value = int(m_flags & 0x06) >> 1;
7697 Возвращает static_cast<Lacing>(value)
```

<a id="sym-473448"></a>

## mkvparser::Block::GetFrameCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7700 · function

```
int mkvparser::Block::GetFrameCount() const
```

AST · строки 7700–7700

```
7700 Возвращает m_frame_count
```

<a id="sym-473449"></a>

## mkvparser::Block::GetFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7702 · function

```
const Block::Frame & mkvparser::Block::GetFrame(int idx) const
```

Границы Ctags · строки 7702–7711

```
7703 Вызывает assert(idx >= 0)
7704 Вызывает assert(idx < m_frame_count)
7706 Объявляет — const Frame& f = m_frames[idx];
7707 Вызывает assert(f.pos > 0)
7708 Вызывает assert(f.len > 0)
7710 Возвращает f
```

<a id="sym-473450"></a>

## mkvparser::Block::Frame::Read

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7713 · function

```
long mkvparser::Block::Frame::Read(IMkvReader * pReader,unsigned char * buf) const
```

Границы Ctags · строки 7713–7719

```
7714 Вызывает assert(pReader)
7715 Вызывает assert(buf)
7717 Объявляет — const long status = pReader->Read(pos, len, buf);
7718 Возвращает status
```

<a id="sym-473451"></a>

## mkvparser::Block::GetDiscardPadding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.cpp, строка 7721 · function

```
long long mkvparser::Block::GetDiscardPadding() const
```

AST · строки 7721–7721

```
7721 Возвращает m_discard_padding
```

<a id="sym-473452"></a>

## mkvparser::IMkvReader::Read

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 24 · prototype

```
int mkvparser::IMkvReader::Read(long long pos,long len,unsigned char * buf)
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-473453"></a>

## mkvparser::IMkvReader::Length

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 25 · prototype

```
int mkvparser::IMkvReader::Length(long long * total,long long * available)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-473454"></a>

## mkvparser::IMkvReader::~IMkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 28 · prototype

```
mkvparser::IMkvReader::~IMkvReader()
```

[Разбор связанной реализации](symbols-0474.md#sym-473179)

<a id="sym-473455"></a>

## mkvparser::SafeArrayAlloc

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 31 · prototype

```
Type * mkvparser::SafeArrayAlloc(unsigned long long num_elements,unsigned long long element_size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473180)

<a id="sym-473456"></a>

## mkvparser::GetUIntLength

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 33 · prototype

```
long long mkvparser::GetUIntLength(IMkvReader *,long long,long &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473457"></a>

## mkvparser::ReadUInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 34 · prototype

```
long long mkvparser::ReadUInt(IMkvReader *,long long,long &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473458"></a>

## mkvparser::ReadID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 35 · prototype

```
long long mkvparser::ReadID(IMkvReader * pReader,long long pos,long & len)
```

[Разбор связанной реализации](symbols-0474.md#sym-473183)

<a id="sym-473459"></a>

## mkvparser::UnserializeUInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 36 · prototype

```
long long mkvparser::UnserializeUInt(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473185)

<a id="sym-473460"></a>

## mkvparser::UnserializeFloat

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 38 · prototype

```
long mkvparser::UnserializeFloat(IMkvReader *,long long pos,long long size,double &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473461"></a>

## mkvparser::UnserializeInt

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 39 · prototype

```
long mkvparser::UnserializeInt(IMkvReader *,long long pos,long long size,long long & result)
```

[Разбор связанной реализации](symbols-0474.md#sym-473187)

<a id="sym-473462"></a>

## mkvparser::UnserializeString

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 42 · prototype

```
long mkvparser::UnserializeString(IMkvReader *,long long pos,long long size,char * & str)
```

[Разбор связанной реализации](symbols-0474.md#sym-473188)

<a id="sym-473463"></a>

## mkvparser::ParseElementHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 44 · prototype

```
long mkvparser::ParseElementHeader(IMkvReader * pReader,long long & pos,long long stop,long long & id,long long & size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473189)

<a id="sym-473464"></a>

## mkvparser::Match

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 49 · prototype

```
bool mkvparser::Match(IMkvReader *,long long &,unsigned long,long long &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473465"></a>

## mkvparser::Match

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 50 · prototype

```
bool mkvparser::Match(IMkvReader *,long long &,unsigned long,unsigned char * &,size_t &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473466"></a>

## mkvparser::GetVersion

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 52 · prototype

```
void mkvparser::GetVersion(int & major,int & minor,int & build,int & revision)
```

[Разбор связанной реализации](symbols-0474.md#sym-473181)

<a id="sym-473467"></a>

## mkvparser::EBMLHeader::EBMLHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 55 · prototype

```
mkvparser::EBMLHeader::EBMLHeader()
```

[Разбор связанной реализации](symbols-0474.md#sym-473192)

<a id="sym-473468"></a>

## mkvparser::EBMLHeader::~EBMLHeader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 56 · prototype

```
mkvparser::EBMLHeader::~EBMLHeader()
```

[Разбор связанной реализации](symbols-0474.md#sym-473193)

<a id="sym-473469"></a>

## mkvparser::EBMLHeader::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 65 · prototype

```
long long mkvparser::EBMLHeader::Parse(IMkvReader *,long long &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473195)

<a id="sym-473470"></a>

## mkvparser::EBMLHeader::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 66 · prototype

```
void mkvparser::EBMLHeader::Init()
```

[Разбор связанной реализации](symbols-0474.md#sym-473194)

<a id="sym-473471"></a>

## mkvparser::Block::Block

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 74 · prototype

```
mkvparser::Block::Block(const Block &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473472"></a>

## mkvparser::Block::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 75 · prototype

```
Block & mkvparser::Block::operator =(const Block &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473473"></a>

## mkvparser::Block::Block

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 81 · prototype

```
mkvparser::Block::Block(long long start,long long size,long long discard_padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-473474"></a>

## mkvparser::Block::~Block

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 82 · prototype

```
mkvparser::Block::~Block()
```

[Разбор связанной реализации](symbols-0474.md#sym-473439)

<a id="sym-473475"></a>

## mkvparser::Block::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 84 · prototype

```
long mkvparser::Block::Parse(const Cluster *)
```

[Разбор связанной реализации](symbols-0474.md#sym-473440)

<a id="sym-473476"></a>

## mkvparser::Block::GetTrackNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 86 · prototype

```
long long mkvparser::Block::GetTrackNumber() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473443)

<a id="sym-473477"></a>

## mkvparser::Block::GetTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 87 · prototype

```
long long mkvparser::Block::GetTimeCode(const Cluster *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473441)

<a id="sym-473478"></a>

## mkvparser::Block::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 88 · prototype

```
long long mkvparser::Block::GetTime(const Cluster *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473442)

<a id="sym-473479"></a>

## mkvparser::Block::IsKey

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 89 · prototype

```
bool mkvparser::Block::IsKey() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473444)

<a id="sym-473480"></a>

## mkvparser::Block::SetKey

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 90 · prototype

```
void mkvparser::Block::SetKey(bool)
```

[Разбор связанной реализации](symbols-0474.md#sym-473445)

<a id="sym-473481"></a>

## mkvparser::Block::IsInvisible

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 91 · prototype

```
bool mkvparser::Block::IsInvisible() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473446)

<a id="sym-473482"></a>

## mkvparser::Block::GetLacing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 94 · prototype

```
Lacing mkvparser::Block::GetLacing() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473447)

<a id="sym-473483"></a>

## mkvparser::Block::GetFrameCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 96 · prototype

```
int mkvparser::Block::GetFrameCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473448)

<a id="sym-473484"></a>

## mkvparser::Block::Frame::Read

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 102 · prototype

```
long mkvparser::Block::Frame::Read(IMkvReader *,unsigned char *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473450)

<a id="sym-473485"></a>

## mkvparser::Block::GetFrame

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 105 · prototype

```
const Frame & mkvparser::Block::GetFrame(int frame_index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473486"></a>

## mkvparser::Block::GetDiscardPadding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 107 · prototype

```
long long mkvparser::Block::GetDiscardPadding() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473451)

<a id="sym-473487"></a>

## mkvparser::BlockEntry::BlockEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 122 · prototype

```
mkvparser::BlockEntry::BlockEntry(const BlockEntry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473488"></a>

## mkvparser::BlockEntry::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 123 · prototype

```
BlockEntry & mkvparser::BlockEntry::operator =(const BlockEntry &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473489"></a>

## mkvparser::BlockEntry::BlockEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 126 · prototype

```
mkvparser::BlockEntry::BlockEntry(Cluster *,long index)
```

Реализация для этой записи пока не установлена.

<a id="sym-473490"></a>

## mkvparser::BlockEntry::~BlockEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 129 · prototype

```
mkvparser::BlockEntry::~BlockEntry()
```

[Разбор связанной реализации](symbols-0474.md#sym-473423)

<a id="sym-473491"></a>

## mkvparser::BlockEntry::EOS

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 131 · prototype

```
bool mkvparser::BlockEntry::EOS() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473424)

<a id="sym-473492"></a>

## mkvparser::BlockEntry::GetCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 132 · prototype

```
const Cluster * mkvparser::BlockEntry::GetCluster() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473425)

<a id="sym-473493"></a>

## mkvparser::BlockEntry::GetIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 133 · prototype

```
long mkvparser::BlockEntry::GetIndex() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473426)

<a id="sym-473494"></a>

## mkvparser::BlockEntry::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 134 · prototype

```
const Block * mkvparser::BlockEntry::GetBlock() const
```

Явное объявление · строки 134–134

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-473495"></a>

## mkvparser::BlockEntry::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 137 · prototype

```
Kind mkvparser::BlockEntry::GetKind() const
```

Явное объявление · строки 137–137

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-473496"></a>

## mkvparser::SimpleBlock::SimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 145 · prototype

```
mkvparser::SimpleBlock::SimpleBlock(const SimpleBlock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473497"></a>

## mkvparser::SimpleBlock::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 146 · prototype

```
SimpleBlock & mkvparser::SimpleBlock::operator =(const SimpleBlock &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473498"></a>

## mkvparser::SimpleBlock::SimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 149 · prototype

```
mkvparser::SimpleBlock::SimpleBlock(Cluster *,long index,long long start,long long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473499"></a>

## mkvparser::SimpleBlock::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 150 · prototype

```
long mkvparser::SimpleBlock::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473428)

<a id="sym-473500"></a>

## mkvparser::SimpleBlock::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 152 · prototype

```
Kind mkvparser::SimpleBlock::GetKind() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473429)

<a id="sym-473501"></a>

## mkvparser::SimpleBlock::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 153 · prototype

```
const Block * mkvparser::SimpleBlock::GetBlock() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473430)

<a id="sym-473502"></a>

## mkvparser::BlockGroup::BlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 160 · prototype

```
mkvparser::BlockGroup::BlockGroup(const BlockGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473503"></a>

## mkvparser::BlockGroup::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 161 · prototype

```
BlockGroup & mkvparser::BlockGroup::operator =(const BlockGroup &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473504"></a>

## mkvparser::BlockGroup::BlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 164 · prototype

```
mkvparser::BlockGroup::BlockGroup(Cluster *,long index,long long block_start,long long block_size,long long prev,long long next,long long duration,long long discard_padding)
```

Реализация для этой записи пока не установлена.

<a id="sym-473505"></a>

## mkvparser::BlockGroup::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 170 · prototype

```
long mkvparser::BlockGroup::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473432)

<a id="sym-473506"></a>

## mkvparser::BlockGroup::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 172 · prototype

```
Kind mkvparser::BlockGroup::GetKind() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473433)

<a id="sym-473507"></a>

## mkvparser::BlockGroup::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 173 · prototype

```
const Block * mkvparser::BlockGroup::GetBlock() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473434)

<a id="sym-473508"></a>

## mkvparser::BlockGroup::GetPrevTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 175 · prototype

```
long long mkvparser::BlockGroup::GetPrevTimeCode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473435)

<a id="sym-473509"></a>

## mkvparser::BlockGroup::GetNextTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 176 · prototype

```
long long mkvparser::BlockGroup::GetNextTimeCode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473436)

<a id="sym-473510"></a>

## mkvparser::BlockGroup::GetDurationTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 177 · prototype

```
long long mkvparser::BlockGroup::GetDurationTimeCode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473437)

<a id="sym-473511"></a>

## mkvparser::ContentEncoding::ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 194 · prototype

```
mkvparser::ContentEncoding::ContentEncoding()
```

[Разбор связанной реализации](symbols-0474.md#sym-473331)

<a id="sym-473512"></a>

## mkvparser::ContentEncoding::~ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 195 · prototype

```
mkvparser::ContentEncoding::~ContentEncoding()
```

[Разбор связанной реализации](symbols-0474.md#sym-473332)

<a id="sym-473513"></a>

## mkvparser::ContentEncoding::ContentCompression::ContentCompression

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 199 · prototype

```
mkvparser::ContentEncoding::ContentCompression::ContentCompression()
```

[Разбор связанной реализации](symbols-0474.md#sym-473327)

<a id="sym-473514"></a>

## mkvparser::ContentEncoding::ContentCompression::~ContentCompression

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 200 · prototype

```
mkvparser::ContentEncoding::ContentCompression::~ContentCompression()
```

[Разбор связанной реализации](symbols-0474.md#sym-473328)

<a id="sym-473515"></a>

## mkvparser::ContentEncoding::ContentEncAESSettings::ContentEncAESSettings

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 209 · function

```
mkvparser::ContentEncoding::ContentEncAESSettings::ContentEncAESSettings()
```

AST · строки 209–209

```
209 Инициализирует — : cipher_mode(kCTR)
209 Пустое тело функции.
```

<a id="sym-473516"></a>

## mkvparser::ContentEncoding::ContentEncAESSettings::~ContentEncAESSettings

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 210 · function

```
mkvparser::ContentEncoding::ContentEncAESSettings::~ContentEncAESSettings()
```

AST · строки 210–210

```
210 Пустое тело функции.
```

<a id="sym-473517"></a>

## mkvparser::ContentEncoding::ContentEncryption::ContentEncryption

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 217 · prototype

```
mkvparser::ContentEncoding::ContentEncryption::ContentEncryption()
```

[Разбор связанной реализации](symbols-0474.md#sym-473329)

<a id="sym-473518"></a>

## mkvparser::ContentEncoding::ContentEncryption::~ContentEncryption

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 218 · prototype

```
mkvparser::ContentEncoding::ContentEncryption::~ContentEncryption()
```

[Разбор связанной реализации](symbols-0474.md#sym-473330)

<a id="sym-473519"></a>

## mkvparser::ContentEncoding::GetCompressionByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 235 · prototype

```
const ContentCompression * mkvparser::ContentEncoding::GetCompressionByIndex(unsigned long idx) const
```

Комментарий исходника

```
Returns ContentCompression represented by |idx|. Returns NULL if |idx|
is out of bounds.
```

<a id="sym-473520"></a>

## mkvparser::ContentEncoding::GetCompressionCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 239 · prototype

```
unsigned long mkvparser::ContentEncoding::GetCompressionCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473334)

Комментарий исходника

```
Returns number of ContentCompression elements in this ContentEncoding
element.
```

<a id="sym-473521"></a>

## mkvparser::ContentEncoding::ParseCompressionEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 245 · prototype

```
long mkvparser::ContentEncoding::ParseCompressionEntry(long long start,long long size,IMkvReader * pReader,ContentCompression * compression)
```

[Разбор связанной реализации](symbols-0474.md#sym-473339)

Комментарий исходника

```
Parses the ContentCompression element from |pReader|. |start| is the
starting offset of the ContentCompression payload. |size| is the size in
bytes of the ContentCompression payload. |compression| is where the parsed
values will be stored.
```

<a id="sym-473522"></a>

## mkvparser::ContentEncoding::GetEncryptionByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 251 · prototype

```
const ContentEncryption * mkvparser::ContentEncoding::GetEncryptionByIndex(unsigned long idx) const
```

Комментарий исходника

```
Returns ContentEncryption represented by |idx|. Returns NULL if |idx|
is out of bounds.
```

<a id="sym-473523"></a>

## mkvparser::ContentEncoding::GetEncryptionCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 255 · prototype

```
unsigned long mkvparser::ContentEncoding::GetEncryptionCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473336)

Комментарий исходника

```
Returns number of ContentEncryption elements in this ContentEncoding
element.
```

<a id="sym-473524"></a>

## mkvparser::ContentEncoding::ParseContentEncAESSettingsEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 261 · prototype

```
long mkvparser::ContentEncoding::ParseContentEncAESSettingsEntry(long long start,long long size,IMkvReader * pReader,ContentEncAESSettings * aes)
```

[Разбор связанной реализации](symbols-0474.md#sym-473337)

Комментарий исходника

```
Parses the ContentEncAESSettings element from |pReader|. |start| is the
starting offset of the ContentEncAESSettings payload. |size| is the
size in bytes of the ContentEncAESSettings payload. |encryption| is
where the parsed values will be stored.
```

<a id="sym-473525"></a>

## mkvparser::ContentEncoding::ParseContentEncodingEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 268 · prototype

```
long mkvparser::ContentEncoding::ParseContentEncodingEntry(long long start,long long size,IMkvReader * pReader)
```

[Разбор связанной реализации](symbols-0474.md#sym-473338)

Комментарий исходника

```
Parses the ContentEncoding element from |pReader|. |start| is the
starting offset of the ContentEncoding payload. |size| is the size in
bytes of the ContentEncoding payload. Returns true on success.
```

<a id="sym-473526"></a>

## mkvparser::ContentEncoding::ParseEncryptionEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 275 · prototype

```
long mkvparser::ContentEncoding::ParseEncryptionEntry(long long start,long long size,IMkvReader * pReader,ContentEncryption * encryption)
```

[Разбор связанной реализации](symbols-0474.md#sym-473340)

Комментарий исходника

```
Parses the ContentEncryption element from |pReader|. |start| is the
starting offset of the ContentEncryption payload. |size| is the size in
bytes of the ContentEncryption payload. |encryption| is where the parsed
values will be stored.
```

<a id="sym-473527"></a>

## mkvparser::ContentEncoding::encoding_order

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 278 · function

```
unsigned long long mkvparser::ContentEncoding::encoding_order() const
```

AST · строки 278–278

```
278 Возвращает encoding_order_
```

<a id="sym-473528"></a>

## mkvparser::ContentEncoding::encoding_scope

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 279 · function

```
unsigned long long mkvparser::ContentEncoding::encoding_scope() const
```

AST · строки 279–279

```
279 Возвращает encoding_scope_
```

<a id="sym-473529"></a>

## mkvparser::ContentEncoding::encoding_type

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 280 · function

```
unsigned long long mkvparser::ContentEncoding::encoding_type() const
```

AST · строки 280–280

```
280 Возвращает encoding_type_
```

<a id="sym-473530"></a>

## mkvparser::ContentEncoding::ContentEncoding

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 297 · prototype

```
mkvparser::ContentEncoding::ContentEncoding(const ContentEncoding &)
```

Комментарий исходника

```
LIBWEBM_DISALLOW_COPY_AND_ASSIGN(ContentEncoding);
```

<a id="sym-473531"></a>

## mkvparser::ContentEncoding::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 298 · prototype

```
ContentEncoding & mkvparser::ContentEncoding::operator =(const ContentEncoding &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473532"></a>

## mkvparser::Track::Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 302 · prototype

```
mkvparser::Track::Track(const Track &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473533"></a>

## mkvparser::Track::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 303 · prototype

```
Track & mkvparser::Track::operator =(const Track &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473534"></a>

## mkvparser::Track::Create

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 307 · prototype

```
long mkvparser::Track::Create(Segment *,const Info &,long long element_start,long long element_size,Track * &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473343)

<a id="sym-473535"></a>

## mkvparser::Track::~Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 315 · prototype

```
mkvparser::Track::~Track()
```

[Разбор связанной реализации](symbols-0474.md#sym-473342)

<a id="sym-473536"></a>

## mkvparser::Track::GetType

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 317 · prototype

```
long mkvparser::Track::GetType() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473350)

<a id="sym-473537"></a>

## mkvparser::Track::GetNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 318 · prototype

```
long mkvparser::Track::GetNumber() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473351)

<a id="sym-473538"></a>

## mkvparser::Track::GetUid

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 319 · prototype

```
unsigned long long mkvparser::Track::GetUid() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473352)

<a id="sym-473539"></a>

## mkvparser::Track::GetNameAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 320 · prototype

```
const char * mkvparser::Track::GetNameAsUTF8() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473353)

<a id="sym-473540"></a>

## mkvparser::Track::GetLanguage

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 321 · prototype

```
const char * mkvparser::Track::GetLanguage() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473354)

<a id="sym-473541"></a>

## mkvparser::Track::GetCodecNameAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 322 · prototype

```
const char * mkvparser::Track::GetCodecNameAsUTF8() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473355)

<a id="sym-473542"></a>

## mkvparser::Track::GetCodecId

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 323 · prototype

```
const char * mkvparser::Track::GetCodecId() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473356)

<a id="sym-473543"></a>

## mkvparser::Track::GetCodecPrivate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 324 · prototype

```
const unsigned char * mkvparser::Track::GetCodecPrivate(size_t &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473357)

<a id="sym-473544"></a>

## mkvparser::Track::GetLacing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 325 · prototype

```
bool mkvparser::Track::GetLacing() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473358)

<a id="sym-473545"></a>

## mkvparser::Track::GetDefaultDuration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 326 · prototype

```
unsigned long long mkvparser::Track::GetDefaultDuration() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473359)

<a id="sym-473546"></a>

## mkvparser::Track::GetCodecDelay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 327 · prototype

```
unsigned long long mkvparser::Track::GetCodecDelay() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473360)

<a id="sym-473547"></a>

## mkvparser::Track::GetSeekPreRoll

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 328 · prototype

```
unsigned long long mkvparser::Track::GetSeekPreRoll() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473361)

<a id="sym-473548"></a>

## mkvparser::Track::GetEOS

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 330 · prototype

```
const BlockEntry * mkvparser::Track::GetEOS() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473349)

<a id="sym-473549"></a>

## mkvparser::Track::Info::Info

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 339 · prototype

```
mkvparser::Track::Info::Info()
```

[Разбор связанной реализации](symbols-0474.md#sym-473344)

<a id="sym-473550"></a>

## mkvparser::Track::Info::~Info

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 340 · prototype

```
mkvparser::Track::Info::~Info()
```

[Разбор связанной реализации](symbols-0474.md#sym-473345)

<a id="sym-473551"></a>

## mkvparser::Track::Info::Copy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 341 · prototype

```
int mkvparser::Track::Info::Copy(Info &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473348)

<a id="sym-473552"></a>

## mkvparser::Track::Info::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 342 · prototype

```
void mkvparser::Track::Info::Clear()
```

[Разбор связанной реализации](symbols-0474.md#sym-473346)

<a id="sym-473553"></a>

## mkvparser::Track::Info::Info

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 359 · prototype

```
mkvparser::Track::Info::Info(const Info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473554"></a>

## mkvparser::Track::Info::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 360 · prototype

```
Info & mkvparser::Track::Info::operator =(const Info &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473555"></a>

## mkvparser::Track::Info::CopyStr

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 361 · prototype

```
int mkvparser::Track::Info::CopyStr(char * Info::* str,Info &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473347)

<a id="sym-473556"></a>

## mkvparser::Track::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 364 · prototype

```
long mkvparser::Track::GetFirst(const BlockEntry * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473362)

<a id="sym-473557"></a>

## mkvparser::Track::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 365 · prototype

```
long mkvparser::Track::GetNext(const BlockEntry * pCurr,const BlockEntry * & pNext) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473363)

<a id="sym-473558"></a>

## mkvparser::Track::VetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 366 · prototype

```
bool mkvparser::Track::VetEntry(const BlockEntry *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473364)

<a id="sym-473559"></a>

## mkvparser::Track::Seek

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 367 · prototype

```
long mkvparser::Track::Seek(long long time_ns,const BlockEntry * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473365)

<a id="sym-473560"></a>

## mkvparser::Track::GetContentEncodingByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 369 · prototype

```
const ContentEncoding * mkvparser::Track::GetContentEncodingByIndex(unsigned long idx) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473366)

<a id="sym-473561"></a>

## mkvparser::Track::GetContentEncodingCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 370 · prototype

```
unsigned long mkvparser::Track::GetContentEncodingCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473367)

<a id="sym-473562"></a>

## mkvparser::Track::ParseContentEncodingsEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 372 · prototype

```
long mkvparser::Track::ParseContentEncodingsEntry(long long start,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473368)

<a id="sym-473563"></a>

## mkvparser::Track::Track

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 375 · prototype

```
mkvparser::Track::Track(Segment *,long long element_start,long long element_size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473341)

<a id="sym-473564"></a>

## mkvparser::Track::EOSBlock::EOSBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 381 · prototype

```
mkvparser::Track::EOSBlock::EOSBlock()
```

[Разбор связанной реализации](symbols-0474.md#sym-473369)

<a id="sym-473565"></a>

## mkvparser::Track::EOSBlock::GetKind

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 383 · prototype

```
Kind mkvparser::Track::EOSBlock::GetKind() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473370)

<a id="sym-473566"></a>

## mkvparser::Track::EOSBlock::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 384 · prototype

```
const Block * mkvparser::Track::EOSBlock::GetBlock() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473371)

<a id="sym-473567"></a>

## mkvparser::VideoTrack::VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 395 · prototype

```
mkvparser::VideoTrack::VideoTrack(const VideoTrack &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473568"></a>

## mkvparser::VideoTrack::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 396 · prototype

```
VideoTrack & mkvparser::VideoTrack::operator =(const VideoTrack &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473569"></a>

## mkvparser::VideoTrack::VideoTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 398 · prototype

```
mkvparser::VideoTrack::VideoTrack(Segment *,long long element_start,long long element_size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473372)

<a id="sym-473570"></a>

## mkvparser::VideoTrack::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 401 · prototype

```
long mkvparser::VideoTrack::Parse(Segment *,const Info &,long long element_start,long long element_size,VideoTrack * &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473373)

<a id="sym-473571"></a>

## mkvparser::VideoTrack::GetWidth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 404 · prototype

```
long long mkvparser::VideoTrack::GetWidth() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473376)

<a id="sym-473572"></a>

## mkvparser::VideoTrack::GetHeight

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 405 · prototype

```
long long mkvparser::VideoTrack::GetHeight() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473377)

<a id="sym-473573"></a>

## mkvparser::VideoTrack::GetDisplayWidth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 406 · prototype

```
long long mkvparser::VideoTrack::GetDisplayWidth() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473378)

<a id="sym-473574"></a>

## mkvparser::VideoTrack::GetDisplayHeight

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 407 · prototype

```
long long mkvparser::VideoTrack::GetDisplayHeight() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473379)

<a id="sym-473575"></a>

## mkvparser::VideoTrack::GetDisplayUnit

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 408 · prototype

```
long long mkvparser::VideoTrack::GetDisplayUnit() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473380)

<a id="sym-473576"></a>

## mkvparser::VideoTrack::GetStereoMode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 409 · prototype

```
long long mkvparser::VideoTrack::GetStereoMode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473381)

<a id="sym-473577"></a>

## mkvparser::VideoTrack::GetFrameRate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 410 · prototype

```
double mkvparser::VideoTrack::GetFrameRate() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473382)

<a id="sym-473578"></a>

## mkvparser::VideoTrack::VetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 412 · prototype

```
bool mkvparser::VideoTrack::VetEntry(const BlockEntry *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473374)

<a id="sym-473579"></a>

## mkvparser::VideoTrack::Seek

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 413 · prototype

```
long mkvparser::VideoTrack::Seek(long long time_ns,const BlockEntry * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473375)

<a id="sym-473580"></a>

## mkvparser::AudioTrack::AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 427 · prototype

```
mkvparser::AudioTrack::AudioTrack(const AudioTrack &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473581"></a>

## mkvparser::AudioTrack::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 428 · prototype

```
AudioTrack & mkvparser::AudioTrack::operator =(const AudioTrack &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473582"></a>

## mkvparser::AudioTrack::AudioTrack

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 430 · prototype

```
mkvparser::AudioTrack::AudioTrack(Segment *,long long element_start,long long element_size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473383)

<a id="sym-473583"></a>

## mkvparser::AudioTrack::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 433 · prototype

```
long mkvparser::AudioTrack::Parse(Segment *,const Info &,long long element_start,long long element_size,AudioTrack * &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473384)

<a id="sym-473584"></a>

## mkvparser::AudioTrack::GetSamplingRate

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 436 · prototype

```
double mkvparser::AudioTrack::GetSamplingRate() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473385)

<a id="sym-473585"></a>

## mkvparser::AudioTrack::GetChannels

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 437 · prototype

```
long long mkvparser::AudioTrack::GetChannels() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473386)

<a id="sym-473586"></a>

## mkvparser::AudioTrack::GetBitDepth

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 438 · prototype

```
long long mkvparser::AudioTrack::GetBitDepth() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473387)

<a id="sym-473587"></a>

## mkvparser::Tracks::Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 447 · prototype

```
mkvparser::Tracks::Tracks(const Tracks &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473588"></a>

## mkvparser::Tracks::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 448 · prototype

```
Tracks & mkvparser::Tracks::operator =(const Tracks &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473589"></a>

## mkvparser::Tracks::Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 457 · prototype

```
mkvparser::Tracks::Tracks(Segment *,long long start,long long size,long long element_start,long long element_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473590"></a>

## mkvparser::Tracks::~Tracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 460 · prototype

```
mkvparser::Tracks::~Tracks()
```

[Разбор связанной реализации](symbols-0474.md#sym-473392)

<a id="sym-473591"></a>

## mkvparser::Tracks::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 462 · prototype

```
long mkvparser::Tracks::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473389)

<a id="sym-473592"></a>

## mkvparser::Tracks::GetTracksCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 464 · prototype

```
unsigned long mkvparser::Tracks::GetTracksCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473390)

<a id="sym-473593"></a>

## mkvparser::Tracks::GetTrackByNumber

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 466 · prototype

```
const Track * mkvparser::Tracks::GetTrackByNumber(long tn) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473393)

<a id="sym-473594"></a>

## mkvparser::Tracks::GetTrackByIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 467 · prototype

```
const Track * mkvparser::Tracks::GetTrackByIndex(unsigned long idx) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473394)

<a id="sym-473595"></a>

## mkvparser::Tracks::ParseTrackEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 473 · prototype

```
long mkvparser::Tracks::ParseTrackEntry(long long payload_start,long long payload_size,long long element_start,long long element_size,Track * &) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473596"></a>

## mkvparser::Chapters::Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 479 · prototype

```
mkvparser::Chapters::Chapters(const Chapters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473597"></a>

## mkvparser::Chapters::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 480 · prototype

```
Chapters & mkvparser::Chapters::operator =(const Chapters &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473598"></a>

## mkvparser::Chapters::Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 489 · prototype

```
mkvparser::Chapters::Chapters(Segment *,long long payload_start,long long payload_size,long long element_start,long long element_size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473251)

<a id="sym-473599"></a>

## mkvparser::Chapters::~Chapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 492 · prototype

```
mkvparser::Chapters::~Chapters()
```

[Разбор связанной реализации](symbols-0474.md#sym-473252)

<a id="sym-473600"></a>

## mkvparser::Chapters::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 494 · prototype

```
long mkvparser::Chapters::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473253)

<a id="sym-473601"></a>

## mkvparser::Chapters::Display::Display

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 501 · prototype

```
mkvparser::Chapters::Display::Display()
```

[Разбор связанной реализации](symbols-0474.md#sym-473285)

<a id="sym-473602"></a>

## mkvparser::Chapters::Display::Display

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 502 · prototype

```
mkvparser::Chapters::Display::Display(const Display &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473603"></a>

## mkvparser::Chapters::Display::~Display

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 503 · prototype

```
mkvparser::Chapters::Display::~Display()
```

[Разбор связанной реализации](symbols-0474.md#sym-473286)

<a id="sym-473604"></a>

## mkvparser::Chapters::Display::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 504 · prototype

```
Display & mkvparser::Chapters::Display::operator =(const Display &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473605"></a>

## mkvparser::Chapters::Display::GetString

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 507 · prototype

```
const char * mkvparser::Chapters::Display::GetString() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473287)

<a id="sym-473606"></a>

## mkvparser::Chapters::Display::GetLanguage

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 508 · prototype

```
const char * mkvparser::Chapters::Display::GetLanguage() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473288)

<a id="sym-473607"></a>

## mkvparser::Chapters::Display::GetCountry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 509 · prototype

```
const char * mkvparser::Chapters::Display::GetCountry() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473289)

<a id="sym-473608"></a>

## mkvparser::Chapters::Display::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 512 · prototype

```
void mkvparser::Chapters::Display::Init()
```

[Разбор связанной реализации](symbols-0474.md#sym-473290)

<a id="sym-473609"></a>

## mkvparser::Chapters::Display::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 513 · prototype

```
void mkvparser::Chapters::Display::ShallowCopy(Display &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473291)

<a id="sym-473610"></a>

## mkvparser::Chapters::Display::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 514 · prototype

```
void mkvparser::Chapters::Display::Clear()
```

[Разбор связанной реализации](symbols-0474.md#sym-473292)

<a id="sym-473611"></a>

## mkvparser::Chapters::Display::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 515 · prototype

```
long mkvparser::Chapters::Display::Parse(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473293)

<a id="sym-473612"></a>

## mkvparser::Chapters::Atom::Atom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 524 · prototype

```
mkvparser::Chapters::Atom::Atom()
```

[Разбор связанной реализации](symbols-0474.md#sym-473268)

<a id="sym-473613"></a>

## mkvparser::Chapters::Atom::Atom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 525 · prototype

```
mkvparser::Chapters::Atom::Atom(const Atom &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473614"></a>

## mkvparser::Chapters::Atom::~Atom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 526 · prototype

```
mkvparser::Chapters::Atom::~Atom()
```

[Разбор связанной реализации](symbols-0474.md#sym-473269)

<a id="sym-473615"></a>

## mkvparser::Chapters::Atom::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 527 · prototype

```
Atom & mkvparser::Chapters::Atom::operator =(const Atom &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473616"></a>

## mkvparser::Chapters::Atom::GetUID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 530 · prototype

```
unsigned long long mkvparser::Chapters::Atom::GetUID() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473270)

<a id="sym-473617"></a>

## mkvparser::Chapters::Atom::GetStringUID

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 531 · prototype

```
const char * mkvparser::Chapters::Atom::GetStringUID() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473271)

<a id="sym-473618"></a>

## mkvparser::Chapters::Atom::GetStartTimecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 533 · prototype

```
long long mkvparser::Chapters::Atom::GetStartTimecode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473272)

<a id="sym-473619"></a>

## mkvparser::Chapters::Atom::GetStopTimecode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 534 · prototype

```
long long mkvparser::Chapters::Atom::GetStopTimecode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473273)

<a id="sym-473620"></a>

## mkvparser::Chapters::Atom::GetStartTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 536 · prototype

```
long long mkvparser::Chapters::Atom::GetStartTime(const Chapters *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473274)

<a id="sym-473621"></a>

## mkvparser::Chapters::Atom::GetStopTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 537 · prototype

```
long long mkvparser::Chapters::Atom::GetStopTime(const Chapters *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473275)

<a id="sym-473622"></a>

## mkvparser::Chapters::Atom::GetDisplayCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 539 · prototype

```
int mkvparser::Chapters::Atom::GetDisplayCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473276)

<a id="sym-473623"></a>

## mkvparser::Chapters::Atom::GetDisplay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 540 · prototype

```
const Display * mkvparser::Chapters::Atom::GetDisplay(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473624"></a>

## mkvparser::Chapters::Atom::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 543 · prototype

```
void mkvparser::Chapters::Atom::Init()
```

[Разбор связанной реализации](symbols-0474.md#sym-473278)

<a id="sym-473625"></a>

## mkvparser::Chapters::Atom::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 544 · prototype

```
void mkvparser::Chapters::Atom::ShallowCopy(Atom &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473279)

<a id="sym-473626"></a>

## mkvparser::Chapters::Atom::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 545 · prototype

```
void mkvparser::Chapters::Atom::Clear()
```

[Разбор связанной реализации](symbols-0474.md#sym-473280)

<a id="sym-473627"></a>

## mkvparser::Chapters::Atom::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 546 · prototype

```
long mkvparser::Chapters::Atom::Parse(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473281)

<a id="sym-473628"></a>

## mkvparser::Chapters::Atom::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 547 · prototype

```
long long mkvparser::Chapters::Atom::GetTime(const Chapters *,long long timecode)
```

[Разбор связанной реализации](symbols-0474.md#sym-473282)

<a id="sym-473629"></a>

## mkvparser::Chapters::Atom::ParseDisplay

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 549 · prototype

```
long mkvparser::Chapters::Atom::ParseDisplay(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473283)

<a id="sym-473630"></a>

## mkvparser::Chapters::Atom::ExpandDisplaysArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 550 · prototype

```
bool mkvparser::Chapters::Atom::ExpandDisplaysArray()
```

[Разбор связанной реализации](symbols-0474.md#sym-473284)

<a id="sym-473631"></a>

## mkvparser::Chapters::Edition::Edition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 564 · prototype

```
mkvparser::Chapters::Edition::Edition()
```

[Разбор связанной реализации](symbols-0474.md#sym-473258)

<a id="sym-473632"></a>

## mkvparser::Chapters::Edition::Edition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 565 · prototype

```
mkvparser::Chapters::Edition::Edition(const Edition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473633"></a>

## mkvparser::Chapters::Edition::~Edition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 566 · prototype

```
mkvparser::Chapters::Edition::~Edition()
```

[Разбор связанной реализации](symbols-0474.md#sym-473259)

<a id="sym-473634"></a>

## mkvparser::Chapters::Edition::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 567 · prototype

```
Edition & mkvparser::Chapters::Edition::operator =(const Edition &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473635"></a>

## mkvparser::Chapters::Edition::GetAtomCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 570 · prototype

```
int mkvparser::Chapters::Edition::GetAtomCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473260)

<a id="sym-473636"></a>

## mkvparser::Chapters::Edition::GetAtom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 571 · prototype

```
const Atom * mkvparser::Chapters::Edition::GetAtom(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473637"></a>

## mkvparser::Chapters::Edition::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 574 · prototype

```
void mkvparser::Chapters::Edition::Init()
```

[Разбор связанной реализации](symbols-0474.md#sym-473262)

<a id="sym-473638"></a>

## mkvparser::Chapters::Edition::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 575 · prototype

```
void mkvparser::Chapters::Edition::ShallowCopy(Edition &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473263)

<a id="sym-473639"></a>

## mkvparser::Chapters::Edition::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 576 · prototype

```
void mkvparser::Chapters::Edition::Clear()
```

[Разбор связанной реализации](symbols-0474.md#sym-473264)

<a id="sym-473640"></a>

## mkvparser::Chapters::Edition::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 577 · prototype

```
long mkvparser::Chapters::Edition::Parse(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473265)

<a id="sym-473641"></a>

## mkvparser::Chapters::Edition::ParseAtom

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 579 · prototype

```
long mkvparser::Chapters::Edition::ParseAtom(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473266)

<a id="sym-473642"></a>

## mkvparser::Chapters::Edition::ExpandAtomsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 580 · prototype

```
bool mkvparser::Chapters::Edition::ExpandAtomsArray()
```

[Разбор связанной реализации](symbols-0474.md#sym-473267)

<a id="sym-473643"></a>

## mkvparser::Chapters::GetEditionCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 587 · prototype

```
int mkvparser::Chapters::GetEditionCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473254)

<a id="sym-473644"></a>

## mkvparser::Chapters::GetEdition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 588 · prototype

```
const Edition * mkvparser::Chapters::GetEdition(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473645"></a>

## mkvparser::Chapters::ParseEdition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 591 · prototype

```
long mkvparser::Chapters::ParseEdition(long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473257)

<a id="sym-473646"></a>

## mkvparser::Chapters::ExpandEditionsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 592 · prototype

```
bool mkvparser::Chapters::ExpandEditionsArray()
```

[Разбор связанной реализации](symbols-0474.md#sym-473256)

<a id="sym-473647"></a>

## mkvparser::Tags::Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 600 · prototype

```
mkvparser::Tags::Tags(const Tags &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473648"></a>

## mkvparser::Tags::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 601 · prototype

```
Tags & mkvparser::Tags::operator =(const Tags &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473649"></a>

## mkvparser::Tags::Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 610 · prototype

```
mkvparser::Tags::Tags(Segment *,long long payload_start,long long payload_size,long long element_start,long long element_size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473294)

<a id="sym-473650"></a>

## mkvparser::Tags::~Tags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 613 · prototype

```
mkvparser::Tags::~Tags()
```

[Разбор связанной реализации](symbols-0474.md#sym-473295)

<a id="sym-473651"></a>

## mkvparser::Tags::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 615 · prototype

```
long mkvparser::Tags::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473296)

<a id="sym-473652"></a>

## mkvparser::Tags::SimpleTag::SimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 622 · prototype

```
mkvparser::Tags::SimpleTag::SimpleTag()
```

[Разбор связанной реализации](symbols-0474.md#sym-473311)

<a id="sym-473653"></a>

## mkvparser::Tags::SimpleTag::SimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 623 · prototype

```
mkvparser::Tags::SimpleTag::SimpleTag(const SimpleTag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473654"></a>

## mkvparser::Tags::SimpleTag::~SimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 624 · prototype

```
mkvparser::Tags::SimpleTag::~SimpleTag()
```

[Разбор связанной реализации](symbols-0474.md#sym-473312)

<a id="sym-473655"></a>

## mkvparser::Tags::SimpleTag::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 625 · prototype

```
SimpleTag & mkvparser::Tags::SimpleTag::operator =(const SimpleTag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473656"></a>

## mkvparser::Tags::SimpleTag::GetTagName

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 628 · prototype

```
const char * mkvparser::Tags::SimpleTag::GetTagName() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473313)

<a id="sym-473657"></a>

## mkvparser::Tags::SimpleTag::GetTagString

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 629 · prototype

```
const char * mkvparser::Tags::SimpleTag::GetTagString() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473314)

<a id="sym-473658"></a>

## mkvparser::Tags::SimpleTag::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 632 · prototype

```
void mkvparser::Tags::SimpleTag::Init()
```

[Разбор связанной реализации](symbols-0474.md#sym-473315)

<a id="sym-473659"></a>

## mkvparser::Tags::SimpleTag::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 633 · prototype

```
void mkvparser::Tags::SimpleTag::ShallowCopy(SimpleTag &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473316)

<a id="sym-473660"></a>

## mkvparser::Tags::SimpleTag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 634 · prototype

```
void mkvparser::Tags::SimpleTag::Clear()
```

[Разбор связанной реализации](symbols-0474.md#sym-473317)

<a id="sym-473661"></a>

## mkvparser::Tags::SimpleTag::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 635 · prototype

```
long mkvparser::Tags::SimpleTag::Parse(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473318)

<a id="sym-473662"></a>

## mkvparser::Tags::Tag::Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 643 · prototype

```
mkvparser::Tags::Tag::Tag()
```

[Разбор связанной реализации](symbols-0474.md#sym-473301)

<a id="sym-473663"></a>

## mkvparser::Tags::Tag::Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 644 · prototype

```
mkvparser::Tags::Tag::Tag(const Tag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473664"></a>

## mkvparser::Tags::Tag::~Tag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 645 · prototype

```
mkvparser::Tags::Tag::~Tag()
```

[Разбор связанной реализации](symbols-0474.md#sym-473302)

<a id="sym-473665"></a>

## mkvparser::Tags::Tag::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 646 · prototype

```
Tag & mkvparser::Tags::Tag::operator =(const Tag &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473666"></a>

## mkvparser::Tags::Tag::GetSimpleTagCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 649 · prototype

```
int mkvparser::Tags::Tag::GetSimpleTagCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473303)

<a id="sym-473667"></a>

## mkvparser::Tags::Tag::GetSimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 650 · prototype

```
const SimpleTag * mkvparser::Tags::Tag::GetSimpleTag(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473668"></a>

## mkvparser::Tags::Tag::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 653 · prototype

```
void mkvparser::Tags::Tag::Init()
```

[Разбор связанной реализации](symbols-0474.md#sym-473305)

<a id="sym-473669"></a>

## mkvparser::Tags::Tag::ShallowCopy

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 654 · prototype

```
void mkvparser::Tags::Tag::ShallowCopy(Tag &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473306)

<a id="sym-473670"></a>

## mkvparser::Tags::Tag::Clear

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 655 · prototype

```
void mkvparser::Tags::Tag::Clear()
```

[Разбор связанной реализации](symbols-0474.md#sym-473307)

<a id="sym-473671"></a>

## mkvparser::Tags::Tag::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 656 · prototype

```
long mkvparser::Tags::Tag::Parse(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473308)

<a id="sym-473672"></a>

## mkvparser::Tags::Tag::ParseSimpleTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 658 · prototype

```
long mkvparser::Tags::Tag::ParseSimpleTag(IMkvReader *,long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473309)

<a id="sym-473673"></a>

## mkvparser::Tags::Tag::ExpandSimpleTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 659 · prototype

```
bool mkvparser::Tags::Tag::ExpandSimpleTagsArray()
```

[Разбор связанной реализации](symbols-0474.md#sym-473310)

<a id="sym-473674"></a>

## mkvparser::Tags::GetTagCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 666 · prototype

```
int mkvparser::Tags::GetTagCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473297)

<a id="sym-473675"></a>

## mkvparser::Tags::GetTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 667 · prototype

```
const Tag * mkvparser::Tags::GetTag(int index) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473676"></a>

## mkvparser::Tags::ParseTag

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 670 · prototype

```
long mkvparser::Tags::ParseTag(long long pos,long long size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473300)

<a id="sym-473677"></a>

## mkvparser::Tags::ExpandTagsArray

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 671 · prototype

```
bool mkvparser::Tags::ExpandTagsArray()
```

[Разбор связанной реализации](symbols-0474.md#sym-473299)

<a id="sym-473678"></a>

## mkvparser::SegmentInfo::SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 679 · prototype

```
mkvparser::SegmentInfo::SegmentInfo(const SegmentInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473679"></a>

## mkvparser::SegmentInfo::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 680 · prototype

```
SegmentInfo & mkvparser::SegmentInfo::operator =(const SegmentInfo &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473680"></a>

## mkvparser::SegmentInfo::SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 689 · prototype

```
mkvparser::SegmentInfo::SegmentInfo(Segment *,long long start,long long size,long long element_start,long long element_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473681"></a>

## mkvparser::SegmentInfo::~SegmentInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 692 · prototype

```
mkvparser::SegmentInfo::~SegmentInfo()
```

[Разбор связанной реализации](symbols-0474.md#sym-473320)

<a id="sym-473682"></a>

## mkvparser::SegmentInfo::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 694 · prototype

```
long mkvparser::SegmentInfo::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473321)

<a id="sym-473683"></a>

## mkvparser::SegmentInfo::GetTimeCodeScale

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 696 · prototype

```
long long mkvparser::SegmentInfo::GetTimeCodeScale() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473322)

<a id="sym-473684"></a>

## mkvparser::SegmentInfo::GetDuration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 697 · prototype

```
long long mkvparser::SegmentInfo::GetDuration() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473323)

<a id="sym-473685"></a>

## mkvparser::SegmentInfo::GetMuxingAppAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 698 · prototype

```
const char * mkvparser::SegmentInfo::GetMuxingAppAsUTF8() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473324)

<a id="sym-473686"></a>

## mkvparser::SegmentInfo::GetWritingAppAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 699 · prototype

```
const char * mkvparser::SegmentInfo::GetWritingAppAsUTF8() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473325)

<a id="sym-473687"></a>

## mkvparser::SegmentInfo::GetTitleAsUTF8

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 700 · prototype

```
const char * mkvparser::SegmentInfo::GetTitleAsUTF8() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473326)

<a id="sym-473688"></a>

## mkvparser::SeekHead::SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 711 · prototype

```
mkvparser::SeekHead::SeekHead(const SeekHead &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473689"></a>

## mkvparser::SeekHead::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 712 · prototype

```
SeekHead & mkvparser::SeekHead::operator =(const SeekHead &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473690"></a>

## mkvparser::SeekHead::SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 721 · prototype

```
mkvparser::SeekHead::SeekHead(Segment *,long long start,long long size,long long element_start,long long element_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473691"></a>

## mkvparser::SeekHead::~SeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 724 · prototype

```
mkvparser::SeekHead::~SeekHead()
```

[Разбор связанной реализации](symbols-0474.md#sym-473207)

<a id="sym-473692"></a>

## mkvparser::SeekHead::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 726 · prototype

```
long mkvparser::SeekHead::Parse()
```

[Разбор связанной реализации](symbols-0474.md#sym-473208)

<a id="sym-473693"></a>

## mkvparser::SeekHead::GetCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 740 · prototype

```
int mkvparser::SeekHead::GetCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473209)

<a id="sym-473694"></a>

## mkvparser::SeekHead::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 741 · prototype

```
const Entry * mkvparser::SeekHead::GetEntry(int idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473695"></a>

## mkvparser::SeekHead::GetVoidElementCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 751 · prototype

```
int mkvparser::SeekHead::GetVoidElementCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473211)

<a id="sym-473696"></a>

## mkvparser::SeekHead::GetVoidElement

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 752 · prototype

```
const VoidElement * mkvparser::SeekHead::GetVoidElement(int idx) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473697"></a>

## mkvparser::SeekHead::ParseEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 761 · prototype

```
bool mkvparser::SeekHead::ParseEntry(IMkvReader *,long long pos,long long size,Entry *)
```

Реализация для этой записи пока не установлена.

<a id="sym-473698"></a>

## mkvparser::CuePoint::CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 770 · prototype

```
mkvparser::CuePoint::CuePoint(long,long long)
```

Реализация для этой записи пока не установлена.

<a id="sym-473699"></a>

## mkvparser::CuePoint::~CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 771 · prototype

```
mkvparser::CuePoint::~CuePoint()
```

[Разбор связанной реализации](symbols-0474.md#sym-473230)

<a id="sym-473700"></a>

## mkvparser::CuePoint::CuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 773 · prototype

```
mkvparser::CuePoint::CuePoint(const CuePoint &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473701"></a>

## mkvparser::CuePoint::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 774 · prototype

```
CuePoint & mkvparser::CuePoint::operator =(const CuePoint &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473702"></a>

## mkvparser::CuePoint::Load

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 780 · prototype

```
bool mkvparser::CuePoint::Load(IMkvReader *)
```

[Разбор связанной реализации](symbols-0474.md#sym-473231)

<a id="sym-473703"></a>

## mkvparser::CuePoint::GetTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 782 · prototype

```
long long mkvparser::CuePoint::GetTimeCode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473234)

<a id="sym-473704"></a>

## mkvparser::CuePoint::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 783 · prototype

```
long long mkvparser::CuePoint::GetTime(const Segment *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473235)

<a id="sym-473705"></a>

## mkvparser::CuePoint::TrackPosition::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 793 · prototype

```
bool mkvparser::CuePoint::TrackPosition::Parse(IMkvReader *,long long,long long)
```

Реализация для этой записи пока не установлена.

<a id="sym-473706"></a>

## mkvparser::CuePoint::Find

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 796 · prototype

```
const TrackPosition * mkvparser::CuePoint::Find(const Track *) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473707"></a>

## mkvparser::Cues::Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 808 · prototype

```
mkvparser::Cues::Cues(Segment *,long long start,long long size,long long element_start,long long element_size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473708"></a>

## mkvparser::Cues::~Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 810 · prototype

```
mkvparser::Cues::~Cues()
```

[Разбор связанной реализации](symbols-0474.md#sym-473216)

<a id="sym-473709"></a>

## mkvparser::Cues::Cues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 812 · prototype

```
mkvparser::Cues::Cues(const Cues &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473710"></a>

## mkvparser::Cues::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 813 · prototype

```
Cues & mkvparser::Cues::operator =(const Cues &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473711"></a>

## mkvparser::Cues::Find

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 822 · prototype

```
bool mkvparser::Cues::Find(long long time_ns,const Track *,const CuePoint * &,const CuePoint::TrackPosition * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473222)

<a id="sym-473712"></a>

## mkvparser::Cues::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 826 · prototype

```
const CuePoint * mkvparser::Cues::GetFirst() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473223)

<a id="sym-473713"></a>

## mkvparser::Cues::GetLast

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 827 · prototype

```
const CuePoint * mkvparser::Cues::GetLast() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473224)

<a id="sym-473714"></a>

## mkvparser::Cues::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 828 · prototype

```
const CuePoint * mkvparser::Cues::GetNext(const CuePoint *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473225)

<a id="sym-473715"></a>

## mkvparser::Cues::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 830 · prototype

```
const BlockEntry * mkvparser::Cues::GetBlock(const CuePoint *,const CuePoint::TrackPosition *) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473226)

<a id="sym-473716"></a>

## mkvparser::Cues::LoadCuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 833 · prototype

```
bool mkvparser::Cues::LoadCuePoint() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473221)

<a id="sym-473717"></a>

## mkvparser::Cues::GetCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 834 · prototype

```
long mkvparser::Cues::GetCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473217)

<a id="sym-473718"></a>

## mkvparser::Cues::DoneParsing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 836 · prototype

```
bool mkvparser::Cues::DoneParsing() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473218)

Комментарий исходника

```
long GetTotal() const;  //loaded + preloaded
```

<a id="sym-473719"></a>

## mkvparser::Cues::Init

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 839 · prototype

```
bool mkvparser::Cues::Init() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473219)

<a id="sym-473720"></a>

## mkvparser::Cues::PreloadCuePoint

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 840 · prototype

```
bool mkvparser::Cues::PreloadCuePoint(long &,long long) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473721"></a>

## mkvparser::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 851 · prototype

```
mkvparser::Cluster::Cluster(const Cluster &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473722"></a>

## mkvparser::Cluster::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 852 · prototype

```
Cluster & mkvparser::Cluster::operator =(const Cluster &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473723"></a>

## mkvparser::Cluster::Create

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 858 · prototype

```
Cluster * mkvparser::Cluster::Create(Segment *,long index,long long off)
```

Реализация для этой записи пока не установлена.

<a id="sym-473724"></a>

## mkvparser::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 863 · prototype

```
mkvparser::Cluster::Cluster()
```

[Разбор связанной реализации](symbols-0474.md#sym-473401)

<a id="sym-473725"></a>

## mkvparser::Cluster::~Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 864 · prototype

```
mkvparser::Cluster::~Cluster()
```

[Разбор связанной реализации](symbols-0474.md#sym-473403)

<a id="sym-473726"></a>

## mkvparser::Cluster::EOS

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 866 · prototype

```
bool mkvparser::Cluster::EOS() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473404)

<a id="sym-473727"></a>

## mkvparser::Cluster::GetTimeCode

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 868 · prototype

```
long long mkvparser::Cluster::GetTimeCode() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473409)

<a id="sym-473728"></a>

## mkvparser::Cluster::GetTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 869 · prototype

```
long long mkvparser::Cluster::GetTime() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473410)

<a id="sym-473729"></a>

## mkvparser::Cluster::GetFirstTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 870 · prototype

```
long long mkvparser::Cluster::GetFirstTime() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473411)

<a id="sym-473730"></a>

## mkvparser::Cluster::GetLastTime

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 871 · prototype

```
long long mkvparser::Cluster::GetLastTime() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473412)

<a id="sym-473731"></a>

## mkvparser::Cluster::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 873 · prototype

```
long mkvparser::Cluster::GetFirst(const BlockEntry * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473416)

<a id="sym-473732"></a>

## mkvparser::Cluster::GetLast

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 874 · prototype

```
long mkvparser::Cluster::GetLast(const BlockEntry * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473417)

<a id="sym-473733"></a>

## mkvparser::Cluster::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 875 · prototype

```
long mkvparser::Cluster::GetNext(const BlockEntry * curr,const BlockEntry * & next) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473418)

<a id="sym-473734"></a>

## mkvparser::Cluster::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 877 · prototype

```
const BlockEntry * mkvparser::Cluster::GetEntry(const Track *,long long ns=-1) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473735"></a>

## mkvparser::Cluster::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 878 · prototype

```
const BlockEntry * mkvparser::Cluster::GetEntry(const CuePoint &,const CuePoint::TrackPosition &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473421)

<a id="sym-473736"></a>

## mkvparser::Cluster::HasBlockEntries

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 884 · prototype

```
long mkvparser::Cluster::HasBlockEntries(const Segment *,long long idoff,long long & pos,long & size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473737"></a>

## mkvparser::Cluster::GetEntryCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 887 · prototype

```
long mkvparser::Cluster::GetEntryCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473419)

<a id="sym-473738"></a>

## mkvparser::Cluster::Load

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 889 · prototype

```
long mkvparser::Cluster::Load(long long & pos,long & size) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473395)

<a id="sym-473739"></a>

## mkvparser::Cluster::Parse

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 891 · prototype

```
long mkvparser::Cluster::Parse(long long & pos,long & size) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473396)

<a id="sym-473740"></a>

## mkvparser::Cluster::GetEntry

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 892 · prototype

```
long mkvparser::Cluster::GetEntry(long index,const mkvparser::BlockEntry * &) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473399)

<a id="sym-473741"></a>

## mkvparser::Cluster::Cluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 895 · prototype

```
mkvparser::Cluster::Cluster(Segment *,long index,long long element_start)
```

Реализация для этой записи пока не установлена.

<a id="sym-473742"></a>

## mkvparser::Cluster::GetPosition

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 900 · prototype

```
long long mkvparser::Cluster::GetPosition() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473406)

<a id="sym-473743"></a>

## mkvparser::Cluster::GetIndex

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 902 · prototype

```
long mkvparser::Cluster::GetIndex() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473405)

<a id="sym-473744"></a>

## mkvparser::Cluster::GetElementSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 903 · prototype

```
long long mkvparser::Cluster::GetElementSize() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473407)

<a id="sym-473745"></a>

## mkvparser::Cluster::ParseSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 918 · prototype

```
long mkvparser::Cluster::ParseSimpleBlock(long long,long long &,long &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473746"></a>

## mkvparser::Cluster::ParseBlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 919 · prototype

```
long mkvparser::Cluster::ParseBlockGroup(long long,long long &,long &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473747"></a>

## mkvparser::Cluster::CreateBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 921 · prototype

```
long mkvparser::Cluster::CreateBlock(long long id,long long pos,long long size,long long discard_padding)
```

[Разбор связанной реализации](symbols-0474.md#sym-473413)

<a id="sym-473748"></a>

## mkvparser::Cluster::CreateBlockGroup

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 923 · prototype

```
long mkvparser::Cluster::CreateBlockGroup(long long start_offset,long long size,long long discard_padding)
```

[Разбор связанной реализации](symbols-0474.md#sym-473414)

<a id="sym-473749"></a>

## mkvparser::Cluster::CreateSimpleBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 925 · prototype

```
long mkvparser::Cluster::CreateSimpleBlock(long long,long long)
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 6831](symbols-0474.md#sym-473413)

<a id="sym-473750"></a>

## mkvparser::Segment::Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 933 · prototype

```
mkvparser::Segment::Segment(const Segment &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473751"></a>

## mkvparser::Segment::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 934 · prototype

```
Segment & mkvparser::Segment::operator =(const Segment &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473752"></a>

## mkvparser::Segment::Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 937 · prototype

```
mkvparser::Segment::Segment(IMkvReader *,long long elem_start,long long pos,long long size)
```

Реализация для этой записи пока не установлена.

<a id="sym-473753"></a>

## mkvparser::Segment::CreateInstance

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 949 · prototype

```
long long mkvparser::Segment::CreateInstance(IMkvReader *,long long,Segment * &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473754"></a>

## mkvparser::Segment::~Segment

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 950 · prototype

```
mkvparser::Segment::~Segment()
```

[Разбор связанной реализации](symbols-0474.md#sym-473197)

<a id="sym-473755"></a>

## mkvparser::Segment::Load

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 952 · prototype

```
long mkvparser::Segment::Load()
```

[Разбор связанной реализации](symbols-0474.md#sym-473205)

<a id="sym-473756"></a>

## mkvparser::Segment::DoneParsing

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 956 · prototype

```
bool mkvparser::Segment::DoneParsing() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473236)

Комментарий исходника

```
for incremental loading
long long Unparsed() const;
```

<a id="sym-473757"></a>

## mkvparser::Segment::ParseHeaders

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 957 · prototype

```
long long mkvparser::Segment::ParseHeaders()
```

[Разбор связанной реализации](symbols-0474.md#sym-473199)

<a id="sym-473758"></a>

## mkvparser::Segment::LoadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 959 · prototype

```
long mkvparser::Segment::LoadCluster(long long & pos,long & size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473200)

Комментарий исходника

```
long FindNextCluster(long long& pos, long& size) const;
```

<a id="sym-473759"></a>

## mkvparser::Segment::LoadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 960 · prototype

```
long mkvparser::Segment::LoadCluster()
```

[Разбор связанной реализации](symbols-0474.md#sym-473781)

<a id="sym-473760"></a>

## mkvparser::Segment::ParseNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 962 · prototype

```
long mkvparser::Segment::ParseNext(const Cluster * pCurr,const Cluster * & pNext,long long & pos,long & size)
```

[Разбор связанной реализации](symbols-0474.md#sym-473241)

<a id="sym-473761"></a>

## mkvparser::Segment::GetSeekHead

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 965 · prototype

```
const SeekHead * mkvparser::Segment::GetSeekHead() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473249)

<a id="sym-473762"></a>

## mkvparser::Segment::GetTracks

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 966 · prototype

```
const Tracks * mkvparser::Segment::GetTracks() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473244)

<a id="sym-473763"></a>

## mkvparser::Segment::GetInfo

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 967 · prototype

```
const SegmentInfo * mkvparser::Segment::GetInfo() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473245)

<a id="sym-473764"></a>

## mkvparser::Segment::GetCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 968 · prototype

```
const Cues * mkvparser::Segment::GetCues() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473246)

<a id="sym-473765"></a>

## mkvparser::Segment::GetChapters

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 969 · prototype

```
const Chapters * mkvparser::Segment::GetChapters() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473247)

<a id="sym-473766"></a>

## mkvparser::Segment::GetTags

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 970 · prototype

```
const Tags * mkvparser::Segment::GetTags() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473248)

<a id="sym-473767"></a>

## mkvparser::Segment::GetDuration

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 972 · prototype

```
long long mkvparser::Segment::GetDuration() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473250)

<a id="sym-473768"></a>

## mkvparser::Segment::GetCount

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 974 · prototype

```
unsigned long mkvparser::Segment::GetCount() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473239)

<a id="sym-473769"></a>

## mkvparser::Segment::GetFirst

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 975 · prototype

```
const Cluster * mkvparser::Segment::GetFirst() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473237)

<a id="sym-473770"></a>

## mkvparser::Segment::GetLast

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 976 · prototype

```
const Cluster * mkvparser::Segment::GetLast() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473238)

<a id="sym-473771"></a>

## mkvparser::Segment::GetNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 977 · prototype

```
const Cluster * mkvparser::Segment::GetNext(const Cluster *)
```

[Разбор связанной реализации](symbols-0474.md#sym-473240)

<a id="sym-473772"></a>

## mkvparser::Segment::FindCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 979 · prototype

```
const Cluster * mkvparser::Segment::FindCluster(long long time_nanoseconds) const
```

Реализация для этой записи пока не установлена.

<a id="sym-473773"></a>

## mkvparser::Segment::FindOrPreloadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 982 · prototype

```
const Cluster * mkvparser::Segment::FindOrPreloadCluster(long long pos)
```

Реализация для этой записи пока не установлена.

<a id="sym-473774"></a>

## mkvparser::Segment::ParseCues

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 984 · prototype

```
long mkvparser::Segment::ParseCues(long long cues_off,long long & parse_pos,long & parse_len)
```

Реализация для этой записи пока не установлена.

<a id="sym-473775"></a>

## mkvparser::Segment::DoLoadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1002 · prototype

```
long mkvparser::Segment::DoLoadCluster(long long &,long &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473201)

<a id="sym-473776"></a>

## mkvparser::Segment::DoLoadClusterUnknownSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1003 · prototype

```
long mkvparser::Segment::DoLoadClusterUnknownSize(long long &,long &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473202)

<a id="sym-473777"></a>

## mkvparser::Segment::DoParseNext

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1004 · prototype

```
long mkvparser::Segment::DoParseNext(const Cluster * &,long long &,long &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473242)

<a id="sym-473778"></a>

## mkvparser::Segment::AppendCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1006 · prototype

```
bool mkvparser::Segment::AppendCluster(Cluster *)
```

[Разбор связанной реализации](symbols-0474.md#sym-473203)

<a id="sym-473779"></a>

## mkvparser::Segment::PreloadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1007 · prototype

```
bool mkvparser::Segment::PreloadCluster(Cluster *,ptrdiff_t)
```

[Разбор связанной реализации](symbols-0474.md#sym-473204)

<a id="sym-473780"></a>

## mkvparser::Segment::GetBlock

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1013 · prototype

```
const BlockEntry * mkvparser::Segment::GetBlock(const CuePoint &,const CuePoint::TrackPosition &)
```

[Разбор связанной реализации](symbols-0474.md#sym-473227)

<a id="sym-473781"></a>

## mkvparser::Segment::LoadCluster

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvparser.hpp, строка 1018 · function

```
long mkvparser::Segment::LoadCluster()
```

Границы Ctags · строки 1018–1023

```
1019 Объявляет — long long pos;
1020 Объявляет — long size;
1022 Возвращает LoadCluster(pos, size)
```

<a id="sym-473782"></a>

## mkvparser::MkvReader::MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 15 · function

```
mkvparser::MkvReader::MkvReader()
```

AST · строки 15–15

```
15 Инициализирует — : m_file(NULL), reader_owns_file_(true)
15 Пустое тело функции.
```

<a id="sym-473783"></a>

## mkvparser::MkvReader::MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 17 · function

```
mkvparser::MkvReader::MkvReader(FILE * fp)
```

AST · строки 17–19

```
17 Инициализирует — : m_file(fp), reader_owns_file_(false)
18 Вызывает GetFileSize()
```

<a id="sym-473784"></a>

## mkvparser::MkvReader::~MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 21 · function

```
mkvparser::MkvReader::~MkvReader()
```

AST · строки 21–25

```
22 Если (reader_owns_file_)
23   Вызывает Close()
24 Записывает в m_file значение NULL
```

<a id="sym-473785"></a>

## mkvparser::MkvReader::Open

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 27 · function

```
int mkvparser::MkvReader::Open(const char * fileName)
```

AST · строки 27–46

```
28 Если (fileName == NULL)
29   Возвращает -1
31 Если (m_file)
32   Возвращает -1
34 Ветка препроцессора — #ifdef _MSC_VER
35   Объявляет — const errno_t e = fopen_s(&m_file, fileName, "rb");
37   Если (e)
38     Возвращает -1
39   Ветка препроцессора — #else
40     Записывает в m_file значение fopen(fileName, "rb")
42     Если (m_file == NULL)
43       Возвращает -1
45 Возвращает !GetFileSize()
```

<a id="sym-473786"></a>

## mkvparser::MkvReader::GetFileSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 48 · function

```
bool mkvparser::MkvReader::GetFileSize()
```

AST · строки 48–77

```
49 Если (m_file == NULL)
50   Возвращает false
51 Ветка препроцессора — #ifdef _MSC_VER
52   Объявляет — int status = _fseeki64(m_file, 0L, SEEK_END);
54   Если (status)
55     Возвращает false
57   Записывает в m_length значение _ftelli64(m_file)
58   Ветка препроцессора — #else
59     Вызывает fseek(m_file, 0L, SEEK_END)
60     Записывает в m_length значение ftell(m_file)
62 Вызывает assert(m_length >= 0)
64 Если (m_length < 0)
65   Возвращает false
67 Ветка препроцессора — #ifdef _MSC_VER
68   Записывает в status значение _fseeki64(m_file, 0L, SEEK_SET)
70   Если (status)
71     Возвращает false
72   Ветка препроцессора — #else
73     Вызывает fseek(m_file, 0L, SEEK_SET)
76 Возвращает true
```

<a id="sym-473787"></a>

## mkvparser::MkvReader::Close

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 79 · function

```
void mkvparser::MkvReader::Close()
```

AST · строки 79–84

```
80 Если (m_file != NULL)
81   Вызывает fclose(m_file)
82   Записывает в m_file значение NULL
```

<a id="sym-473788"></a>

## mkvparser::MkvReader::Length

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 86 · function

```
int mkvparser::MkvReader::Length(long long * total,long long * available)
```

AST · строки 86–97

```
87 Если (m_file == NULL)
88   Возвращает -1
90 Если (total)
91   Записывает в *total значение m_length
93 Если (available)
94   Записывает в *available значение m_length
96 Возвращает 0
```

<a id="sym-473789"></a>

## mkvparser::MkvReader::Read

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.cpp, строка 99 · function

```
int mkvparser::MkvReader::Read(long long offset,long len,unsigned char * buffer)
```

AST · строки 99–130

```
100 Если (m_file == NULL)
101   Возвращает -1
103 Если (offset < 0)
104   Возвращает -1
106 Если (len < 0)
107   Возвращает -1
109 Если (len == 0)
110   Возвращает 0
112 Если (offset >= m_length)
113   Возвращает -1
115 Ветка препроцессора — #ifdef _MSC_VER
116   Объявляет — const int status = _fseeki64(m_file, offset, SEEK_SET);
118   Если (status)
119     Возвращает -1
120   Ветка препроцессора — #else
121     Вызывает fseek(m_file, offset, SEEK_SET)
124 Объявляет — const size_t size = fread(buffer, 1, len, m_file);
126 Если (size < size_t(len))
127   Возвращает -1
129 Возвращает 0
```

<a id="sym-473790"></a>

## mkvparser::MkvReader::MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 19 · prototype

```
mkvparser::MkvReader::MkvReader()
```

[Разбор связанной реализации](symbols-0474.md#sym-473782)

<a id="sym-473791"></a>

## mkvparser::MkvReader::MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 20 · prototype

```
mkvparser::MkvReader::MkvReader(FILE * fp)
```

[Разбор связанной реализации](symbols-0474.md#sym-473783)

<a id="sym-473792"></a>

## mkvparser::MkvReader::~MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 21 · prototype

```
mkvparser::MkvReader::~MkvReader()
```

[Разбор связанной реализации](symbols-0474.md#sym-473784)

<a id="sym-473793"></a>

## mkvparser::MkvReader::Open

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 23 · prototype

```
int mkvparser::MkvReader::Open(const char *)
```

[Разбор связанной реализации](symbols-0474.md#sym-473785)

<a id="sym-473794"></a>

## mkvparser::MkvReader::Close

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 24 · prototype

```
void mkvparser::MkvReader::Close()
```

[Разбор связанной реализации](symbols-0474.md#sym-473787)

<a id="sym-473795"></a>

## mkvparser::MkvReader::Read

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 26 · prototype

```
int mkvparser::MkvReader::Read(long long position,long length,unsigned char * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-473796"></a>

## mkvparser::MkvReader::Length

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 27 · prototype

```
int mkvparser::MkvReader::Length(long long * total,long long * available)
```

[Разбор связанной реализации](symbols-0474.md#sym-473788)

<a id="sym-473797"></a>

## mkvparser::MkvReader::MkvReader

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 30 · prototype

```
mkvparser::MkvReader::MkvReader(const MkvReader &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473798"></a>

## mkvparser::MkvReader::operator =

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 31 · prototype

```
MkvReader & mkvparser::MkvReader::operator =(const MkvReader &)
```

Реализация для этой записи пока не установлена.

<a id="sym-473799"></a>

## mkvparser::MkvReader::GetFileSize

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvreader.hpp, строка 36 · prototype

```
bool mkvparser::MkvReader::GetFileSize()
```

[Разбор связанной реализации](symbols-0474.md#sym-473786)

Комментарий исходника

```
Determines the size of the file. This is called either by the constructor
or by the Open function depending on file ownership. Returns true on
success.
```

<a id="sym-473800"></a>

## mkvmuxer::MkvWriter::MkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 19 · function

```
mkvmuxer::MkvWriter::MkvWriter()
```

AST · строки 19–19

```
19 Инициализирует — : file_(NULL), writer_owns_file_(true)
19 Пустое тело функции.
```

<a id="sym-473801"></a>

## mkvmuxer::MkvWriter::MkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 21 · function

```
mkvmuxer::MkvWriter::MkvWriter(FILE * fp)
```

AST · строки 21–21

```
21 Инициализирует — : file_(fp), writer_owns_file_(false)
21 Пустое тело функции.
```

<a id="sym-473802"></a>

## mkvmuxer::MkvWriter::~MkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 23 · function

```
mkvmuxer::MkvWriter::~MkvWriter()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–23

```
23 Вызывает Close()
```

<a id="sym-473803"></a>

## mkvmuxer::MkvWriter::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 25 · function

```
int32 mkvmuxer::MkvWriter::Write(const void * buffer,uint32 length)
```

AST · строки 25–38

```
26 Если (!file_)
27   Возвращает -1
29 Если (length == 0)
30   Возвращает 0
32 Если (buffer == NULL)
33   Возвращает -1
35 Объявляет — const size_t bytes_written = fwrite(buffer, 1, length, file_);
37 Возвращает (bytes_written == length) ? 0 : -1
```

<a id="sym-473804"></a>

## mkvmuxer::MkvWriter::Open

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 40 · function

```
bool mkvmuxer::MkvWriter::Open(const char * filename)
```

AST · строки 40–55

```
41 Если (filename == NULL)
42   Возвращает false
44 Если (file_)
45   Возвращает false
47 Ветка препроцессора — #ifdef _MSC_VER
48   Записывает в file_ значение _fsopen(filename, "wb", _SH_DENYWR)
49   Ветка препроцессора — #else
50     Записывает в file_ значение fopen(filename, "wb")
52 Если (file_ == NULL)
53   Возвращает false
54 Возвращает true
```

<a id="sym-473805"></a>

## mkvmuxer::MkvWriter::Close

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 57 · function

```
void mkvmuxer::MkvWriter::Close()
```

AST · строки 57–62

```
58 Если (file_ && writer_owns_file_)
59   Вызывает fclose(file_)
61 Записывает в file_ значение NULL
```

<a id="sym-473806"></a>

## mkvmuxer::MkvWriter::Position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 64 · function

```
int64 mkvmuxer::MkvWriter::Position() const
```

AST · строки 64–73

```
65 Если (!file_)
66   Возвращает 0
68 Ветка препроцессора — #ifdef _MSC_VER
69   Возвращает _ftelli64(file_)
70   Ветка препроцессора — #else
71     Возвращает ftell(file_)
```

<a id="sym-473807"></a>

## mkvmuxer::MkvWriter::Position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 75 · function

```
int32 mkvmuxer::MkvWriter::Position(int64 position)
```

AST · строки 75–84

```
76 Если (!file_)
77   Возвращает -1
79 Ветка препроцессора — #ifdef _MSC_VER
80   Возвращает _fseeki64(file_, position, SEEK_SET)
81   Ветка препроцессора — #else
82     Возвращает fseek(file_, position, SEEK_SET)
```

<a id="sym-473808"></a>

## mkvmuxer::MkvWriter::Seekable

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 86 · function

```
bool mkvmuxer::MkvWriter::Seekable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 86–86

```
86 Возвращает true
```

<a id="sym-473809"></a>

## mkvmuxer::MkvWriter::ElementStartNotify

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.cpp, строка 88 · function

```
void mkvmuxer::MkvWriter::ElementStartNotify(uint64,int64)
```

AST · строки 88–88

```
88 Пустое тело функции.
```

<a id="sym-473810"></a>

## mkvmuxer::MkvWriter::MkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 22 · prototype

```
mkvmuxer::MkvWriter::MkvWriter()
```

[Разбор связанной реализации](symbols-0474.md#sym-473800)

<a id="sym-473811"></a>

## mkvmuxer::MkvWriter::MkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 23 · prototype

```
mkvmuxer::MkvWriter::MkvWriter(FILE * fp)
```

[Разбор связанной реализации](symbols-0474.md#sym-473801)

<a id="sym-473812"></a>

## mkvmuxer::MkvWriter::~MkvWriter

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 24 · prototype

```
mkvmuxer::MkvWriter::~MkvWriter()
```

[Разбор связанной реализации](symbols-0474.md#sym-473802)

<a id="sym-473813"></a>

## mkvmuxer::MkvWriter::Position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 27 · prototype

```
int64 mkvmuxer::MkvWriter::Position() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473806)

Комментарий исходника

```
IMkvWriter interface
```

<a id="sym-473814"></a>

## mkvmuxer::MkvWriter::Position

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 28 · prototype

```
int32 mkvmuxer::MkvWriter::Position(int64 position)
```

[Разбор связанной реализации](symbols-0474.md#sym-473807)

<a id="sym-473815"></a>

## mkvmuxer::MkvWriter::Seekable

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 29 · prototype

```
bool mkvmuxer::MkvWriter::Seekable() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473808)

<a id="sym-473816"></a>

## mkvmuxer::MkvWriter::Write

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 30 · prototype

```
int32 mkvmuxer::MkvWriter::Write(const void * buffer,uint32 length)
```

[Разбор связанной реализации](symbols-0474.md#sym-473803)

<a id="sym-473817"></a>

## mkvmuxer::MkvWriter::ElementStartNotify

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 31 · prototype

```
void mkvmuxer::MkvWriter::ElementStartNotify(uint64 element_id,int64 position)
```

[Разбор связанной реализации](symbols-0474.md#sym-473809)

<a id="sym-473818"></a>

## mkvmuxer::MkvWriter::Open

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 36 · prototype

```
bool mkvmuxer::MkvWriter::Open(const char * filename)
```

[Разбор связанной реализации](symbols-0474.md#sym-473804)

Комментарий исходника

```
Creates and opens a file for writing. |filename| is the name of the file
to open. This function will overwrite the contents of |filename|. Returns
true on success.
```

<a id="sym-473819"></a>

## mkvmuxer::MkvWriter::Close

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 39 · prototype

```
void mkvmuxer::MkvWriter::Close()
```

[Разбор связанной реализации](symbols-0474.md#sym-473805)

Комментарий исходника

```
Closes an opened file.
```

<a id="sym-473820"></a>

## mkvmuxer::MkvWriter::LIBWEBM_DISALLOW_COPY_AND_ASSIGN

Plugins/Media/WebMMedia/Source/ThirdParty/webm/1.0.0.27/mkvwriter.hpp, строка 46 · prototype

```
mkvmuxer::MkvWriter::LIBWEBM_DISALLOW_COPY_AND_ASSIGN(MkvWriter)
```

[Одноимённые определения макроса](macros.md#macro-1522)

<a id="sym-473821"></a>

## FMkvFileReader::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.cpp, строка 10 · function

```
bool FMkvFileReader::Open(const TCHAR * Filename)
```

AST · строки 10–15

```
12 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
13 Вызывает m_file.Reset(PlatformFile.OpenRead(Filename))
14 Возвращает m_file.IsValid()
```

<a id="sym-473822"></a>

## FMkvFileReader::GetVideoFrameDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.cpp, строка 17 · function

```
FTimespan FMkvFileReader::GetVideoFrameDuration(const mkvparser::VideoTrack & track)
```

AST · строки 17–28

```
19 Объявляет — double FrameRate = track.GetFrameRate();
20 Если (FrameRate > 0)
22   Возвращает FTimespan::FromSeconds(1.0 / FrameRate)
24 Иначе
26   Возвращает FTimespan::FromSeconds(1.0 / 30.0)
```

<a id="sym-473823"></a>

## FMkvFileReader::Read

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.cpp, строка 30 · function

```
int FMkvFileReader::Read(long long Position,long Lenght,unsigned char * Buffer)
```

AST · строки 30–37

```
32 Вызывает check(m_file.IsValid())
34 Вызывает m_file->Seek(Position)
35 Вызывает m_file->Read(Buffer, Lenght)
36 Возвращает 0 /* success */
```

<a id="sym-473824"></a>

## FMkvFileReader::Length

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.cpp, строка 39 · function

```
int FMkvFileReader::Length(long long * Total,long long * Available)
```

AST · строки 39–63

```
41 Вызывает check(m_file.IsValid())
43 Объявляет — int64 CurrentPosition = m_file->Tell();
45 Вызывает m_file->SeekFromEnd(0)
46 Объявляет — int64 FileSize = m_file->Tell();
48 Вызывает m_file->Seek(CurrentPosition)
52 Если (Total)
54   Записывает в *Total значение FileSize
57 Если (Available)
59   Записывает в *Available значение FileSize
62 Возвращает 0 /* success */
```

<a id="sym-473825"></a>

## FMkvFileReader::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.h, строка 18 · prototype

```
bool FMkvFileReader::Open(const TCHAR * Filename)
```

[Разбор связанной реализации](symbols-0474.md#sym-473821)

<a id="sym-473826"></a>

## FMkvFileReader::GetVideoFrameDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.h, строка 20 · prototype

```
FTimespan FMkvFileReader::GetVideoFrameDuration(const mkvparser::VideoTrack & track)
```

[Разбор связанной реализации](symbols-0474.md#sym-473822)

<a id="sym-473827"></a>

## FMkvFileReader::Read

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.h, строка 24 · prototype

```
int FMkvFileReader::Read(long long Position,long Lenght,unsigned char * Buffer)
```

[Разбор связанной реализации](symbols-0474.md#sym-473823)

Комментарий исходника

```
IMkvReader interface
```

<a id="sym-473828"></a>

## FMkvFileReader::Length

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/MkvFileReader.h, строка 25 · prototype

```
int FMkvFileReader::Length(long long * Total,long long * Available)
```

[Разбор связанной реализации](symbols-0474.md#sym-473824)

<a id="sym-473829"></a>

## FWebMAudioDecoder::FWebMAudioDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 21 · function

```
FWebMAudioDecoder::FWebMAudioDecoder(IWebMSamplesSink & InSamples)
```

AST · строки 21–27

```
22 Инициализирует — : AudioSamplePool(new FWebMMediaAudioSamplePool) , Samples(InSamples) , OpusDecoder(nullptr) , CurrentSequenceIndex(0)
26 Пустое тело функции.
```

<a id="sym-473830"></a>

## FWebMAudioDecoder::~FWebMAudioDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 29 · function

```
FWebMAudioDecoder::~FWebMAudioDecoder()
```

AST · строки 29–40

```
31 Если (AudioDecodingTask && !AudioDecodingTask->IsComplete())
33   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(AudioDecodingTask)
36 Если (OpusDecoder)
38   Вызывает opus_decoder_destroy(OpusDecoder)
```

<a id="sym-473831"></a>

## FWebMAudioDecoder::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 42 · function

```
bool FWebMAudioDecoder::Initialize(const char * InCodec,int32 InSampleRate,int32 InChannels,const uint8 * CodecPrivateData,size_t CodecPrivateDataSize)
```

AST · строки 42–45

```
44 Возвращает InitializeInternal(FString(InCodec), InSampleRate, InChannels, MakeConstArrayView<uint8>(CodecPrivateData, (int32) CodecPrivateDataSize))
```

<a id="sym-473832"></a>

## FWebMAudioDecoder::InitializeInternal

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 47 · function

```
bool FWebMAudioDecoder::InitializeInternal(FString InCodec,int32 InSampleRate,int32 InChannels,TConstArrayView<uint8> InCodecPrivate)
```

AST · строки 47–88

```
49 Записывает в CodecSpecificData значение InCodecPrivate
51 Если (OpusDecoder)
53   Вызывает opus_decoder_destroy(OpusDecoder)
54   Записывает в OpusDecoder значение nullptr
57 Если (InCodec.Equals(TEXT("A_OPUS")))
59   Записывает в Codec значение ECodec::Opus
61 Иначе
61   Если (InCodec.Equals(TEXT("A_VORBIS")))
63     Записывает в Codec значение ECodec::Vorbis
65   Иначе
67     Записывает в Codec значение ECodec::Undefined
68     Возвращает false
71 Записывает в SampleRate значение InSampleRate
72 Записывает в Channels значение InChannels
74 Если (Codec == ECodec::Opus)
76   Вызывает InitializeOpus()
78 Иначе
80   Если (!InitializeVorbis(CodecSpecificData.GetData(), CodecSpecificData.Num()))
82     Возвращает false
86 Вызывает DecodeBuffer.SetNumUninitialized(FrameSize * Channels * sizeof(int16))
87 Возвращает true
```

<a id="sym-473833"></a>

## FWebMAudioDecoder::InitializeOpus

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 90 · function

```
void FWebMAudioDecoder::InitializeOpus()
```

AST · строки 90–99

```
92 Объявляет — int32 ErrorCode = 0;
93 Записывает в OpusDecoder значение opus_decoder_create(SampleRate, Channels, &ErrorCode)
94 Вызывает check(OpusDecoder)
95 Вызывает check(ErrorCode == 0)
98 Записывает в FrameSize значение 120 * SampleRate / 1000
```

<a id="sym-473834"></a>

## FWebMAudioDecoder::InitializeVorbis

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 101 · function

```
bool FWebMAudioDecoder::InitializeVorbis(const uint8 * CodecPrivateData,size_t CodecPrivateDataSize)
```

AST · строки 101–190

```
103 Если (CodecPrivateDataSize < 3 || !CodecPrivateData || CodecPrivateData[0] != 2)
105   Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis - invalid data")
106   Возвращает false
109 Объявляет — size_t HeaderSize[3] = { 0 };
110 Объявляет — size_t Offset = 1;
113 Цикл — for(int32 i = 0; i < 2; ++i)
115   Цикл — for(;;)
117     Если (Offset >= CodecPrivateDataSize)
119       Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis - invalid offset")
120       Возвращает false
122     Обновляет HeaderSize[i] операцией += с CodecPrivateData[Offset]
123     Если (CodecPrivateData[Offset++] < 0xFF)
125       Выходит из ближайшего цикла или switch — break;
129 Записывает в HeaderSize[2] значение CodecPrivateDataSize - (HeaderSize[0] + HeaderSize[1] + Offset)
131 Если (HeaderSize[0] + HeaderSize[1] + HeaderSize[2] + Offset != CodecPrivateDataSize)
133   Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis - parameters mismatch")
134   Возвращает false
137 Объявляет — ogg_packet Packet[3];
138 Вызывает memset(Packet, 0, 3 * sizeof(ogg_packet))
140 Записывает в Packet[0].packet значение (unsigned char *) CodecPrivateData + Offset
141 Записывает в Packet[0].bytes значение HeaderSize[0]
142 Записывает в Packet[0].b_o_s значение 1
144 Записывает в Packet[1].packet значение (unsigned char *) CodecPrivateData + Offset + HeaderSize[0]
145 Записывает в Packet[1].bytes значение HeaderSize[1]
147 Записывает в Packet[2].packet значение (unsigned char *) CodecPrivateData + Offset + HeaderSize[0] + HeaderSize[1]
148 Записывает в Packet[2].bytes значение HeaderSize[2]
150 Вызывает VorbisDecoder.Reset(new FVorbisDecoder())
152 Вызывает vorbis_info_init(&VorbisDecoder->Info)
155 Объявляет — vorbis_comment Vc;
156 Вызывает vorbis_comment_init(&Vc)
157 Цикл — for(int i = 0; i < 3; ++i)
159   Если (vorbis_synthesis_headerin(&VorbisDecoder->Info, &Vc, &Packet[i]))
161     Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis - invalid headers")
162     Вызывает vorbis_comment_clear(&Vc)
163     Возвращает false
167 Вызывает vorbis_comment_clear(&Vc)
169 Если (vorbis_synthesis_init(&VorbisDecoder->DspState, &VorbisDecoder->Info))
171   Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis (synthesis)")
172   Возвращает false
175 Если (VorbisDecoder->Info.channels != Channels || VorbisDecoder->Info.rate != SampleRate)
177   Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis - invalid parameters")
178   Возвращает false
181 Если (vorbis_block_init(&VorbisDecoder->DspState, &VorbisDecoder->Block))
183   Вызывает UE_LOGF(LogWebMMedia, Warning, "Failed to initialize Vorbis")
184   Возвращает false
187 Записывает в FrameSize значение 4096 / Channels
189 Возвращает true
```

<a id="sym-473835"></a>

## FWebMAudioDecoder::DecodeAudioFramesAsync

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 192 · function

```
void FWebMAudioDecoder::DecodeAudioFramesAsync(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & AudioFrames)
```

AST · строки 192–205

```
194 Объявляет — FGraphEventRef PreviousDecodingTask = AudioDecodingTask;
196 Записывает в AudioDecodingTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this, PreviousDecodingTask, AudioFrames]() { if (PreviousDecodingTask && !PreviousDecodingTask->IsComplete()) { FTaskGraphInterface::Get().WaitUntilTaskCompletes(PreviousDecodingTask); } DoDecodeAudioFrames(AudioFrames); }, TStatId(), nullptr, ENamedThreads::AnyThread)
```

<a id="sym-473836"></a>

## FWebMAudioDecoder::DecodeAudioFramesAsync::__anon36c803430102

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 197 · function

```
FWebMAudioDecoder::DecodeAudioFramesAsync::__anon36c803430102()
```

Лямбда AST · строки 197–204

```
196 Захват лямбды — [this, PreviousDecodingTask, AudioFrames]
198 Если (PreviousDecodingTask && !PreviousDecodingTask->IsComplete())
200   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(PreviousDecodingTask)
203 Вызывает DoDecodeAudioFrames(AudioFrames)
```

<a id="sym-473837"></a>

## FWebMAudioDecoder::IsBusy

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 207 · function

```
bool FWebMAudioDecoder::IsBusy() const
```

AST · строки 207–210

```
209 Возвращает AudioDecodingTask && !AudioDecodingTask->IsComplete()
```

<a id="sym-473838"></a>

## FWebMAudioDecoder::DoDecodeAudioFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 212 · function

```
void FWebMAudioDecoder::DoDecodeAudioFrames(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & AudioFrames)
```

AST · строки 212–260

```
214 Перебор — for(const TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>& AudioFrame : AudioFrames)
216   Объявляет — int32 NumOfSamplesDecoded;
219   Если (Codec == ECodec::Undefined)
221     Если (AudioFrame->CodecName.IsEmpty())
223       Вызывает UE_LOGF(LogWebMMedia, Display, "No codec specified to initialize the codec lazily")
224       Вызывает Samples.ReportAudioDecodingError(TEXT("No codec specified to initialize the codec lazily"))
225       Завершает вызов без значения
228   Если (AudioFrame->CodecName.Len())
230     Если (!InitializeInternal(AudioFrame->CodecName, AudioFrame->SamplingRate, AudioFrame->NumChannels, AudioFrame->CodecSpecificData))
232       Вызывает UE_LOGF(LogWebMMedia, Display, "Failed to create codec lazily")
233       Вызывает Samples.ReportAudioDecodingError(TEXT("Failed to create codec lazily"))
234       Завершает вызов без значения
238   Если (Codec == ECodec::Opus)
240     Записывает в NumOfSamplesDecoded значение DecodeOpus(AudioFrame)
242   Иначе
244     Записывает в NumOfSamplesDecoded значение DecodeVorbis(AudioFrame)
247   Если (NumOfSamplesDecoded > 0)
249     Объявляет — TSharedRef<FWebMMediaAudioSample, ESPMode::ThreadSafe> AudioSample = AudioSamplePool->AcquireShared();
250     Объявляет — FTimespan Duration = (NumOfSamplesDecoded * ETimespan::TicksPerSecond) / SampleRate;
251     Вызывает AudioSample->Initialize(DecodeBuffer.GetData(), NumOfSamplesDecoded * Channels * 2, Channels, SampleRate, FMediaTimeStamp(AudioFrame->Time, AudioFrame->SequenceIndex), Duration, AudioFrame->DecoderIndex)
253     Вызывает Samples.AddAudioSampleFromDecodingThread(AudioSample)
255   Иначе
255     Если (NumOfSamplesDecoded < 0)
257       Вызывает Samples.ReportAudioDecodingError(TEXT("Error decoding audio frame"))
```

<a id="sym-473839"></a>

## FWebMAudioDecoder::DecodeOpus

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 262 · function

```
int32 FWebMAudioDecoder::DecodeOpus(const TSharedPtr<FWebMFrame,ESPMode::ThreadSafe> & AudioFrame)
```

AST · строки 262–279

```
265 Если (AudioFrame->SequenceIndex != CurrentSequenceIndex)
267   Вызывает opus_decoder_destroy(OpusDecoder)
268   Вызывает InitializeOpus()
269   Записывает в CurrentSequenceIndex значение AudioFrame->SequenceIndex
272 Объявляет — int32 Result = opus_decode(OpusDecoder, AudioFrame->Data.GetData(), AudioFrame->Data.Num(), (opus_int16*) DecodeBuffer.GetData(), FrameSize, 0);
273 Если (Result < 0)
275   Вызывает UE_LOGF(LogWebMMedia, Warning, "Error decoding Opus audio frame")
278 Возвращает Result
```

<a id="sym-473840"></a>

## FWebMAudioDecoder::DecodeVorbis

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMAudioDecoder.cpp, строка 281 · function

```
int32 FWebMAudioDecoder::DecodeVorbis(const TSharedPtr<FWebMFrame,ESPMode::ThreadSafe> & AudioFrame)
```

AST · строки 281–332

```
284 Если (AudioFrame->SequenceIndex != CurrentSequenceIndex)
286   Вызывает InitializeVorbis(CodecSpecificData.GetData(), CodecSpecificData.Num())
287   Записывает в CurrentSequenceIndex значение AudioFrame->SequenceIndex
290 Объявляет — ogg_packet Packet;
291 Вызывает memset(&Packet, 0, sizeof(ogg_packet))
293 Записывает в Packet.packet значение AudioFrame->Data.GetData()
294 Записывает в Packet.bytes значение AudioFrame->Data.Num()
296 Если (vorbis_synthesis(&VorbisDecoder->Block, &Packet))
298   Вызывает UE_LOGF(LogWebMMedia, Warning, "Error decoding Vorbis audio frame - vorbis_synthesis failed")
299   Возвращает -1
302 Если (vorbis_synthesis_blockin(&VorbisDecoder->DspState, &VorbisDecoder->Block))
304   Вызывает UE_LOGF(LogWebMMedia, Warning, "Error decoding Vorbis audio frame - vorbis_synthesis_blockin failed")
305   Возвращает -1
308 Объявляет — int16* Buffer = (int16*) DecodeBuffer.GetData();
309 Объявляет — int32 Count = 0;
310 Объявляет — float** Pcm;
311 Объявляет — int32 SamplesCount = vorbis_synthesis_pcmout(&VorbisDecoder->DspState, &Pcm);
312 Цикл с условием — while (SamplesCount > 0)
314   Объявляет — int32 ToConvert = SamplesCount <= FrameSize ? SamplesCount : FrameSize;
315   Цикл — for(int32 Channel = 0; Channel < Channels; ++Channel)
317     Объявляет — float *FloatSamples = Pcm[Channel];
318     Цикл — for(int32 i = 0, j = Channel; i < ToConvert; ++i, j += Channels)
320       Объявляет — int32 Sample = FMath::Clamp<int32>(FloatSamples[i] * 32767.0f, -32768, 32767);
321       Записывает в Buffer[Count + j] значение Sample
324   Вызывает vorbis_synthesis_read(&VorbisDecoder->DspState, ToConvert)
326   Обновляет Count операцией += с ToConvert
328   Записывает в SamplesCount значение vorbis_synthesis_pcmout(&VorbisDecoder->DspState, &Pcm)
331 Возвращает Count
```

<a id="sym-473841"></a>

## FWebMMediaPlayer::FWebMMediaPlayer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 20 · function

```
FWebMMediaPlayer::FWebMMediaPlayer(IMediaEventSink & InEventSink)
```

AST · строки 20–24

```
21 Инициализирует — : EventSink(InEventSink) , Samples(MakeShared<FMediaSamples, ESPMode::ThreadSafe>())
23 Пустое тело функции.
```

<a id="sym-473842"></a>

## FWebMMediaPlayer::~FWebMMediaPlayer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 26 · function

```
FWebMMediaPlayer::~FWebMMediaPlayer()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 26–29

```
28 Вызывает Close()
```

<a id="sym-473843"></a>

## FWebMMediaPlayer::GetCodecFromMKVTrack

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 31 · function

```
FWebMMediaPlayer::ETrackCodec FWebMMediaPlayer::GetCodecFromMKVTrack(const char * InMKVCodecName)
```

AST · строки 31–50

```
33 Если (FCStringAnsi::Strcmp(InMKVCodecName, "V_VP8") == 0)
35   Возвращает ETrackCodec::VP8
37 Иначе
37   Если (FCStringAnsi::Strcmp(InMKVCodecName, "V_VP9") == 0)
39     Возвращает ETrackCodec::VP9
41   Иначе
41     Если (FCStringAnsi::Strcmp(InMKVCodecName, "A_OPUS") == 0)
43       Возвращает ETrackCodec::Opus
45     Иначе
45       Если (FCStringAnsi::Strcmp(InMKVCodecName, "A_VORBIS") == 0)
47         Возвращает ETrackCodec::Vorbis
49 Возвращает ETrackCodec::Undefined
```

<a id="sym-473844"></a>

## FWebMMediaPlayer::GetMKVCodec

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 51 · function

```
FString FWebMMediaPlayer::GetMKVCodec(ETrackCodec InCodec)
```

AST · строки 51–76

```
53 Выбор ветви — switch(InCodec)
55   Ветка ETrackCodec::VP8
57     Возвращает FString(TEXT("V_VP8"))
59   Ветка ETrackCodec::VP9
61     Возвращает FString(TEXT("V_VP9"))
63   Ветка ETrackCodec::Opus
65     Возвращает FString(TEXT("A_OPUS"))
67   Ветка ETrackCodec::Vorbis
69     Возвращает FString(TEXT("A_VORBIS"))
71   Ветка default
73     Возвращает FString(TEXT("X_UNKNOWN"))
```

<a id="sym-473845"></a>

## FWebMMediaPlayer::Close

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 79 · function

```
void FWebMMediaPlayer::Close()
```

AST · строки 79–140

```
81 Вызывает VideoDecoder.Reset()
82 Вызывает AudioDecoder.Reset()
83 Вызывает VideoTracks.Empty()
84 Вызывает AudioTracks.Empty()
85 Вызывает MkvReader.Reset()
86 Вызывает MkvSegment.Reset()
87 Записывает в MkvCurrentCluster значение nullptr
88 Записывает в MkvCurrentBlockEntry значение nullptr
89 Вызывает MediaUrl.Empty()
90 Записывает в SelectedAudioTrack значение INDEX_NONE
91 Записывает в SelectedVideoTrack значение INDEX_NONE
92 Вызывает NewPendingVideoCodec.Reset()
93 Вызывает NewPendingAudioCodec.Reset()
94 Записывает в bPendingVideoTrackChange значение false
95 Записывает в bPendingAudioTrackChange значение false
96 Записывает в CurrentSeekIndex значение 0
97 Записывает в CurrentLoopIndex значение 0
98 Записывает в CurrentTime значение FTimespan::Zero()
99 Вызывает SeekToTime.Reset()
100 Вызывает SeekTo.Reset()
101 Вызывает CurrentVideoTime.Reset()
102 Вызывает CurrentAudioTime.Reset()
103 Записывает в bFileReachedEOS значение false
104 Записывает в bFileError значение false
105 Записывает в bDecodeError значение false
106 Записывает в bLooping значение false
108 Вызывает VideoFramesReadyForDecode.Empty()
109 Вызывает AudioFramesReadyForDecode.Empty()
110 Вызывает LoadedVideoFrames.Empty()
111 Вызывает LoadedAudioFrames.Empty()
112 Записывает в MovieDuration значение FTimespan::Zero()
113 Записывает в VideoFrameRate.Numerator значение 0
114 Записывает в VideoFrameRate.Denominator значение 0
115 Записывает в bRecalculateFrameRate значение false
117 Вызывает VideoFrameDoneDelegate.Unbind()
118 Вызывает AudioFrameDoneDelegate.Unbind()
120 Вызывает DecodedSamplesLock.Lock()
121 Записывает в NumDecodingEnqueuedVideoFrames значение 0
122 Записывает в NumDecodingEnqueuedAudioFrames значение 0
123 Вызывает DecodedVideoFrames.Empty()
124 Вызывает DecodedAudioFrames.Empty()
125 Вызывает DecodedSamplesLock.Unlock()
127 Объявляет — TSharedPtr<FMediaSamples, ESPMode::ThreadSafe> NewSamples(MakeShared<FMediaSamples, ESPMode::ThreadSafe>());
128 Вызывает MediaSamplesLock.Lock()
129 Вызывает Swap(Samples, NewSamples)
130 Вызывает MediaSamplesLock.Unlock()
131 Вызывает NewSamples.Reset()
133 Если (CurrentState != EMediaState::Closed)
135   Записывает в CurrentState значение EMediaState::Closed
137   Вызывает OutEvents.Push(EMediaEvent::TracksChanged)
138   Вызывает OutEvents.Push(EMediaEvent::MediaClosed)
```

<a id="sym-473846"></a>

## FWebMMediaPlayer::GetCache

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 142 · function

```
IMediaCache & FWebMMediaPlayer::GetCache()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 142–145

```
144 Возвращает *this
```

<a id="sym-473847"></a>

## FWebMMediaPlayer::GetControls

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 147 · function

```
IMediaControls & FWebMMediaPlayer::GetControls()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 147–150

```
149 Возвращает *this
```

<a id="sym-473848"></a>

## FWebMMediaPlayer::GetInfo

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 152 · function

```
FString FWebMMediaPlayer::GetInfo() const
```

Возвращает результат TEXT с аргументами "WebMMedia information not implemented yet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 152–155

```
154 Возвращает TEXT("WebMMedia information not implemented yet")
```

<a id="sym-473849"></a>

## FWebMMediaPlayer::GetPlayerPluginGUID

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 157 · function

```
FGuid FWebMMediaPlayer::GetPlayerPluginGUID() const
```

AST · строки 157–161

```
159 Объявляет — static FGuid PlayerPluginGUID(0xdfbb4e57, 0x07dc4b4a, 0xa25b5cba, 0x0f963ac3);
160 Возвращает PlayerPluginGUID
```

<a id="sym-473850"></a>

## FWebMMediaPlayer::GetSamples

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 163 · function

```
IMediaSamples & FWebMMediaPlayer::GetSamples()
```

Границы Ctags · строки 163–167

```
165 Объявляет — FScopeLock lock(&MediaSamplesLock);
166 Возвращает *Samples.Get()
```

<a id="sym-473851"></a>

## FWebMMediaPlayer::GetStats

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 169 · function

```
FString FWebMMediaPlayer::GetStats() const
```

Возвращает результат TEXT с аргументами "WebMMedia stats information not implemented yet". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 169–172

```
171 Возвращает TEXT("WebMMedia stats information not implemented yet")
```

<a id="sym-473852"></a>

## FWebMMediaPlayer::GetTracks

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 174 · function

```
IMediaTracks & FWebMMediaPlayer::GetTracks()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 174–177

```
176 Возвращает *this
```

<a id="sym-473853"></a>

## FWebMMediaPlayer::GetUrl

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 179 · function

```
FString FWebMMediaPlayer::GetUrl() const
```

AST · строки 179–182

```
181 Возвращает MediaUrl
```

<a id="sym-473854"></a>

## FWebMMediaPlayer::GetView

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 184 · function

```
IMediaView & FWebMMediaPlayer::GetView()
```

Результатом служит текущий экземпляр. Тип возврата определяет, будет ли результат ссылкой или значением.

Границы Ctags · строки 184–187

```
186 Возвращает *this
```

<a id="sym-473855"></a>

## FWebMMediaPlayer::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 189 · function

```
bool FWebMMediaPlayer::Open(const FString & Url,const IMediaOptions *)
```

AST · строки 189–245

```
191 Если (CurrentState == EMediaState::Error)
193   Возвращает false
196 Вызывает Close()
198 Если ((Url.IsEmpty()))
200   Возвращает false
203 Записывает в MediaUrl значение Url
206 Если (!Url.StartsWith(TEXT("file://")))
208   Вызывает UE_LOGF(LogWebMMedia, Error, "Not supported URL: %ls", *Url)
209   Возвращает false
212 Объявляет — FString FilePath = Url.RightChop(7);
213 Вызывает FPaths::NormalizeFilename(FilePath)
215 Вызывает MkvReader.Reset(new FMkvFileReader())
216 Если (!MkvReader->Open(*FilePath))
218   Вызывает UE_LOGF(LogWebMMedia, Error, "Failed opening video file: %ls", *FilePath)
219   Возвращает false
222 Если (!MkvRead())
224   Вызывает MkvReader.Reset()
226   Вызывает UE_LOGF(LogWebMMedia, Error, "Error parsing matroska file: %ls", *FilePath)
227   Возвращает false
230 Вызывает VideoDecoder.Reset(new FWebMVideoDecoder(*this))
231 Вызывает AudioDecoder.Reset(new FWebMAudioDecoder(*this))
232 Записывает в CurrentState значение EMediaState::Stopped
233 Записывает в bFileReachedEOS значение false
234 Записывает в bFileError значение false
235 Записывает в bDecodeError значение false
238 Вызывает OutEvents.Push(EMediaEvent::TracksChanged)
239 Вызывает OutEvents.Push(EMediaEvent::MediaOpened)
241 Вызывает VideoFrameDoneDelegate.BindRaw(this, &FWebMMediaPlayer::ReturnVideoSample)
242 Вызывает AudioFrameDoneDelegate.BindRaw(this, &FWebMMediaPlayer::ReturnAudioSample)
244 Возвращает true
```

<a id="sym-473856"></a>

## FWebMMediaPlayer::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 247 · function

```
bool FWebMMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> &,const FString &,const IMediaOptions *)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 247–251

```
250 Возвращает false
```

<a id="sym-473857"></a>

## FWebMMediaPlayer::TickInternal

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 253 · function

```
void FWebMMediaPlayer::TickInternal()
```

AST · строки 253–557

```
256 Если (CurrentState == EMediaState::Closed || CurrentState == EMediaState::Error || CurrentState == EMediaState::Stopped || bFileError || bDecodeError)
261   Завершает вызов без значения
265 Объявляет — bool bSeekPending = SeekToTime.IsSet();
266 Если (bSeekPending)
268   Записывает в CurrentTime значение SeekToTime.GetValue()
269   Вызывает EventSink.ReceiveMediaEvent(EMediaEvent::SeekCompleted)
273 Если (bSeekPending || bPendingVideoTrackChange || bPendingAudioTrackChange)
276   Если (CurrentTime < FTimespan::Zero())
278     Записывает в CurrentTime значение FTimespan::Zero()
280   Иначе
280     Если (CurrentTime > MovieDuration)
282       Записывает в CurrentTime значение MovieDuration
285   Объявляет — bool bDeselectVideo = bPendingVideoTrackChange && SelectedVideoTrack == INDEX_NONE;
286   Объявляет — bool bDeselectAudio = bPendingAudioTrackChange && SelectedAudioTrack == INDEX_NONE;
287   Объявляет — bool bDeselectOnly = !bSeekPending && ((bPendingVideoTrackChange && bDeselectVideo && !bPendingAudioTrackChange) || (bPendingAudioTrackChange && bDeselectAudio && !bPendingVideoTrackChange) || (bDeselectVideo && bDeselectAudio));
292   Если (!bDeselectOnly)
295     Вызывает SeekTo.Reset()
296     Записывает в SeekTo.TargetTime значение CurrentTime
297     Записывает в SeekTo.bAwaitTime значение true
298     Вызывает SeekToTime.Reset()
299     Вызывает CurrentVideoTime.Reset()
300     Вызывает CurrentAudioTime.Reset()
303     Вызывает VideoFramesReadyForDecode.Empty()
304     Вызывает AudioFramesReadyForDecode.Empty()
305     Вызывает LoadedVideoFrames.Empty()
306     Вызывает LoadedAudioFrames.Empty()
307     Вызывает Samples->FlushSamples()
308     Если (bPendingVideoTrackChange && SelectedVideoTrack != INDEX_NONE)
310       Записывает в NewPendingVideoCodec значение GetCodecFromMKVTrack(VideoTracks[SelectedVideoTrack]->GetCodecId())
312     Если (bPendingAudioTrackChange && SelectedAudioTrack != INDEX_NONE)
314       Записывает в NewPendingAudioCodec значение GetCodecFromMKVTrack(AudioTracks[SelectedAudioTrack]->GetCodecId())
316     Вызывает MkvSeekToTime(CurrentTime)
317     Записывает в bFileReachedEOS значение false
318     Операция — ++CurrentDecoderIndex
320   Иначе
322     Если (bDeselectVideo)
324       Вызывает VideoFramesReadyForDecode.Empty()
325       Вызывает LoadedVideoFrames.Empty()
332     Если (bDeselectAudio)
334       Вызывает AudioFramesReadyForDecode.Empty()
335       Вызывает LoadedAudioFrames.Empty()
343   Записывает в bPendingVideoTrackChange значение false
344   Записывает в bPendingAudioTrackChange значение false
348 Если (SelectedVideoTrack == INDEX_NONE && SelectedAudioTrack == INDEX_NONE)
350   Завершает вызов без значения
353 Если (bFileReachedEOS)
355   Если (bLooping)
357     Записывает в MkvCurrentCluster значение MkvSegment->FindCluster(0)
358     Записывает в MkvCurrentBlockEntry значение nullptr
359     Операция — ++CurrentLoopIndex
360     Записывает в bFileReachedEOS значение false
362   Иначе
364     Завершает вызов без значения
369 Объявляет — int32 kNumFutureVideoFrames = VideoFrameRate.IsValid() ? (int32) VideoFrameRate.AsDecimal() : 30;
370 Записывает в kNumFutureVideoFrames значение kNumFutureVideoFrames > 60 ? 60 : kNumFutureVideoFrames < 5 ? 5 : kNumFutureVideoFrames
371 Объявляет — const int32 kNumFutureAudioFrames = 60;
373 Объявляет — int64 CurrentSequenceIndex = FMediaTimeStamp::MakeIndexValue(CurrentSeekIndex, CurrentLoopIndex);
376 Цикл с условием — while(1)
378   Объявляет — bool bHaveEnough = true;
379   Объявляет — const bool bNeedVideo = SelectedVideoTrack != INDEX_NONE;
380   Объявляет — const bool bNeedAudio = SelectedAudioTrack != INDEX_NONE;
381   Если (bNeedVideo)
383     Записывает в bHaveEnough значение (VideoFramesReadyForDecode.Num() + LoadedVideoFrames.Num()) >= kNumFutureVideoFrames
385   Иначе
385     Если (bNeedAudio)
387       Записывает в bHaveEnough значение (AudioFramesReadyForDecode.Num() + LoadedAudioFrames.Num()) >= kNumFutureAudioFrames
389   Если (bHaveEnough)
391     Выходит из ближайшего цикла или switch — break;
394   Вызывает MkvSeekToNextValidBlock()
396   Если (bFileReachedEOS || bFileError)
398     Выходит из ближайшего цикла или switch — break;
401   Объявляет — auto Blk = MkvCurrentBlockEntry->GetBlock();
402   Объявляет — const auto TrackNumber = Blk->GetTrackNumber();
403   Объявляет — const bool bIsVideo = bNeedVideo && VideoTracks[SelectedVideoTrack]->GetNumber() == TrackNumber;
404   Объявляет — const bool bIsAudio = bNeedAudio && AudioTracks[SelectedAudioTrack]->GetNumber() == TrackNumber;
405   Если (!bIsVideo && !bIsAudio)
407     Переходит к следующей итерации — continue;
410   Объявляет — FTimespan Timestamp(MkvCurrentBlockEntry->GetBlock()->GetTime(MkvCurrentCluster) / 100);
411   Объявляет — const bool bIsKeyframe = MkvCurrentBlockEntry->GetBlock()->IsKey();
412   Объявляет — const bool bIsInvisible = MkvCurrentBlockEntry->GetBlock()->IsInvisible();
413   Вызывает check(!bIsInvisible)
416   Если (SeekTo.bAwaitTime)
419     Если (bIsVideo)
421       Если (bIsKeyframe)
423         Записывает в SeekTo.bGotVideoKeyframe значение true
424         Записывает в SeekTo.TargetTime значение Timestamp
425         Записывает в CurrentTime значение Timestamp
427       Иначе
427         Если (!SeekTo.bGotVideoKeyframe)
429           Переходит к следующей итерации — continue;
434     Иначе
434       Если (bIsAudio && bNeedVideo && !SeekTo.bGotVideoKeyframe)
436         Переходит к следующей итерации — continue;
439     Если (Timestamp < SeekTo.TargetTime)
441       Переходит к следующей итерации — continue;
443     Иначе
445       Вызывает SeekTo.Reset()
449   Объявляет — const int32 FrameCount = (int32) MkvCurrentBlockEntry->GetBlock()->GetFrameCount();
450   Цикл — for(int32 i=0; i<FrameCount; ++i)
452     Объявляет — const mkvparser::Block::Frame& MkvFrame = MkvCurrentBlockEntry->GetBlock()->GetFrame(i);
454     Объявляет — TSharedPtr<FWebMFrame, ESPMode::ThreadSafe> Frame = MakeShared<FWebMFrame>();
455     Записывает в Frame->Time значение i==0 ? Timestamp : FTimespan::MinValue()
456     Записывает в Frame->SequenceIndex значение CurrentSequenceIndex
457     Записывает в Frame->DecoderIndex значение CurrentDecoderIndex
458     Записывает в Frame->bIsKeyframe значение bIsKeyframe
460     Вызывает Frame->Data.SetNumUninitialized(MkvFrame.len)
461     Объявляет — bool bReadOk = 0 == MkvFrame.Read(MkvReader.Get(), Frame->Data.GetData());
462     Если (bIsVideo)
464       Вызывает LoadedVideoFrames.Add(Frame)
466     Иначе
466       Если (bIsAudio)
468         Вызывает LoadedAudioFrames.Add(Frame)
473 Объявляет — auto FixDurationsAndTimestamps = [](TArray<TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>>& InFrames, FTimespan& InOutDurationSum, bool bIsFinalFrame, FTimespan InMovieDuration) -> int32 { if (bIsFinalFrame) { TSharedPtr<FWebMFrame, ESPMode::ThreadSafe> Frame = MakeShared<FWebMFrame>(); Frame->Time = InMovieDuration; InFrames.Emplace(MoveTemp(Frame)); } int32 LastGoodSampleIndex = -1; for(int32 i=0, iMax=InFrames.Num(); i<iMax; ++i) { if (InFrames[i]->Duration == FTimespan::Zero()) { // Look forward to where the next sample that has a timestamp is. for(int32 j=i+1; j<iMax; ++j) { if (InFrames[j]->Time > FTimespan::Zero()) { int32 NumF = j - i; FTimespan DurationSpan = InFrames[j]->Time - InFrames[i]->Time; if (DurationSpan < FTimespan::Zero()) { DurationSpan = FTimespan::Zero(); } InOutDurationSum += DurationSpan; if (NumF == 1) { InFrames[i]->Duration = DurationSpan; LastGoodSampleIndex = i; } else { FTimespan DurPerSample = DurationSpan / NumF; for(int32 k=i; k<j-1; ++k) { InFrames[k]->Duration = DurPerSample; InFrames[k+1]->Time = InFrames[k]->Time + InFrames[k]->Duration; } InFrames[j-1]->Duration = InFrames[j]->Time - InFrames[j-1]->Time; i = j - 1; LastGoodSampleIndex = i; } break; } } } } if (bIsFinalFrame) { InFrames.Pop(); LastGoodSampleIndex = InFrames.Num() - 1; } return LastGoodSampleIndex; };
530 Объявляет — FTimespan DurationSumA, DurationSumV;
531 Объявляет — int32 LastGoodVideoSampleIndex = FixDurationsAndTimestamps(LoadedVideoFrames, DurationSumV, bFileReachedEOS, MovieDuration);
532 Объявляет — int32 LastGoodAudioSampleIndex = FixDurationsAndTimestamps(LoadedAudioFrames, DurationSumA, bFileReachedEOS, MovieDuration);
533 Если (bRecalculateFrameRate && LastGoodVideoSampleIndex > 1)
535   Записывает в VideoFrameRate.Numerator значение ETimespan::TicksPerSecond
536   Записывает в VideoFrameRate.Denominator значение DurationSumV.GetTicks() / (LastGoodVideoSampleIndex + 1)
537   Записывает в bRecalculateFrameRate значение false
541 Если (LastGoodVideoSampleIndex >= 0)
543   Цикл — for(int32 i=0; i<=LastGoodVideoSampleIndex; ++i)
545     Вызывает VideoFramesReadyForDecode.Emplace(LoadedVideoFrames[0])
546     Вызывает LoadedVideoFrames.RemoveAt(0)
549 Если (LastGoodAudioSampleIndex >= 0)
551   Цикл — for(int32 i=0; i<=LastGoodAudioSampleIndex; ++i)
553     Вызывает AudioFramesReadyForDecode.Emplace(LoadedAudioFrames[0])
554     Вызывает LoadedAudioFrames.RemoveAt(0)
```

<a id="sym-473858"></a>

## FWebMMediaPlayer::TickInternal::__anonf821b0c80102

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 474 · function

```
int32 FWebMMediaPlayer::TickInternal::__anonf821b0c80102(TArray<TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>>& InFrames, FTimespan& InOutDurationSum, bool bIsFinalFrame, FTimespan InMovieDuration)
```

Лямбда AST · строки 474–527

```
473 Захват лямбды — []
475 Если (bIsFinalFrame)
477   Объявляет — TSharedPtr<FWebMFrame, ESPMode::ThreadSafe> Frame = MakeShared<FWebMFrame>();
478   Записывает в Frame->Time значение InMovieDuration
479   Вызывает InFrames.Emplace(MoveTemp(Frame))
482 Объявляет — int32 LastGoodSampleIndex = -1;
483 Цикл — for(int32 i=0, iMax=InFrames.Num(); i<iMax; ++i)
485   Если (InFrames[i]->Duration == FTimespan::Zero())
488     Цикл — for(int32 j=i+1; j<iMax; ++j)
490       Если (InFrames[j]->Time > FTimespan::Zero())
492         Объявляет — int32 NumF = j - i;
493         Объявляет — FTimespan DurationSpan = InFrames[j]->Time - InFrames[i]->Time;
494         Если (DurationSpan < FTimespan::Zero())
496           Записывает в DurationSpan значение FTimespan::Zero()
498         Обновляет InOutDurationSum операцией += с DurationSpan
499         Если (NumF == 1)
501           Записывает в InFrames[i]->Duration значение DurationSpan
502           Записывает в LastGoodSampleIndex значение i
504         Иначе
506           Объявляет — FTimespan DurPerSample = DurationSpan / NumF;
507           Цикл — for(int32 k=i; k<j-1; ++k)
509             Записывает в InFrames[k]->Duration значение DurPerSample
510             Записывает в InFrames[k+1]->Time значение InFrames[k]->Time + InFrames[k]->Duration
512           Записывает в InFrames[j-1]->Duration значение InFrames[j]->Time - InFrames[j-1]->Time
513           Записывает в i значение j - 1
514           Записывает в LastGoodSampleIndex значение i
516         Выходит из ближайшего цикла или switch — break;
521 Если (bIsFinalFrame)
523   Вызывает InFrames.Pop()
524   Записывает в LastGoodSampleIndex значение InFrames.Num() - 1
526 Возвращает LastGoodSampleIndex
```

<a id="sym-473859"></a>

## FWebMMediaPlayer::TickInput

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 559 · function

```
void FWebMMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan)
```

AST · строки 559–705

```
561 Вызывает TickInternal()
564 Перебор — for(const auto& Event : OutEvents)
566   Вызывает EventSink.ReceiveMediaEvent(Event)
568 Вызывает OutEvents.Empty()
569 Если (CurrentState == EMediaState::Error)
571   Завершает вызов без значения
576 Если (!bDecodeError)
578   Объявляет — const int32 kMaxPendingVideoFrames = 5;
579   Объявляет — const int32 kMaxPendingAudioFrames = 10;
581   Если (NumDecodingEnqueuedVideoFrames < kMaxPendingVideoFrames)
583     Объявляет — int32 FramesNeeded = kMaxPendingVideoFrames - NumDecodingEnqueuedVideoFrames;
584     Объявляет — TArray<TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>> FramesForDecode;
585     Объявляет — FScopeLock lock(&DecodedSamplesLock);
586     Цикл — for(int32 i=0; i<FramesNeeded && VideoFramesReadyForDecode.Num(); ++i)
588       Вызывает FramesForDecode.Emplace(VideoFramesReadyForDecode[0])
589       Вызывает VideoFramesReadyForDecode.RemoveAt(0)
591     Если (FramesForDecode.Num())
594       Если (NewPendingVideoCodec.IsSet())
596         Записывает в FramesForDecode[0]->CodecName значение GetMKVCodec(NewPendingVideoCodec.GetValue())
597         Вызывает NewPendingVideoCodec.Reset()
599       Обновляет NumDecodingEnqueuedVideoFrames операцией += с FramesForDecode.Num()
600       Вызывает VideoDecoder->DecodeVideoFramesAsync(FramesForDecode)
604   Если (NumDecodingEnqueuedAudioFrames < kMaxPendingAudioFrames)
606     Объявляет — int32 FramesNeeded = kMaxPendingAudioFrames - NumDecodingEnqueuedAudioFrames;
607     Объявляет — TArray<TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>> FramesForDecode;
608     Объявляет — FScopeLock lock(&DecodedSamplesLock);
609     Цикл — for(int32 i=0; i<FramesNeeded && AudioFramesReadyForDecode.Num(); ++i)
611       Вызывает FramesForDecode.Emplace(AudioFramesReadyForDecode[0])
612       Вызывает AudioFramesReadyForDecode.RemoveAt(0)
614     Если (FramesForDecode.Num())
617       Если (NewPendingAudioCodec.IsSet())
619         Записывает в FramesForDecode[0]->CodecName значение GetMKVCodec(NewPendingAudioCodec.GetValue())
620         Вызывает NewPendingAudioCodec.Reset()
621         Объявляет — size_t CSDSize = 0;
622         Объявляет — const uint8* CSD = AudioTracks[SelectedAudioTrack]->GetCodecPrivate(CSDSize);
623         Записывает в FramesForDecode[0]->CodecSpecificData значение MakeConstArrayView<uint8>(CSD, (int32)CSDSize)
624         Записывает в FramesForDecode[0]->NumChannels значение (int32) AudioTracks[SelectedAudioTrack]->GetChannels()
625         Записывает в FramesForDecode[0]->SamplingRate значение (int32) AudioTracks[SelectedAudioTrack]->GetSamplingRate()
627       Обновляет NumDecodingEnqueuedAudioFrames операцией += с FramesForDecode.Num()
628       Вызывает AudioDecoder->DecodeAudioFramesAsync(FramesForDecode)
634 Вызывает DecodedSamplesLock.Lock()
635 Цикл с условием — while(Samples->CanReceiveVideoSamples(1) && DecodedVideoFrames.Num())
637   Объявляет — auto VideoFrame = DecodedVideoFrames[0];
638   Вызывает DecodedVideoFrames.RemoveAt(0)
639   Вызывает Samples->AddVideo(VideoFrame.ToSharedRef())
640   Операция — --NumDecodingEnqueuedVideoFrames
642 Цикл с условием — while(Samples->CanReceiveAudioSamples(1) && DecodedAudioFrames.Num())
644   Объявляет — auto AudioFrame = DecodedAudioFrames[0];
645   Вызывает DecodedAudioFrames.RemoveAt(0)
646   Вызывает Samples->AddAudio(AudioFrame.ToSharedRef())
647   Операция — --NumDecodingEnqueuedAudioFrames
649 Вызывает DecodedSamplesLock.Unlock()
652 Если ((bFileError || bDecodeError) && CurrentState != EMediaState::Error)
654   Записывает в CurrentState значение EMediaState::Error
655   Вызывает OutEvents.Push(EMediaEvent::PlaybackSuspended)
656   Вызывает LoadedVideoFrames.Empty()
657   Вызывает LoadedAudioFrames.Empty()
658   Вызывает VideoFramesReadyForDecode.Empty()
659   Вызывает AudioFramesReadyForDecode.Empty()
660   Завершает вызов без значения
664 Если (CurrentState == EMediaState::Playing)
666   Если (SelectedVideoTrack != INDEX_NONE && VideoTracks.Num())
668     Объявляет — FScopeLock lock(&TimeLock);
669     Если (CurrentVideoTime.IsSet())
671       Записывает в CurrentTime значение CurrentVideoTime.GetValue()
674   Иначе
674     Если (SelectedAudioTrack != INDEX_NONE && AudioTracks.Num())
676       Объявляет — FScopeLock lock(&TimeLock);
677       Если (CurrentAudioTime.IsSet())
679         Записывает в CurrentTime значение CurrentAudioTime.GetValue()
682     Иначе
684       Обновляет CurrentTime операцией += с DeltaTime
685       Если (CurrentTime > MovieDuration)
687         Записывает в CurrentTime значение MovieDuration
693 Если (!bLooping && bFileReachedEOS && CurrentState == EMediaState::Playing)
696   Если (VideoFramesReadyForDecode.IsEmpty() && AudioFramesReadyForDecode.IsEmpty() && LoadedVideoFrames.IsEmpty() && LoadedAudioFrames.IsEmpty())
699     Записывает в CurrentTime значение MovieDuration
700     Записывает в CurrentState значение EMediaState::Paused
701     Вызывает OutEvents.Push(EMediaEvent::PlaybackEndReached)
702     Вызывает OutEvents.Push(EMediaEvent::PlaybackSuspended)
```

<a id="sym-473860"></a>

## FWebMMediaPlayer::GetAudioTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 710 · function

```
bool FWebMMediaPlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

AST · строки 710–728

```
712 Если (FormatIndex != 0)
715   Возвращает false
718 Если (TrackIndex == INDEX_NONE || TrackIndex >= AudioTracks.Num())
720   Возвращает false
723 Записывает в OutFormat.BitsPerSample значение AudioTracks[TrackIndex]->GetBitDepth()
724 Записывает в OutFormat.NumChannels значение AudioTracks[TrackIndex]->GetChannels()
725 Записывает в OutFormat.SampleRate значение AudioTracks[TrackIndex]->GetSamplingRate()
726 Записывает в OutFormat.TypeName значение UTF8_TO_TCHAR(AudioTracks[TrackIndex]->GetCodecNameAsUTF8())
727 Возвращает true
```

<a id="sym-473861"></a>

## FWebMMediaPlayer::GetNumTracks

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 730 · function

```
int32 FWebMMediaPlayer::GetNumTracks(EMediaTrackType TrackType) const
```

AST · строки 730–745

```
732 Если (TrackType == EMediaTrackType::Audio)
734   Возвращает AudioTracks.Num()
736 Иначе
736   Если (TrackType == EMediaTrackType::Video)
738     Возвращает VideoTracks.Num()
740   Иначе
743     Возвращает 0
```

<a id="sym-473862"></a>

## FWebMMediaPlayer::GetNumTrackFormats

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 747 · function

```
int32 FWebMMediaPlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 747–751

```
750 Возвращает 1
```

<a id="sym-473863"></a>

## FWebMMediaPlayer::GetSelectedTrack

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 753 · function

```
int32 FWebMMediaPlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

AST · строки 753–767

```
755 Если (TrackType == EMediaTrackType::Audio)
757   Возвращает SelectedAudioTrack
759 Иначе
759   Если (TrackType == EMediaTrackType::Video)
761     Возвращает SelectedVideoTrack
763   Иначе
765     Возвращает INDEX_NONE
```

<a id="sym-473864"></a>

## FWebMMediaPlayer::GetTrackDisplayName

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 769 · function

```
FText FWebMMediaPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 769–772

```
771 Возвращает FText::FromString(GetTrackName(TrackType, TrackIndex))
```

<a id="sym-473865"></a>

## FWebMMediaPlayer::GetTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 774 · function

```
int32 FWebMMediaPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 774–778

```
777 Возвращает 0
```

<a id="sym-473866"></a>

## FWebMMediaPlayer::GetTrackLanguage

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 780 · function

```
FString FWebMMediaPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 780–785

```
783 Объявляет — static FString Language(TEXT("Default"));
784 Возвращает Language
```

<a id="sym-473867"></a>

## FWebMMediaPlayer::GetTrackName

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 787 · function

```
FString FWebMMediaPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

AST · строки 787–804

```
789 Объявляет — FString TrackName(TEXT("None"));
791 Если (TrackIndex != INDEX_NONE)
793   Если (TrackType == EMediaTrackType::Audio && TrackIndex < AudioTracks.Num())
795     Записывает в TrackName значение AudioTracks[TrackIndex]->GetNameAsUTF8() ? UTF8_TO_TCHAR(AudioTracks[TrackIndex]->GetNameAsUTF8()) : FString::Printf(TEXT("Track %d"), TrackIndex)
797   Иначе
797     Если (TrackType == EMediaTrackType::Video && TrackIndex < VideoTracks.Num())
799       Записывает в TrackName значение VideoTracks[TrackIndex]->GetNameAsUTF8() ? UTF8_TO_TCHAR(VideoTracks[TrackIndex]->GetNameAsUTF8()) : FString::Printf(TEXT("Track %d"), TrackIndex)
803 Возвращает TrackName
```

<a id="sym-473868"></a>

## FWebMMediaPlayer::GetVideoTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 806 · function

```
bool FWebMMediaPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

AST · строки 806–824

```
808 Если (FormatIndex != 0)
811   Возвращает false
814 Если (TrackIndex == INDEX_NONE || TrackIndex >= VideoTracks.Num())
816   Возвращает false
819 Записывает в OutFormat.Dim значение FIntPoint(VideoTracks[TrackIndex]->GetWidth(), VideoTracks[TrackIndex]->GetHeight())
820 Записывает в OutFormat.FrameRate значение VideoFrameRate.IsValid() ? VideoFrameRate.AsDecimal() : 0.0f
821 Записывает в OutFormat.TypeName значение UTF8_TO_TCHAR(VideoTracks[TrackIndex]->GetCodecNameAsUTF8())
822 Записывает в OutFormat.FrameRates значение TRange<float>{ OutFormat.FrameRate }
823 Возвращает true
```

<a id="sym-473869"></a>

## FWebMMediaPlayer::SelectTrack

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 826 · function

```
bool FWebMMediaPlayer::SelectTrack(EMediaTrackType InTrackType,int32 InTrackIndex)
```

AST · строки 826–864

```
828 Если (InTrackType == EMediaTrackType::Video && InTrackIndex != SelectedVideoTrack && (InTrackIndex == INDEX_NONE || (InTrackIndex >= 0 && InTrackIndex < VideoTracks.Num())))
830   Записывает в bPendingVideoTrackChange значение true
831   Записывает в SelectedVideoTrack значение InTrackIndex
832   Если (SelectedVideoTrack != INDEX_NONE)
834     Объявляет — const mkvparser::VideoTrack* VideoTrack = VideoTracks[SelectedVideoTrack];
836     Объявляет — auto DefDurNanos = VideoTrack->GetDefaultDuration();
837     Если (DefDurNanos == 0)
839       Вызывает UE_LOGF(LogWebMMedia, Error, "Video track default duration not present in file")
841     Записывает в VideoFrameRate.Numerator значение ETimespan::TicksPerSecond
842     Записывает в VideoFrameRate.Denominator значение DefDurNanos / 100
844     Если (VideoFrameRate.IsValid() && VideoFrameRate.AsDecimal() > 60.5)
846       Записывает в VideoFrameRate значение FFrameRate(30,1)
847       Записывает в bRecalculateFrameRate значение true
850   Иначе
852     Записывает в VideoFrameRate.Numerator значение 0
853     Записывает в VideoFrameRate.Denominator значение 1
855   Возвращает true
857 Иначе
857   Если (InTrackType == EMediaTrackType::Audio && InTrackIndex != SelectedAudioTrack && (InTrackIndex == INDEX_NONE || (InTrackIndex >= 0 && InTrackIndex < AudioTracks.Num())))
859     Записывает в bPendingAudioTrackChange значение true
860     Записывает в SelectedAudioTrack значение InTrackIndex
861     Возвращает true
863 Возвращает false
```

<a id="sym-473870"></a>

## FWebMMediaPlayer::SetTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 866 · function

```
bool FWebMMediaPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

AST · строки 866–877

```
868 Если (FormatIndex == 0)
870   Возвращает true
872 Иначе
875   Возвращает false
```

<a id="sym-473871"></a>

## FWebMMediaPlayer::CanControl

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 882 · function

```
bool FWebMMediaPlayer::CanControl(EMediaControl Control) const
```

AST · строки 882–897

```
884 Если (Control == EMediaControl::Pause)
886   Возвращает (CurrentState == EMediaState::Playing || CurrentState == EMediaState::Preparing)
888 Иначе
888   Если (Control == EMediaControl::Resume)
890     Возвращает (CurrentState == EMediaState::Playing) || (CurrentState == EMediaState::Stopped)
892   Иначе
892     Если (Control == EMediaControl::Seek)
894       Возвращает (CurrentState != EMediaState::Closed) && (CurrentState != EMediaState::Error)
896 Возвращает false
```

<a id="sym-473872"></a>

## FWebMMediaPlayer::GetDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 899 · function

```
FTimespan FWebMMediaPlayer::GetDuration() const
```

AST · строки 899–902

```
901 Возвращает MovieDuration
```

<a id="sym-473873"></a>

## FWebMMediaPlayer::GetRate

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 904 · function

```
float FWebMMediaPlayer::GetRate() const
```

AST · строки 904–907

```
906 Возвращает CurrentState == EMediaState::Playing ? 1.0f : 0.0f
```

<a id="sym-473874"></a>

## FWebMMediaPlayer::GetState

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 909 · function

```
EMediaState FWebMMediaPlayer::GetState() const
```

AST · строки 909–912

```
911 Возвращает CurrentState
```

<a id="sym-473875"></a>

## FWebMMediaPlayer::GetStatus

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 914 · function

```
EMediaStatus FWebMMediaPlayer::GetStatus() const
```

AST · строки 914–917

```
916 Возвращает CurrentState == EMediaState::Preparing ? EMediaStatus::Buffering : EMediaStatus::None
```

<a id="sym-473876"></a>

## FWebMMediaPlayer::GetSupportedRates

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 919 · function

```
TRangeSet<float> FWebMMediaPlayer::GetSupportedRates(EMediaRateThinning) const
```

AST · строки 919–925

```
921 Объявляет — TRangeSet<float> Result;
922 Вызывает Result.Add(TRange<float>(0.0f))
923 Вызывает Result.Add(TRange<float>(1.0f))
924 Возвращает Result
```

<a id="sym-473877"></a>

## FWebMMediaPlayer::GetTime

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 927 · function

```
FTimespan FWebMMediaPlayer::GetTime() const
```

AST · строки 927–930

```
929 Возвращает CurrentTime
```

<a id="sym-473878"></a>

## FWebMMediaPlayer::IsLooping

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 932 · function

```
bool FWebMMediaPlayer::IsLooping() const
```

AST · строки 932–935

```
934 Возвращает bLooping
```

<a id="sym-473879"></a>

## FWebMMediaPlayer::Seek

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 937 · function

```
bool FWebMMediaPlayer::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

AST · строки 937–947

```
939 Если (CurrentState == EMediaState::Closed || CurrentState == EMediaState::Error)
941   Вызывает UE_LOGF(LogWebMMedia, Warning, "Cannot seek while closed or in error state")
942   Возвращает false
944 Записывает в SeekToTime значение InNewTime
945 Записывает в CurrentSeekIndex значение InAdditionalParams.NewSequenceIndex.Get(0)
946 Возвращает true
```

<a id="sym-473880"></a>

## FWebMMediaPlayer::SetLooping

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 949 · function

```
bool FWebMMediaPlayer::SetLooping(bool Looping)
```

AST · строки 949–953

```
951 Записывает в bLooping значение Looping
952 Возвращает true
```

<a id="sym-473881"></a>

## FWebMMediaPlayer::SetRate

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 955 · function

```
bool FWebMMediaPlayer::SetRate(float Rate)
```

AST · строки 955–976

```
957 Если (CurrentState == EMediaState::Closed || CurrentState == EMediaState::Error)
959   Возвращает false
962 Если (Rate == 0.0f)
964   Вызывает Pause()
965   Возвращает true
967 Иначе
967   Если (Rate == 1.0f)
969     Вызывает Resume()
970     Возвращает true
972   Иначе
974     Возвращает false
```

<a id="sym-473882"></a>

## FWebMMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 978 · function

```
bool FWebMMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag InFlag) const
```

AST · строки 978–995

```
980 Выбор ветви — switch(InFlag)
982   Ветка EFeatureFlag::UsePlaybackTimingV2
984     Возвращает true
986   Ветка EFeatureFlag::PlayerUsesInternalFlushOnSeek
988     Возвращает true
990   Ветка default
992     Возвращает IMediaPlayer::GetPlayerFeatureFlag(InFlag)
```

<a id="sym-473883"></a>

## FWebMMediaPlayer::FlushOnSeekStarted

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 997 · function

```
bool FWebMMediaPlayer::FlushOnSeekStarted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 997–1000

```
999 Возвращает false
```

<a id="sym-473884"></a>

## FWebMMediaPlayer::FlushOnSeekCompleted

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1002 · function

```
bool FWebMMediaPlayer::FlushOnSeekCompleted() const
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 1002–1005

```
1004 Возвращает false
```

<a id="sym-473885"></a>

## FWebMMediaPlayer::MkvRead

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1008 · function

```
bool FWebMMediaPlayer::MkvRead()
```

AST · строки 1008–1082

```
1010 Объявляет — int64 FilePosition = 0;
1011 Если (mkvparser::EBMLHeader().Parse(MkvReader.Get(), FilePosition) != 0)
1013   Возвращает false
1016 Объявляет — mkvparser::Segment* Segment;
1017 Если (mkvparser::Segment::CreateInstance(MkvReader.Get(), FilePosition, Segment) != 0)
1019   Возвращает false
1022 Вызывает MkvSegment.Reset(Segment)
1024 Если (MkvSegment->Load() < 0 || !MkvSegment->GetInfo())
1026   Возвращает false
1029 Записывает в MovieDuration значение FTimespan::FromMicroseconds(MkvSegment->GetInfo()->GetDuration() / 1000)
1032 Объявляет — const mkvparser::Tracks* Tracks = MkvSegment->GetTracks();
1033 Объявляет — int32 NumOfTracks = Tracks->GetTracksCount();
1034 Если (NumOfTracks == 0)
1036   Вызывает UE_LOGF(LogWebMMedia, Warning, "File doesn't have any tracks")
1037   Возвращает false
1040 Цикл — for(int32 i=0; i<NumOfTracks; ++i)
1042   Объявляет — const mkvparser::Track* Track = Tracks->GetTrackByIndex(i);
1043   Вызывает check(Track)
1045   Если (Track->GetType() == mkvparser::Track::kVideo)
1047     Если (GetCodecFromMKVTrack(Track->GetCodecId()) != ETrackCodec::Undefined)
1049       Вызывает VideoTracks.Add(static_cast<const mkvparser::VideoTrack*>(Track))
1051     Иначе
1053       Вызывает UE_LOGF(LogWebMMedia, Warning, "File contains unsupported video track %d: %ls", i, UTF8_TO_TCHAR(Track->GetCodecId()))
1054       Переходит к следующей итерации — continue;
1057   Иначе
1057     Если (Track->GetType() == mkvparser::Track::kAudio)
1059       Если (GetCodecFromMKVTrack(Track->GetCodecId()) != ETrackCodec::Undefined)
1061         Вызывает AudioTracks.Add(static_cast<const mkvparser::AudioTrack*>(Track))
1063       Иначе
1065         Вызывает UE_LOGF(LogWebMMedia, Warning, "File contains unsupported audio track %d: %ls", i, UTF8_TO_TCHAR(Track->GetCodecId()))
1066         Переходит к следующей итерации — continue;
1069     Иначе
1071       Вызывает UE_LOGF(LogWebMMedia, Warning, "File contains unsupported track %d: %ls", i, UTF8_TO_TCHAR(Track->GetCodecId()))
1072       Переходит к следующей итерации — continue;
1076 Если (VideoTracks.IsEmpty() && AudioTracks.IsEmpty())
1078   Вызывает UE_LOGF(LogWebMMedia, Warning, "File doesn't have usable video or audio.")
1079   Возвращает false
1081 Возвращает true
```

<a id="sym-473886"></a>

## FWebMMediaPlayer::MkvSeekToNextValidBlock

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1084 · function

```
void FWebMMediaPlayer::MkvSeekToNextValidBlock()
```

AST · строки 1084–1144

```
1086 Цикл с условием — while(1)
1088   Если (!MkvCurrentCluster)
1090     Если (!MkvSegment)
1092       Записывает в bFileError значение true
1093       Завершает вызов без значения
1095     Записывает в MkvCurrentCluster значение MkvSegment->GetFirst()
1096     Записывает в MkvCurrentBlockEntry значение nullptr
1097     Если (!MkvCurrentCluster)
1099       Записывает в bFileError значение true
1100       Завершает вызов без значения
1104   Если (!MkvCurrentBlockEntry || MkvCurrentBlockEntry->EOS())
1106     Если (MkvCurrentCluster->GetFirst(MkvCurrentBlockEntry) != 0)
1108       Вызывает UE_LOGF(LogWebMMedia, Warning, "Something went wrong while seeking")
1109       Записывает в bFileError значение true
1110       Завершает вызов без значения
1113   Иначе
1115     Если (MkvCurrentCluster->GetNext(MkvCurrentBlockEntry, MkvCurrentBlockEntry) != 0)
1117       Вызывает UE_LOGF(LogWebMMedia, Warning, "Something went wrong while seeking")
1118       Записывает в bFileError значение true
1119       Завершает вызов без значения
1123   Если (!MkvCurrentBlockEntry || MkvCurrentBlockEntry->EOS())
1125     Записывает в MkvCurrentBlockEntry значение nullptr
1126     Записывает в MkvCurrentCluster значение MkvSegment->GetNext(MkvCurrentCluster)
1127     Если (!MkvCurrentCluster)
1129       Записывает в bFileError значение true
1130       Завершает вызов без значения
1132     Если (MkvCurrentCluster->EOS())
1134       Записывает в bFileReachedEOS значение true
1135       Завершает вызов без значения
1137     Иначе
1139       Переходит к следующей итерации — continue;
1142   Завершает вызов без значения
```

<a id="sym-473887"></a>

## FWebMMediaPlayer::MkvSeekToTime

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1146 · function

```
void FWebMMediaPlayer::MkvSeekToTime(const FTimespan & InTime)
```

AST · строки 1146–1154

```
1148 Если (MkvSegment)
1150   Объявляет — uint64 TimeInNs = (uint64)InTime.GetTotalMicroseconds() * 1000U;
1151   Записывает в MkvCurrentCluster значение MkvSegment->FindCluster(TimeInNs)
1152   Записывает в MkvCurrentBlockEntry значение nullptr
```

<a id="sym-473888"></a>

## FWebMMediaPlayer::Resume

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1156 · function

```
void FWebMMediaPlayer::Resume()
```

AST · строки 1156–1160

```
1158 Записывает в CurrentState значение EMediaState::Playing
1159 Вызывает OutEvents.Push(EMediaEvent::PlaybackResumed)
```

<a id="sym-473889"></a>

## FWebMMediaPlayer::Pause

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1162 · function

```
void FWebMMediaPlayer::Pause()
```

AST · строки 1162–1166

```
1164 Записывает в CurrentState значение EMediaState::Paused
1165 Вызывает OutEvents.Push(EMediaEvent::PlaybackSuspended)
```

<a id="sym-473890"></a>

## FWebMMediaPlayer::AddVideoSampleFromDecodingThread

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1168 · function

```
void FWebMMediaPlayer::AddVideoSampleFromDecodingThread(TSharedRef<FWebMMediaTextureSample,ESPMode::ThreadSafe> InSample)
```

AST · строки 1168–1176

```
1170 Если (InSample->GetDecoderIndex() == CurrentDecoderIndex)
1172   Вызывает InSample->SetShutdownPoolableDelegate(VideoFrameDoneDelegate)
1173   Объявляет — FScopeLock lock(&DecodedSamplesLock);
1174   Вызывает DecodedVideoFrames.Emplace(InSample)
```

<a id="sym-473891"></a>

## FWebMMediaPlayer::AddAudioSampleFromDecodingThread

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1178 · function

```
void FWebMMediaPlayer::AddAudioSampleFromDecodingThread(TSharedRef<FWebMMediaAudioSample,ESPMode::ThreadSafe> InSample)
```

AST · строки 1178–1186

```
1180 Если (InSample->GetDecoderIndex() == CurrentDecoderIndex)
1182   Вызывает InSample->SetShutdownPoolableDelegate(AudioFrameDoneDelegate)
1183   Объявляет — FScopeLock lock(&DecodedSamplesLock);
1184   Вызывает DecodedAudioFrames.Emplace(InSample)
```

<a id="sym-473892"></a>

## FWebMMediaPlayer::ReportVideoDecodingError

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1188 · function

```
void FWebMMediaPlayer::ReportVideoDecodingError(FString InErrorMessage)
```

Выполняет присваивание bDecodeError из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1188–1191

```
1190 Записывает в bDecodeError значение true
```

<a id="sym-473893"></a>

## FWebMMediaPlayer::ReportAudioDecodingError

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1193 · function

```
void FWebMMediaPlayer::ReportAudioDecodingError(FString InErrorMessage)
```

Выполняет присваивание bDecodeError из true. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1193–1196

```
1195 Записывает в bDecodeError значение true
```

<a id="sym-473894"></a>

## FWebMMediaPlayer::ReturnVideoSample

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1199 · function

```
void FWebMMediaPlayer::ReturnVideoSample(const FWebMMediaTextureSample * InSample)
```

AST · строки 1199–1206

```
1201 Если (InSample->GetDecoderIndex() == CurrentDecoderIndex)
1203   Объявляет — FScopeLock lock(&TimeLock);
1204   Записывает в CurrentVideoTime значение InSample->GetTime().Time
```

<a id="sym-473895"></a>

## FWebMMediaPlayer::ReturnAudioSample

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.cpp, строка 1208 · function

```
void FWebMMediaPlayer::ReturnAudioSample(const FWebMMediaAudioSample * InSample)
```

AST · строки 1208–1215

```
1210 Если (InSample->GetDecoderIndex() == CurrentDecoderIndex)
1212   Объявляет — FScopeLock lock(&TimeLock);
1213   Записывает в CurrentAudioTime значение InSample->GetTime().Time
```

<a id="sym-473896"></a>

## FWebMMediaPlayer::FWebMMediaPlayer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 42 · prototype

```
FWebMMediaPlayer::FWebMMediaPlayer(IMediaEventSink & InEventSink)
```

[Разбор связанной реализации](symbols-0474.md#sym-473841)

<a id="sym-473897"></a>

## FWebMMediaPlayer::~FWebMMediaPlayer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 43 · prototype

```
FWebMMediaPlayer::~FWebMMediaPlayer()
```

[Разбор связанной реализации](symbols-0474.md#sym-473842)

<a id="sym-473898"></a>

## FWebMMediaPlayer::AddVideoSampleFromDecodingThread

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 47 · prototype

```
void FWebMMediaPlayer::AddVideoSampleFromDecodingThread(TSharedRef<FWebMMediaTextureSample,ESPMode::ThreadSafe> Sample)
```

[Разбор связанной реализации](symbols-0474.md#sym-473890)

Комментарий исходника

```
~ IWebMSamplesSink interface
```

<a id="sym-473899"></a>

## FWebMMediaPlayer::AddAudioSampleFromDecodingThread

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 48 · prototype

```
void FWebMMediaPlayer::AddAudioSampleFromDecodingThread(TSharedRef<FWebMMediaAudioSample,ESPMode::ThreadSafe> Sample)
```

[Разбор связанной реализации](symbols-0474.md#sym-473891)

<a id="sym-473900"></a>

## FWebMMediaPlayer::ReportVideoDecodingError

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 49 · prototype

```
void FWebMMediaPlayer::ReportVideoDecodingError(FString InErrorMessage)
```

[Разбор связанной реализации](symbols-0474.md#sym-473892)

<a id="sym-473901"></a>

## FWebMMediaPlayer::ReportAudioDecodingError

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 50 · prototype

```
void FWebMMediaPlayer::ReportAudioDecodingError(FString InErrorMessage)
```

[Разбор связанной реализации](symbols-0474.md#sym-473893)

<a id="sym-473902"></a>

## FWebMMediaPlayer::Close

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 54 · prototype

```
void FWebMMediaPlayer::Close()
```

[Разбор связанной реализации](symbols-0474.md#sym-473845)

Комментарий исходника

```
~ IMediaPlayer interface
```

<a id="sym-473903"></a>

## FWebMMediaPlayer::GetCache

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 55 · prototype

```
IMediaCache & FWebMMediaPlayer::GetCache()
```

[Разбор связанной реализации](symbols-0474.md#sym-473846)

<a id="sym-473904"></a>

## FWebMMediaPlayer::GetControls

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 56 · prototype

```
IMediaControls & FWebMMediaPlayer::GetControls()
```

[Разбор связанной реализации](symbols-0474.md#sym-473847)

<a id="sym-473905"></a>

## FWebMMediaPlayer::GetInfo

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 57 · prototype

```
FString FWebMMediaPlayer::GetInfo() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473848)

<a id="sym-473906"></a>

## FWebMMediaPlayer::GetPlayerPluginGUID

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 58 · prototype

```
FGuid FWebMMediaPlayer::GetPlayerPluginGUID() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473849)

<a id="sym-473907"></a>

## FWebMMediaPlayer::GetSamples

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 59 · prototype

```
IMediaSamples & FWebMMediaPlayer::GetSamples()
```

[Разбор связанной реализации](symbols-0474.md#sym-473850)

<a id="sym-473908"></a>

## FWebMMediaPlayer::GetStats

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 60 · prototype

```
FString FWebMMediaPlayer::GetStats() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473851)

<a id="sym-473909"></a>

## FWebMMediaPlayer::GetTracks

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 61 · prototype

```
IMediaTracks & FWebMMediaPlayer::GetTracks()
```

[Разбор связанной реализации](symbols-0474.md#sym-473852)

<a id="sym-473910"></a>

## FWebMMediaPlayer::GetUrl

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 62 · prototype

```
FString FWebMMediaPlayer::GetUrl() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473853)

<a id="sym-473911"></a>

## FWebMMediaPlayer::GetView

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 63 · prototype

```
IMediaView & FWebMMediaPlayer::GetView()
```

[Разбор связанной реализации](symbols-0474.md#sym-473854)

<a id="sym-473912"></a>

## FWebMMediaPlayer::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 64 · prototype

```
bool FWebMMediaPlayer::Open(const FString & Url,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0474.md#sym-473855)

<a id="sym-473913"></a>

## FWebMMediaPlayer::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 65 · prototype

```
bool FWebMMediaPlayer::Open(const TSharedRef<FArchive,ESPMode::ThreadSafe> & Archive,const FString & OriginalUrl,const IMediaOptions * Options)
```

[Разбор связанной реализации](symbols-0474.md#sym-473856)

<a id="sym-473914"></a>

## FWebMMediaPlayer::TickInput

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 66 · prototype

```
void FWebMMediaPlayer::TickInput(FTimespan DeltaTime,FTimespan Timecode)
```

[Разбор связанной реализации](symbols-0474.md#sym-473859)

<a id="sym-473915"></a>

## FWebMMediaPlayer::CanControl

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 70 · prototype

```
bool FWebMMediaPlayer::CanControl(EMediaControl Control) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473871)

Комментарий исходника

```
~ IMediaControls interface
```

<a id="sym-473916"></a>

## FWebMMediaPlayer::GetDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 71 · prototype

```
FTimespan FWebMMediaPlayer::GetDuration() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473872)

<a id="sym-473917"></a>

## FWebMMediaPlayer::GetRate

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 72 · prototype

```
float FWebMMediaPlayer::GetRate() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473873)

<a id="sym-473918"></a>

## FWebMMediaPlayer::GetState

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 73 · prototype

```
EMediaState FWebMMediaPlayer::GetState() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473874)

<a id="sym-473919"></a>

## FWebMMediaPlayer::GetStatus

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 74 · prototype

```
EMediaStatus FWebMMediaPlayer::GetStatus() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473875)

<a id="sym-473920"></a>

## FWebMMediaPlayer::GetSupportedRates

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 75 · prototype

```
TRangeSet<float> FWebMMediaPlayer::GetSupportedRates(EMediaRateThinning Thinning) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473876)

<a id="sym-473921"></a>

## FWebMMediaPlayer::GetTime

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 76 · prototype

```
FTimespan FWebMMediaPlayer::GetTime() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473877)

<a id="sym-473922"></a>

## FWebMMediaPlayer::IsLooping

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 77 · prototype

```
bool FWebMMediaPlayer::IsLooping() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473878)

<a id="sym-473923"></a>

## FWebMMediaPlayer::Seek

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 78 · function

```
bool FWebMMediaPlayer::Seek(const FTimespan & Time)
```

AST · строки 78–79

```
79 Вызывает check(!"You have to call the override with additional options!")
79 Возвращает false
```

<a id="sym-473924"></a>

## FWebMMediaPlayer::Seek

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 80 · prototype

```
bool FWebMMediaPlayer::Seek(const FTimespan & InNewTime,const FMediaSeekParams & InAdditionalParams)
```

[Разбор связанной реализации](symbols-0474.md#sym-473879)

<a id="sym-473925"></a>

## FWebMMediaPlayer::SetLooping

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 81 · prototype

```
bool FWebMMediaPlayer::SetLooping(bool Looping)
```

[Разбор связанной реализации](symbols-0474.md#sym-473880)

<a id="sym-473926"></a>

## FWebMMediaPlayer::SetRate

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 82 · prototype

```
bool FWebMMediaPlayer::SetRate(float Rate)
```

[Разбор связанной реализации](symbols-0474.md#sym-473881)

<a id="sym-473927"></a>

## FWebMMediaPlayer::GetPlayerFeatureFlag

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 83 · prototype

```
bool FWebMMediaPlayer::GetPlayerFeatureFlag(EFeatureFlag InFlag) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473882)

<a id="sym-473928"></a>

## FWebMMediaPlayer::FlushOnSeekStarted

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 84 · prototype

```
bool FWebMMediaPlayer::FlushOnSeekStarted() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473883)

<a id="sym-473929"></a>

## FWebMMediaPlayer::FlushOnSeekCompleted

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 85 · prototype

```
bool FWebMMediaPlayer::FlushOnSeekCompleted() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473884)

<a id="sym-473930"></a>

## FWebMMediaPlayer::GetAudioTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 89 · prototype

```
bool FWebMMediaPlayer::GetAudioTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaAudioTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473860)

Комментарий исходника

```
~ IMediaTracks interface
```

<a id="sym-473931"></a>

## FWebMMediaPlayer::GetNumTracks

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 90 · prototype

```
int32 FWebMMediaPlayer::GetNumTracks(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473861)

<a id="sym-473932"></a>

## FWebMMediaPlayer::GetNumTrackFormats

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 91 · prototype

```
int32 FWebMMediaPlayer::GetNumTrackFormats(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473862)

<a id="sym-473933"></a>

## FWebMMediaPlayer::GetSelectedTrack

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 92 · prototype

```
int32 FWebMMediaPlayer::GetSelectedTrack(EMediaTrackType TrackType) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473863)

<a id="sym-473934"></a>

## FWebMMediaPlayer::GetTrackDisplayName

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 93 · prototype

```
FText FWebMMediaPlayer::GetTrackDisplayName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473864)

<a id="sym-473935"></a>

## FWebMMediaPlayer::GetTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 94 · prototype

```
int32 FWebMMediaPlayer::GetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473865)

<a id="sym-473936"></a>

## FWebMMediaPlayer::GetTrackLanguage

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 95 · prototype

```
FString FWebMMediaPlayer::GetTrackLanguage(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473866)

<a id="sym-473937"></a>

## FWebMMediaPlayer::GetTrackName

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 96 · prototype

```
FString FWebMMediaPlayer::GetTrackName(EMediaTrackType TrackType,int32 TrackIndex) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473867)

<a id="sym-473938"></a>

## FWebMMediaPlayer::GetVideoTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 97 · prototype

```
bool FWebMMediaPlayer::GetVideoTrackFormat(int32 TrackIndex,int32 FormatIndex,FMediaVideoTrackFormat & OutFormat) const
```

[Разбор связанной реализации](symbols-0474.md#sym-473868)

<a id="sym-473939"></a>

## FWebMMediaPlayer::SelectTrack

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 98 · prototype

```
bool FWebMMediaPlayer::SelectTrack(EMediaTrackType TrackType,int32 TrackIndex)
```

[Разбор связанной реализации](symbols-0474.md#sym-473869)

<a id="sym-473940"></a>

## FWebMMediaPlayer::SetTrackFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 99 · prototype

```
bool FWebMMediaPlayer::SetTrackFormat(EMediaTrackType TrackType,int32 TrackIndex,int32 FormatIndex)
```

[Разбор связанной реализации](symbols-0474.md#sym-473870)

<a id="sym-473941"></a>

## FWebMMediaPlayer::FSeekTo::Reset

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 116 · function

```
void FWebMMediaPlayer::FSeekTo::Reset()
```

AST · строки 116–121

```
118 Записывает в TargetTime значение FTimespan::Zero()
119 Записывает в bAwaitTime значение false
120 Записывает в bGotVideoKeyframe значение false
```

<a id="sym-473942"></a>

## FWebMMediaPlayer::GetCodecFromMKVTrack

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 124 · prototype

```
ETrackCodec FWebMMediaPlayer::GetCodecFromMKVTrack(const char * InMKVCodecName)
```

[Разбор связанной реализации](symbols-0474.md#sym-473843)

<a id="sym-473943"></a>

## FWebMMediaPlayer::GetMKVCodec

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 125 · prototype

```
FString FWebMMediaPlayer::GetMKVCodec(ETrackCodec InCodec)
```

[Разбор связанной реализации](symbols-0474.md#sym-473844)

<a id="sym-473944"></a>

## FWebMMediaPlayer::TickInternal

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 126 · prototype

```
void FWebMMediaPlayer::TickInternal()
```

[Разбор связанной реализации](symbols-0474.md#sym-473857)

<a id="sym-473945"></a>

## FWebMMediaPlayer::ReturnVideoSample

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 127 · prototype

```
void FWebMMediaPlayer::ReturnVideoSample(const FWebMMediaTextureSample * InSample)
```

[Разбор связанной реализации](symbols-0474.md#sym-473894)

<a id="sym-473946"></a>

## FWebMMediaPlayer::ReturnAudioSample

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 128 · prototype

```
void FWebMMediaPlayer::ReturnAudioSample(const FWebMMediaAudioSample * InSample)
```

[Разбор связанной реализации](symbols-0474.md#sym-473895)

<a id="sym-473947"></a>

## FWebMMediaPlayer::Resume

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 129 · prototype

```
void FWebMMediaPlayer::Resume()
```

[Разбор связанной реализации](symbols-0474.md#sym-473888)

<a id="sym-473948"></a>

## FWebMMediaPlayer::Pause

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 130 · prototype

```
void FWebMMediaPlayer::Pause()
```

[Разбор связанной реализации](symbols-0474.md#sym-473889)

<a id="sym-473949"></a>

## FWebMMediaPlayer::MkvRead

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 131 · prototype

```
bool FWebMMediaPlayer::MkvRead()
```

[Разбор связанной реализации](symbols-0474.md#sym-473885)

<a id="sym-473950"></a>

## FWebMMediaPlayer::MkvSeekToNextValidBlock

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 132 · prototype

```
void FWebMMediaPlayer::MkvSeekToNextValidBlock()
```

[Разбор связанной реализации](symbols-0474.md#sym-473886)

<a id="sym-473951"></a>

## FWebMMediaPlayer::MkvSeekToTime

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaPlayer.h, строка 133 · prototype

```
void FWebMMediaPlayer::MkvSeekToTime(const FTimespan & Time)
```

[Разбор связанной реализации](symbols-0474.md#sym-473887)

<a id="sym-473952"></a>

## FWebMMediaTextureSample::FWebMMediaTextureSample

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 9 · function

```
FWebMMediaTextureSample::FWebMMediaTextureSample()
```

AST · строки 9–12

```
10 Инициализирует — : Time(FTimespan::Zero())
11 Пустое тело функции.
```

<a id="sym-473953"></a>

## FWebMMediaTextureSample::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 14 · function

```
void FWebMMediaTextureSample::Initialize(const FSourceImageDesc & InSourcePlanes,FIntPoint InDisplaySize,FMediaTimeStamp InTime,FTimespan InDuration,uint32 InDecoderIndex)
```

AST · строки 14–42

```
16 Записывает в bFormatChanged значение ImagePlanes != InSourcePlanes
17 Записывает в ImagePlanes значение InSourcePlanes
18 Если (bFormatChanged)
20   Вызывает ImagePlanes.Reset()
22 Цикл — for(int32 i=0; i<4; ++i)
24   Если (InSourcePlanes.SrcData[i])
26     Если (!ImagePlanes.Data[i])
29       Записывает в ImagePlanes.AllocatedDataSize[i] значение ImagePlanes.Stride[i] * ImagePlanes.Dimensions[i].Y
30       Записывает в ImagePlanes.Data[i] значение FMemory::Malloc(ImagePlanes.AllocatedDataSize[i])
32     Если (ImagePlanes.Data[i])
34       Вызывает FMemory::Memcpy(ImagePlanes.Data[i], InSourcePlanes.SrcData[i], ImagePlanes.AllocatedDataSize[i])
38 Записывает в Time значение InTime
39 Записывает в DisplaySize значение InDisplaySize
40 Записывает в Duration значение InDuration
41 Записывает в DecoderIndex значение InDecoderIndex
```

<a id="sym-473954"></a>

## FWebMMediaTextureSample::GetBuffer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 44 · function

```
const void * FWebMMediaTextureSample::GetBuffer()
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 44–47

```
46 Возвращает nullptr
```

<a id="sym-473955"></a>

## FWebMMediaTextureSample::GetDim

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 49 · function

```
FIntPoint FWebMMediaTextureSample::GetDim() const
```

Возвращает результат индексирования ImagePlanes.Dimensions значением 0. Проверка допустимости индекса внутри оператора [] зависит от типа ImagePlanes.Dimensions.

AST · строки 49–52

```
51 Возвращает ImagePlanes.Dimensions[0]
```

<a id="sym-473956"></a>

## FWebMMediaTextureSample::GetDuration

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 54 · function

```
FTimespan FWebMMediaTextureSample::GetDuration() const
```

AST · строки 54–57

```
56 Возвращает Duration
```

<a id="sym-473957"></a>

## FWebMMediaTextureSample::GetFormat

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 59 · function

```
EMediaTextureSampleFormat FWebMMediaTextureSample::GetFormat() const
```

AST · строки 59–62

```
61 Возвращает ImagePlanes.BytesPerPixel[0]==1 ? EMediaTextureSampleFormat::CharBGRA : EMediaTextureSampleFormat::RGBA16
```

<a id="sym-473958"></a>

## FWebMMediaTextureSample::GetOutputDim

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 64 · function

```
FIntPoint FWebMMediaTextureSample::GetOutputDim() const
```

AST · строки 64–67

```
66 Возвращает DisplaySize
```

<a id="sym-473959"></a>

## FWebMMediaTextureSample::GetStride

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 69 · function

```
uint32 FWebMMediaTextureSample::GetStride() const
```

AST · строки 69–76

```
71 Если (!Texture.IsValid())
73   Возвращает 0
75 Возвращает Texture->GetSizeX() * 4 * ImagePlanes.BytesPerPixel[0]
```

<a id="sym-473960"></a>

## FWebMMediaTextureSample::GetTexture

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 78 · function

```
FRHITexture * FWebMMediaTextureSample::GetTexture() const
```

Возвращает результат Texture.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 78–81

```
80 Возвращает Texture.GetReference()
```

<a id="sym-473961"></a>

## FWebMMediaTextureSample::GetTime

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 83 · function

```
FMediaTimeStamp FWebMMediaTextureSample::GetTime() const
```

Возвращает результат FMediaTimeStamp с аргументами Time. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 83–86

```
85 Возвращает FMediaTimeStamp(Time)
```

<a id="sym-473962"></a>

## FWebMMediaTextureSample::IsCacheable

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 88 · function

```
bool FWebMMediaTextureSample::IsCacheable() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 88–91

```
90 Возвращает true
```

<a id="sym-473963"></a>

## FWebMMediaTextureSample::IsOutputSrgb

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 93 · function

```
bool FWebMMediaTextureSample::IsOutputSrgb() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 93–96

```
95 Возвращает true
```

<a id="sym-473964"></a>

## FWebMMediaTextureSample::ShutdownPoolable

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 98 · function

```
void FWebMMediaTextureSample::ShutdownPoolable()
```

AST · строки 98–106

```
100 Вызывает ShutdownDelegate.ExecuteIfBound(this)
103 Записывает в Texture значение nullptr
105 Записывает в Time значение FMediaTimeStamp(FTimespan::Zero())
```

<a id="sym-473965"></a>

## FWebMMediaTextureSample::GetTextureRef

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 108 · function

```
TRefCountPtr<FRHITexture> FWebMMediaTextureSample::GetTextureRef() const
```

AST · строки 108–111

```
110 Возвращает Texture
```

<a id="sym-473966"></a>

## FWebMMediaTextureSample::GetMediaTextureSampleConverter

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 113 · function

```
IMediaTextureSampleConverter * FWebMMediaTextureSample::GetMediaTextureSampleConverter()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 113–116

```
115 Возвращает this
```

<a id="sym-473967"></a>

## FWebMMediaTextureSample::GetConverterInfoFlags

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 118 · function

```
uint32 FWebMMediaTextureSample::GetConverterInfoFlags() const
```

AST · строки 118–121

```
120 Возвращает IMediaTextureSampleConverter::ConverterInfoFlags_WillCreateOutputTexture
```

<a id="sym-473968"></a>

## FWebMMediaTextureSample::Convert

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMMediaTextureSample.cpp, строка 123 · function

```
bool FWebMMediaTextureSample::Convert(FRHICommandListImmediate & RHICmdList,FTextureRHIRef & InDstTexture,const FConversionHints & Hints)
```

AST · строки 123–234

```
126 Если (bFormatChanged || !ImagePlanes.SrcPlaneTexture[0].IsValid())
128   Цикл — for(int32 i=0; i<4; ++i)
130     Если (ImagePlanes.Data[i])
132       Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWebMMediaTextureSample_Cnv"), ImagePlanes.Dimensions[i].X, ImagePlanes.Dimensions[i].Y, ImagePlanes.BytesPerPixel[i] == 1 ? PF_G8 : PF_G16);
133       Записывает в ImagePlanes.SrcPlaneTexture[i] значение RHICmdList.CreateTexture(Desc)
134       Если (!ImagePlanes.SrcPlaneTexture[i].IsValid())
136         Возвращает false
139     Иначе
141       Вызывает ImagePlanes.SrcPlaneTexture[i].SafeRelease()
147 Цикл — for(int32 i=0; i<4; ++i)
149   Если (ImagePlanes.Data[i])
151     Объявляет — uint32 Stride = 0;
152     Объявляет — uint8* TextureMemory = (uint8*)RHICmdList.LockTexture2D(ImagePlanes.SrcPlaneTexture[i].GetReference(), 0, RLM_WriteOnly, Stride, false);
153     Если (TextureMemory)
155       Объявляет — const uint8* SrcData = (const uint8*)ImagePlanes.Data[i];
156       Объявляет — const uint32 SrcNB = ImagePlanes.BytesPerPixel[i] * ImagePlanes.Dimensions[i].X;
157       Объявляет — const uint32 SrcStride = ImagePlanes.Stride[i];
158       Цикл — for(int32 y=0,yMax=ImagePlanes.Dimensions[i].Y; y<yMax; ++y)
160         Вызывает FMemory::Memcpy(TextureMemory, SrcData, SrcNB)
161         Обновляет SrcData операцией += с SrcStride
162         Обновляет TextureMemory операцией += с Stride
164       Вызывает RHICmdList.UnlockTexture2D(ImagePlanes.SrcPlaneTexture[i].GetReference(), 0, false)
166     Иначе
168       Возвращает false
174 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FWebMMediaTextureSample")) .SetExtent(ImagePlanes.Dimensions[0]) .SetFormat(ImagePlanes.BytesPerPixel[0] == 1 ? PF_B8G8R8A8 : PF_A16B16G16R16) .SetFlags(ETextureCreateFlags::SRGB | ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ShaderResource) .SetInitialState(ERHIAccess::SRVMask);
180 Записывает в Texture значение RHICmdList.CreateTexture(Desc)
182 Объявляет — FRHITexture* RenderTarget = GetTexture();
183 Если (!RenderTarget)
185   Возвращает false
187 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::SRVGraphics, ERHIAccess::RTV))
188 Объявляет — FRHIRenderPassInfo RPInfo(RenderTarget, ERenderTargetActions::Load_Store);
189 Вызывает RHICmdList.BeginRenderPass(RPInfo, TEXT("ConvertYUVtoRGBA"))
192 Объявляет — auto ShaderMap = GetGlobalShaderMap(GMaxRHIFeatureLevel);
194 Объявляет — TShaderMapRef<FYUVScaledConvertPS> PixelShader(ShaderMap);
195 Объявляет — TShaderMapRef<FMediaShadersVS> VertexShader(ShaderMap);
197 Объявляет — FGraphicsPipelineStateInitializer GraphicsPSOInit;
199 Вызывает RHICmdList.ApplyCachedRenderTargets(GraphicsPSOInit)
200 Записывает в GraphicsPSOInit.BlendState значение TStaticBlendStateWriteMask<CW_RGBA, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE, CW_NONE>::GetRHI()
201 Записывает в GraphicsPSOInit.RasterizerState значение TStaticRasterizerState<>::GetRHI()
202 Записывает в GraphicsPSOInit.DepthStencilState значение TStaticDepthStencilState<false, CF_Always>::GetRHI()
203 Записывает в GraphicsPSOInit.BoundShaderState.VertexDeclarationRHI значение GMediaVertexDeclaration.VertexDeclarationRHI
204 Записывает в GraphicsPSOInit.BoundShaderState.VertexShaderRHI значение VertexShader.GetVertexShader()
205 Записывает в GraphicsPSOInit.BoundShaderState.PixelShaderRHI значение PixelShader.GetPixelShader()
206 Записывает в GraphicsPSOInit.PrimitiveType значение PT_TriangleStrip
209 Вызывает SetGraphicsPipelineState(RHICmdList, GraphicsPSOInit, 0)
211 Вызывает SetShaderParametersLegacyPS(RHICmdList, PixelShader, ImagePlanes.SrcPlaneTexture[0]->GetTexture2D(), ImagePlanes.SrcPlaneTexture[1]->GetTexture2D(), ImagePlanes.SrcPlaneTexture[2]->GetTexture2D(), ImagePlanes.Dimensions[0], ImagePlanes.VpxColorSpace == 5 ? (ImagePlanes.VpxFullRange ? MediaShaders::YuvToRgbRec2020Unscaled : MediaShaders::YuvToRgbRec2020Scaled) : ImagePlanes.VpxColorSpace == 1 ? (ImagePlanes.VpxFullRange ? MediaShaders::YuvToRgbRec601Unscaled : MediaShaders::YuvToRgbRec601Scaled) : (ImagePlanes.VpxFullRange ? MediaShaders::YuvToRgbRec709Unscaled : MediaShaders::YuvToRgbRec709Scaled), ImagePlanes.BytesPerPixel[0] == 1 ? (ImagePlanes.VpxFullRange ? MediaShaders::YUVOffsetNoScale8bits : MediaShaders::YUVOffset8bits) : (ImagePlanes.VpxFullRange ? MediaShaders::YUVOffsetNoScale10bits : MediaShaders::YUVOffset10bits), true, ImagePlanes.BytesPerPixel[0] == 1 ? 1.0f : 64.0f)
224 Вызывает RHICmdList.SetViewport(0, 0, 0.0f, ImagePlanes.Dimensions[0].X, ImagePlanes.Dimensions[0].Y, 1.0f)
225 Объявляет — FBufferRHIRef VertexBuffer = CreateTempMediaVertexBuffer(RHICmdList);
226 Вызывает RHICmdList.SetStreamSource(0, VertexBuffer, 0)
227 Вызывает RHICmdList.DrawPrimitive(0, 2, 1)
229 Вызывает RHICmdList.EndRenderPass()
230 Вызывает RHICmdList.Transition(FRHITransitionInfo(RenderTarget, ERHIAccess::RTV, ERHIAccess::SRVGraphics))
232 Записывает в InDstTexture значение MoveTemp(Texture)
233 Возвращает true
```

<a id="sym-473969"></a>

## FWebMVideoDecoder::FWebMVideoDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 13 · function

```
FWebMVideoDecoder::FWebMVideoDecoder(IWebMSamplesSink & InSamples)
```

AST · строки 13–21

```
14 Инициализирует — : VideoSamplePool(new FWebMMediaTextureSamplePool) , Samples(InSamples) , Codec(ECodec::Unknown) , CurrentSequenceIndex(0) , bTexturesCreated(false) , bIsInitialized(false)
20 Пустое тело функции.
```

<a id="sym-473970"></a>

## FWebMVideoDecoder::~FWebMVideoDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 23 · function

```
FWebMVideoDecoder::~FWebMVideoDecoder()
```

Передаёт управление Close без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 23–26

```
25 Вызывает Close()
```

<a id="sym-473971"></a>

## FWebMVideoDecoder::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 28 · function

```
bool FWebMVideoDecoder::Initialize(const char * CodecName)
```

AST · строки 28–32

```
30 Вызывает Close()
31 Возвращает InitializeInternal(FString(CodecName))
```

<a id="sym-473972"></a>

## FWebMVideoDecoder::InitializeInternal

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 34 · function

```
bool FWebMVideoDecoder::InitializeInternal(FString InCodecName)
```

AST · строки 34–59

```
36 Вызывает FlushPendingFrameInfos()
37 Объявляет — const int32 NumOfThreads = 1;
38 Записывает в CodecConfig.threads значение NumOfThreads
39 Записывает в CodecConfig.w значение 0
40 Записывает в CodecConfig.h значение 0
41 Если (InCodecName.Equals(TEXT("V_VP8")))
43   Вызывает verify(vpx_codec_dec_init(&Context, vpx_codec_vp8_dx(), &CodecConfig, /*VPX_CODEC_USE_FRAME_THREADING*/ 0) == 0)
44   Записывает в Codec значение ECodec::VP8
46 Иначе
46   Если (InCodecName.Equals(TEXT("V_VP9")))
48     Вызывает verify(vpx_codec_dec_init(&Context, vpx_codec_vp9_dx(), &CodecConfig, /*VPX_CODEC_USE_FRAME_THREADING*/ 0) == 0)
49     Записывает в Codec значение ECodec::VP9
51   Иначе
53     Вызывает UE_LOGF(LogWebMMedia, Display, "Unsupported video codec: %ls", *InCodecName)
54     Записывает в Codec значение ECodec::Unknown
55     Возвращает false
57 Записывает в bIsInitialized значение true
58 Возвращает true
```

<a id="sym-473973"></a>

## FWebMVideoDecoder::DecodeVideoFramesAsync

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 61 · function

```
void FWebMVideoDecoder::DecodeVideoFramesAsync(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & VideoFrames)
```

AST · строки 61–80

```
63 Объявляет — static bool bUseRenderThread = FPlatformMisc::UseRenderThread();
64 Если (bUseRenderThread)
66   Объявляет — FGraphEventArray Prerequisites;
67   Если (VideoDecodingTask)
69     Вызывает Prerequisites.Emplace(VideoDecodingTask)
71   Записывает в VideoDecodingTask значение FFunctionGraphTask::CreateAndDispatchWhenReady([this, VideoFrames]() { DoDecodeVideoFrames(VideoFrames); }, TStatId(), &Prerequisites, ENamedThreads::AnyThread)
76 Иначе
78   Вызывает DoDecodeVideoFrames(VideoFrames)
```

<a id="sym-473974"></a>

## FWebMVideoDecoder::DecodeVideoFramesAsync::__anon524ed3a80102

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 72 · function

```
FWebMVideoDecoder::DecodeVideoFramesAsync::__anon524ed3a80102()
```

Лямбда AST · строки 72–74

```
71 Захват лямбды — [this, VideoFrames]
73 Вызывает DoDecodeVideoFrames(VideoFrames)
```

<a id="sym-473975"></a>

## FWebMVideoDecoder::IsBusy

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 82 · function

```
bool FWebMVideoDecoder::IsBusy() const
```

AST · строки 82–85

```
84 Возвращает VideoDecodingTask && !VideoDecodingTask->IsComplete()
```

<a id="sym-473976"></a>

## FWebMVideoDecoder::DoDecodeVideoFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 87 · function

```
void FWebMVideoDecoder::DoDecodeVideoFrames(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & VideoFrames)
```

AST · строки 87–205

```
89 Объявляет — auto CreateDecoder = [&](const FString& InCodec) -> bool { if (bIsInitialized) { vpx_codec_destroy(&Context); FMemory::Memzero(Context); bIsInitialized = false; } return InitializeInternal(InCodec); };
100 Объявляет — auto PullOutput = [&]() -> bool { // Unfortunately we need to make a deep copy of the decoded image. // libvpx only guarantees the decoded image pointer to be valid until the next call // of vpx_codec_decode(). const void* ImageIter = nullptr; while(const vpx_image_t* Image = vpx_codec_get_frame(&Context, &ImageIter)) { if (Image->fmt != vpx_img_fmt::VPX_IMG_FMT_I420 && Image->fmt != vpx_img_fmt::VPX_IMG_FMT_I42016) { UE_LOGF(LogWebMMedia, Display, "Unsupported decoded frame format"); Samples.ReportVideoDecodingError(TEXT("Unsupported decoded frame format")); return false; } TSharedRef<FWebMMediaTextureSample, ESPMode::ThreadSafe> VideoSample = VideoSamplePool->AcquireShared(); FWebMMediaTextureSample::FSourceImageDesc Src; Src.VpxColorSpace = Image->cs; Src.VpxFullRange = Image->range; for(int32 k=0; k<4; ++k) { if ((Src.SrcData[k] = Image->planes[k])) { Src.Stride[k] = Image->stride[k]; Src.Dimensions[k].X = Image->d_w; Src.Dimensions[k].Y = Image->d_h; Src.BytesPerPixel[k] = (Image->bit_depth + 7) >> 3; } else { Src.Stride[k] = 0; Src.Dimensions[k].X = Src.Dimensions[k].Y = 0; Src.BytesPerPixel[k] = 0; } } Src.Dimensions[1].X = (1 + Src.Dimensions[1].X) >> 1; Src.Dimensions[1].Y = (1 + Src.Dimensions[1].Y) >> 1; Src.Dimensions[2].X = (1 + Src.Dimensions[2].X) >> 1; Src.Dimensions[2].Y = (1 + Src.Dimensions[2].Y) >> 1; FWebMFrameInfo* VideoFrame = (FWebMFrameInfo*)Image->user_priv; VideoSample->Initialize(Src, FIntPoint(Image->d_w, Image->d_h), FMediaTimeStamp(VideoFrame->Time, VideoFrame->SequenceIndex), VideoFrame->Duration, VideoFrame->DecoderIndex); PendingFrameInfos.Remove(VideoFrame); delete VideoFrame; // Add the sample to the queue. It will be converted lazily when needed. Samples.AddVideoSampleFromDecodingThread(VideoSample); } return true; };
152 Перебор — for (const TSharedPtr<FWebMFrame, ESPMode::ThreadSafe>& VideoFrame : VideoFrames)
154   Если (!bIsInitialized)
156     Если (VideoFrame->CodecName.IsEmpty())
158       Вызывает UE_LOGF(LogWebMMedia, Display, "No codec specified to initialize the codec lazily")
159       Вызывает Samples.ReportVideoDecodingError(TEXT("No codec specified to initialize the codec lazily"))
160       Завершает вызов без значения
163   Если (VideoFrame->CodecName.Len())
165     Если (!CreateDecoder(VideoFrame->CodecName))
167       Вызывает UE_LOGF(LogWebMMedia, Display, "Failed to create codec lazily")
168       Вызывает Samples.ReportVideoDecodingError(TEXT("Failed to create codec lazily"))
169       Завершает вызов без значения
174   Если (VideoFrame->SequenceIndex != CurrentSequenceIndex)
177     Если (bIsInitialized)
179       Объявляет — vpx_codec_err_t Result = vpx_codec_decode(&Context, nullptr, 0, nullptr, 0);
180       Вызывает PullOutput()
182     Если (!CreateDecoder(Codec == ECodec::VP8 ? TEXT("V_VP8"): TEXT("V_VP9")))
184       Вызывает Samples.ReportVideoDecodingError(TEXT("Failed to reset codec"))
185       Завершает вызов без значения
187     Записывает в CurrentSequenceIndex значение VideoFrame->SequenceIndex
191   Объявляет — FWebMFrameInfo* FrameInf = new FWebMFrameInfo(*VideoFrame);
192   Вызывает PendingFrameInfos.Emplace(FrameInf)
193   Если (vpx_codec_decode(&Context, VideoFrame->Data.GetData(), VideoFrame->Data.Num(), FrameInf, 0) != 0)
195     Вызывает PendingFrameInfos.Remove(FrameInf)
196     Операция — delete FrameInf
197     Объявляет — FString Msg = FString::Printf(TEXT("Error decoding video frame (%s)"), ANSI_TO_TCHAR(vpx_codec_error(&Context)));
198     Вызывает UE_LOGF(LogWebMMedia, Display, "%ls", *Msg)
199     Вызывает Samples.ReportVideoDecodingError(Msg)
200     Завершает вызов без значения
203   Вызывает PullOutput()
```

<a id="sym-473977"></a>

## FWebMVideoDecoder::DoDecodeVideoFrames::__anon524ed3a80202

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 90 · function

```
bool FWebMVideoDecoder::DoDecodeVideoFrames::__anon524ed3a80202(const FString& InCodec)
```

Лямбда AST · строки 90–98

```
89 Захват лямбды — [&]
91 Если (bIsInitialized)
93   Вызывает vpx_codec_destroy(&Context)
94   Вызывает FMemory::Memzero(Context)
95   Записывает в bIsInitialized значение false
97 Возвращает InitializeInternal(InCodec)
```

<a id="sym-473978"></a>

## FWebMVideoDecoder::DoDecodeVideoFrames::__anon524ed3a80302

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 101 · function

```
bool FWebMVideoDecoder::DoDecodeVideoFrames::__anon524ed3a80302()
```

Лямбда AST · строки 101–149

```
100 Захват лямбды — [&]
105 Объявляет — const void* ImageIter = nullptr;
106 Цикл с условием — while(const vpx_image_t* Image = vpx_codec_get_frame(&Context, &ImageIter))
108   Если (Image->fmt != vpx_img_fmt::VPX_IMG_FMT_I420 && Image->fmt != vpx_img_fmt::VPX_IMG_FMT_I42016)
110     Вызывает UE_LOGF(LogWebMMedia, Display, "Unsupported decoded frame format")
111     Вызывает Samples.ReportVideoDecodingError(TEXT("Unsupported decoded frame format"))
112     Возвращает false
115   Объявляет — TSharedRef<FWebMMediaTextureSample, ESPMode::ThreadSafe> VideoSample = VideoSamplePool->AcquireShared();
116   Объявляет — FWebMMediaTextureSample::FSourceImageDesc Src;
117   Записывает в Src.VpxColorSpace значение Image->cs
118   Записывает в Src.VpxFullRange значение Image->range
119   Цикл — for(int32 k=0; k<4; ++k)
121     Если ((Src.SrcData[k] = Image->planes[k]))
123       Записывает в Src.Stride[k] значение Image->stride[k]
124       Записывает в Src.Dimensions[k].X значение Image->d_w
125       Записывает в Src.Dimensions[k].Y значение Image->d_h
126       Записывает в Src.BytesPerPixel[k] значение (Image->bit_depth + 7) >> 3
128     Иначе
130       Записывает в Src.Stride[k] значение 0
131       Записывает в Src.Dimensions[k].X значение Src.Dimensions[k].Y = 0
132       Записывает в Src.BytesPerPixel[k] значение 0
135   Записывает в Src.Dimensions[1].X значение (1 + Src.Dimensions[1].X) >> 1
136   Записывает в Src.Dimensions[1].Y значение (1 + Src.Dimensions[1].Y) >> 1
137   Записывает в Src.Dimensions[2].X значение (1 + Src.Dimensions[2].X) >> 1
138   Записывает в Src.Dimensions[2].Y значение (1 + Src.Dimensions[2].Y) >> 1
140   Объявляет — FWebMFrameInfo* VideoFrame = (FWebMFrameInfo*)Image->user_priv;
141   Вызывает VideoSample->Initialize(Src, FIntPoint(Image->d_w, Image->d_h), FMediaTimeStamp(VideoFrame->Time, VideoFrame->SequenceIndex), VideoFrame->Duration, VideoFrame->DecoderIndex)
142   Вызывает PendingFrameInfos.Remove(VideoFrame)
143   Операция — delete VideoFrame
146   Вызывает Samples.AddVideoSampleFromDecodingThread(VideoSample)
148 Возвращает true
```

<a id="sym-473979"></a>

## FWebMVideoDecoder::FlushPendingFrameInfos

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 207 · function

```
void FWebMVideoDecoder::FlushPendingFrameInfos()
```

AST · строки 207–213

```
209 Цикл с условием — while(!PendingFrameInfos.IsEmpty())
211   Операция — delete PendingFrameInfos.Pop()
```

<a id="sym-473980"></a>

## FWebMVideoDecoder::Close

Plugins/Media/WebMMedia/Source/WebMMedia/Private/Player/WebMVideoDecoder.cpp, строка 215 · function

```
void FWebMVideoDecoder::Close()
```

AST · строки 215–239

```
217 Если (VideoDecodingTask && !VideoDecodingTask->IsComplete())
219   Вызывает FTaskGraphInterface::Get().WaitUntilTaskCompletes(VideoDecodingTask)
226 Если (IsInGameThread())
228   Вызывает FlushRenderingCommands()
231 Если (bIsInitialized)
233   Вызывает vpx_codec_destroy(&Context)
234   Записывает в bIsInitialized значение false
236 Вызывает FlushPendingFrameInfos()
238 Записывает в bTexturesCreated значение false
```

<a id="sym-473981"></a>

## FWebMContainer::FWebMContainer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 20 · function

```
FWebMContainer::FWebMContainer()
```

AST · строки 20–28

```
21 Инициализирует — : MkvFile(new FMkvFileState()) , SelectedAudioTrack(INDEX_NONE) , SelectedVideoTrack(INDEX_NONE) , bNoMoreToRead(false)
26 Записывает в MkvFile->CurrentSegment значение nullptr
27 Записывает в MkvFile->CurrentBlockEntry значение nullptr
```

<a id="sym-473982"></a>

## FWebMContainer::~FWebMContainer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 30 · function

```
FWebMContainer::~FWebMContainer()
```

AST · строки 30–32

```
31 Пустое тело функции.
```

<a id="sym-473983"></a>

## FWebMContainer::Open

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 34 · function

```
bool FWebMContainer::Open(const FString & FilePath)
```

AST · строки 34–134

```
36 Вызывает MkvReader.Reset(new FMkvFileReader())
37 Если (!MkvReader->Open(*FilePath))
39   Вызывает UE_LOGF(LogWebMMedia, Error, "Failed opening video file: %ls", *FilePath)
40   Возвращает false
43 Объявляет — int64 FilePosition = 0;
44 Если (mkvparser::EBMLHeader().Parse(MkvReader.Get(), FilePosition) != 0)
46   Вызывает UE_LOGF(LogWebMMedia, Error, "Failed parsing MKV header")
47   Возвращает false
50 Объявляет — mkvparser::Segment* Segment;
51 Если (mkvparser::Segment::CreateInstance(MkvReader.Get(), FilePosition, Segment) != 0)
53   Вызывает UE_LOGF(LogWebMMedia, Error, "Failed parsing MKV")
54   Возвращает false
57 Вызывает MkvFile->CurrentSegment.Reset(Segment)
59 Если (MkvFile->CurrentSegment->Load() < 0)
61   Вызывает UE_LOGF(LogWebMMedia, Error, "Failed loading MKV header")
62   Возвращает false
67 Объявляет — const mkvparser::Tracks* Tracks = MkvFile->CurrentSegment->GetTracks();
68 Объявляет — int32 NumOfTracks = Tracks->GetTracksCount();
70 Если (NumOfTracks == 0)
72   Вызывает UE_LOGF(LogWebMMedia, Warning, "File doesn't have any tracks")
73   Возвращает false
76 Цикл — for (int32 i = 0; i < NumOfTracks; ++i)
78   Объявляет — const mkvparser::Track* Track = Tracks->GetTrackByIndex(i);
79   Вызывает check(Track)
81   Если (Track->GetType() == mkvparser::Track::kVideo)
83     Если (FCStringAnsi::Strcmp(Track->GetCodecId(), "V_VP9") == 0 || FCStringAnsi::Strcmp(Track->GetCodecId(), "V_VP8") == 0)
85       Вызывает MkvFile->VideoTracks.Add(static_cast<const mkvparser::VideoTrack*>(Track))
88       Если (SelectedVideoTrack == INDEX_NONE)
90         Записывает в SelectedVideoTrack значение MkvFile->VideoTracks.Num() - 1
94     Иначе
96       Вызывает UE_LOGF(LogWebMMedia, Warning, "File contains unsupported video track %d: %ls", i, UTF8_TO_TCHAR(Track->GetCodecId()))
97       Переходит к следующей итерации — continue;
100   Иначе
100     Если (Track->GetType() == mkvparser::Track::kAudio)
102       Если (FCStringAnsi::Strcmp(Track->GetCodecId(), "A_OPUS") == 0 || FCStringAnsi::Strcmp(Track->GetCodecId(), "A_VORBIS") == 0)
104         Вызывает MkvFile->AudioTracks.Add(static_cast<const mkvparser::AudioTrack*>(Track))
107         Если (SelectedAudioTrack == INDEX_NONE)
109           Записывает в SelectedAudioTrack значение MkvFile->AudioTracks.Num() - 1
112       Иначе
114         Вызывает UE_LOGF(LogWebMMedia, Warning, "File contains unsupported audio track %d: %ls", i, UTF8_TO_TCHAR(Track->GetCodecId()))
115         Переходит к следующей итерации — continue;
118     Иначе
120       Вызывает UE_LOGF(LogWebMMedia, Warning, "File contains unsupported track %d: %ls", i, UTF8_TO_TCHAR(Track->GetCodecId()))
121       Переходит к следующей итерации — continue;
125 Если (MkvFile->VideoTracks.Num() == 0 || MkvFile->AudioTracks.Num() == 0)
127   Вызывает UE_LOGF(LogWebMMedia, Warning, "File doesn't have video or audio. Right now only files with both are supported")
128   Возвращает false
131 Записывает в CurrentTime значение 0
133 Возвращает true
```

<a id="sym-473984"></a>

## FWebMContainer::ReadFrames

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 136 · function

```
void FWebMContainer::ReadFrames(FTimespan ReadBufferLength,TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & AudioFrames,TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & VideoFrames)
```

AST · строки 136–179

```
138 Если (bNoMoreToRead)
140   Завершает вызов без значения
143 Объявляет — FTimespan UpToReadTime = CurrentTime + ReadBufferLength;
145 Цикл с условием — while (CurrentTime < UpToReadTime)
147   Вызывает SeekToNextValidBlock()
149   Если (bNoMoreToRead)
151     Выходит из ближайшего цикла или switch — break;
154   Записывает в CurrentTime значение FTimespan::FromMicroseconds(MkvFile->CurrentBlockEntry->GetBlock()->GetTime(MkvFile->CurrentCluster) / 1000.0)
156   Цикл — for (int32 i = 0; i < MkvFile->CurrentBlockEntry->GetBlock()->GetFrameCount(); ++i)
158     Объявляет — const mkvparser::Block::Frame& MkvFrame = MkvFile->CurrentBlockEntry->GetBlock()->GetFrame(i);
160     Объявляет — TSharedPtr<FWebMFrame, ESPMode::ThreadSafe> Frame = MakeShared<FWebMFrame>();
161     Записывает в Frame->Time значение CurrentTime
162     Записывает в Frame->Duration значение FMkvFileReader::GetVideoFrameDuration(*MkvFile->VideoTracks[SelectedVideoTrack])
163     Вызывает Frame->Data.SetNumUninitialized(MkvFrame.len)
164     Вызывает MkvFrame.Read(MkvReader.Get(), Frame->Data.GetData())
166     Объявляет — int32 TrackNumber = MkvFile->CurrentBlockEntry->GetBlock()->GetTrackNumber();
168     Если (SelectedVideoTrack != INDEX_NONE && MkvFile->VideoTracks[SelectedVideoTrack]->GetNumber() == TrackNumber)
170       Вызывает VideoFrames.Add(Frame)
171       Обновляет CurrentTime операцией += с FTimespan::FromSeconds(1.0 / MkvFile->VideoTracks[SelectedVideoTrack]->GetFrameRate())
173     Иначе
173       Если (SelectedAudioTrack != INDEX_NONE && MkvFile->AudioTracks[SelectedAudioTrack]->GetNumber() == TrackNumber)
175         Вызывает AudioFrames.Add(Frame)
```

<a id="sym-473985"></a>

## FWebMContainer::GetCurrentAudioTrackInfo

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 181 · function

```
FWebMAudioTrackInfo FWebMContainer::GetCurrentAudioTrackInfo() const
```

AST · строки 181–199

```
183 Объявляет — FWebMAudioTrackInfo Info;
184 Если (SelectedAudioTrack == INDEX_NONE)
186   Записывает в Info.bIsValid значение false
187   Возвращает Info
190 Объявляет — const mkvparser::AudioTrack* AudioTrack = MkvFile->AudioTracks[SelectedAudioTrack];
192 Записывает в Info.bIsValid значение true
193 Записывает в Info.CodecName значение AudioTrack->GetCodecId()
194 Записывает в Info.CodecPrivateData значение AudioTrack->GetCodecPrivate(Info.CodecPrivateDataSize)
195 Записывает в Info.SampleRate значение AudioTrack->GetSamplingRate()
196 Записывает в Info.NumOfChannels значение AudioTrack->GetChannels()
198 Возвращает Info
```

<a id="sym-473986"></a>

## FWebMContainer::GetCurrentVideoTrackInfo

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 201 · function

```
FWebMVideoTrackInfo FWebMContainer::GetCurrentVideoTrackInfo() const
```

AST · строки 201–216

```
203 Объявляет — FWebMVideoTrackInfo Info;
204 Если (SelectedVideoTrack == INDEX_NONE)
206   Записывает в Info.bIsValid значение false
207   Возвращает Info
210 Объявляет — const mkvparser::VideoTrack* VideoTrack = MkvFile->VideoTracks[SelectedVideoTrack];
212 Записывает в Info.bIsValid значение true
213 Записывает в Info.CodecName значение VideoTrack->GetCodecId()
215 Возвращает Info
```

<a id="sym-473987"></a>

## FWebMContainer::SeekToNextValidBlock

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMContainer.cpp, строка 218 · function

```
void FWebMContainer::SeekToNextValidBlock()
```

AST · строки 218–267

```
220 Цикл — for (;;)
222   Если (!MkvFile->CurrentCluster)
224     Записывает в MkvFile->CurrentCluster значение MkvFile->CurrentSegment->GetFirst()
225     Записывает в MkvFile->CurrentBlockEntry значение nullptr
226     Вызывает check(MkvFile->CurrentCluster)
229   Если (!MkvFile->CurrentBlockEntry || MkvFile->CurrentBlockEntry->EOS())
231     Если (MkvFile->CurrentCluster->GetFirst(MkvFile->CurrentBlockEntry) != 0)
233       Вызывает UE_LOGF(LogWebMMedia, Warning, "Something went wrong while seeking")
234       Записывает в bNoMoreToRead значение true
235       Завершает вызов без значения
238   Иначе
240     Если (MkvFile->CurrentCluster->GetNext(MkvFile->CurrentBlockEntry, MkvFile->CurrentBlockEntry) != 0)
242       Вызывает UE_LOGF(LogWebMMedia, Warning, "Something went wrong while seeking")
243       Записывает в bNoMoreToRead значение true
244       Завершает вызов без значения
248   Если (!MkvFile->CurrentBlockEntry || MkvFile->CurrentBlockEntry->EOS())
250     Записывает в MkvFile->CurrentBlockEntry значение nullptr
251     Записывает в MkvFile->CurrentCluster значение MkvFile->CurrentSegment->GetNext(MkvFile->CurrentCluster)
252     Вызывает check(MkvFile->CurrentCluster)
254     Если (MkvFile->CurrentCluster->EOS())
256       Записывает в bNoMoreToRead значение true
257       Завершает вызов без значения
259     Иначе
261       Переходит к следующей итерации — continue;
265   Завершает вызов без значения
```

<a id="sym-473988"></a>

## DEFINE_LOG_CATEGORY

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMMediaModule.cpp, строка 13 · prototype

```
DEFINE_LOG_CATEGORY(LogWebMMedia)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-473989"></a>

## FWebMMediaModule::CreatePlayer

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMMediaModule.cpp, строка 25 · function

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> FWebMMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

AST · строки 25–32

```
27 Ветка препроцессора — #if WITH_WEBM_LIBS
28   Возвращает MakeShared<FWebMMediaPlayer, ESPMode::ThreadSafe>(EventSink)
29   Ветка препроцессора — #else
30     Возвращает nullptr
```

<a id="sym-473990"></a>

## FWebMMediaModule::StartupModule

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMMediaModule.cpp, строка 38 · function

```
void FWebMMediaModule::StartupModule()
```

AST · строки 38–38

```
38 Пустое тело функции.
```

<a id="sym-473991"></a>

## FWebMMediaModule::ShutdownModule

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMMediaModule.cpp, строка 39 · function

```
void FWebMMediaModule::ShutdownModule()
```

AST · строки 39–39

```
39 Пустое тело функции.
```

<a id="sym-473992"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Plugins/Media/WebMMedia/Source/WebMMedia/Private/WebMMediaPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogWebMMedia,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Log category for the WebMMedia module.
```

<a id="sym-473993"></a>

## IWebMMediaModule::CreatePlayer

Plugins/Media/WebMMedia/Source/WebMMedia/Public/IWebMMediaModule.h, строка 25 · prototype

```
TSharedPtr<IMediaPlayer,ESPMode::ThreadSafe> IWebMMediaModule::CreatePlayer(IMediaEventSink & EventSink)
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-473994"></a>

## IWebMMediaModule::~IWebMMediaModule

Plugins/Media/WebMMedia/Source/WebMMedia/Public/IWebMMediaModule.h, строка 30 · function

```
IWebMMediaModule::~IWebMMediaModule()
```

AST · строки 30–30

```
30 Пустое тело функции.
```

<a id="sym-473995"></a>

## FWebMAudioDecoder::FWebMAudioDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 20 · prototype

```
UE_API FWebMAudioDecoder::FWebMAudioDecoder(IWebMSamplesSink & InSamples)
```

[Разбор связанной реализации](symbols-0474.md#sym-473829)

<a id="sym-473996"></a>

## FWebMAudioDecoder::~FWebMAudioDecoder

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 21 · prototype

```
UE_API FWebMAudioDecoder::~FWebMAudioDecoder()
```

[Разбор связанной реализации](symbols-0474.md#sym-473830)

<a id="sym-473997"></a>

## FWebMAudioDecoder::Initialize

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 24 · prototype

```
UE_API bool FWebMAudioDecoder::Initialize(const char * InCodec,int32 InSampleRate,int32 InChannels,const uint8 * CodecPrivateData,size_t CodecPrivateDataSize)
```

[Разбор связанной реализации](symbols-0474.md#sym-473831)

<a id="sym-473998"></a>

## FWebMAudioDecoder::DecodeAudioFramesAsync

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 25 · prototype

```
UE_API void FWebMAudioDecoder::DecodeAudioFramesAsync(const TArray<TSharedPtr<FWebMFrame,ESPMode::ThreadSafe>> & AudioFrames)
```

[Разбор связанной реализации](symbols-0474.md#sym-473835)

<a id="sym-473999"></a>

## FWebMAudioDecoder::IsBusy

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 26 · prototype

```
UE_API bool FWebMAudioDecoder::IsBusy() const
```

[Разбор связанной реализации](symbols-0474.md#sym-473837)

<a id="sym-474000"></a>

## FWebMAudioDecoder::InitializeInternal

Plugins/Media/WebMMedia/Source/WebMMedia/Public/WebMAudioDecoder.h, строка 50 · prototype

```
bool FWebMAudioDecoder::InitializeInternal(FString InCodec,int32 InSampleRate,int32 InChannels,TConstArrayView<uint8> InCodecPrivate)
```

[Разбор связанной реализации](symbols-0474.md#sym-473832)

