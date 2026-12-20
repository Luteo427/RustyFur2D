# Записи 1508001–1509000

[По модулям](README.md) · [Предыдущий том](symbols-1508.md) · [Следующий том](symbols-1510.md)

<a id="sym-1508001"></a>

## FOpenGLES::BindSampler

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 427 · function

```
void FOpenGLES::BindSampler(GLuint Unit,GLuint Sampler)
```

Передаёт управление glBindSampler с аргументами Unit, Sampler. Сам вызов записан как отдельная инструкция.

AST · строки 427–430

```
429 Вызывает glBindSampler(Unit, Sampler)
```

<a id="sym-1508002"></a>

## FOpenGLES::MemoryBarrier

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 432 · function

```
void FOpenGLES::MemoryBarrier(GLbitfield Barriers)
```

Передаёт управление glMemoryBarrier с аргументами Barriers. Сам вызов записан как отдельная инструкция.

AST · строки 432–435

```
434 Вызывает glMemoryBarrier(Barriers)
```

<a id="sym-1508003"></a>

## FOpenGLES::DispatchCompute

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 437 · function

```
void FOpenGLES::DispatchCompute(GLuint NumGroupsX,GLuint NumGroupsY,GLuint NumGroupsZ)
```

Передаёт управление glDispatchCompute с аргументами NumGroupsX, NumGroupsY, NumGroupsZ. Сам вызов записан как отдельная инструкция.

AST · строки 437–440

```
439 Вызывает glDispatchCompute(NumGroupsX, NumGroupsY, NumGroupsZ)
```

<a id="sym-1508004"></a>

## FOpenGLES::DispatchComputeIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 442 · function

```
void FOpenGLES::DispatchComputeIndirect(GLintptr Offset)
```

Передаёт управление glDispatchComputeIndirect с аргументами Offset. Сам вызов записан как отдельная инструкция.

AST · строки 442–445

```
444 Вызывает glDispatchComputeIndirect(Offset)
```

<a id="sym-1508005"></a>

## FOpenGLES::BindImageTexture

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 447 · function

```
void FOpenGLES::BindImageTexture(GLuint Unit,GLuint Texture,GLint Level,GLboolean Layered,GLint Layer,GLenum Access,GLenum Format)
```

Передаёт управление glBindImageTexture с аргументами Unit, Texture, Level, Layered, Layer, Access, Format. Сам вызов записан как отдельная инструкция.

AST · строки 447–450

```
449 Вызывает glBindImageTexture(Unit, Texture, Level, Layered, Layer, Access, Format)
```

<a id="sym-1508006"></a>

## FOpenGLES::DepthRange

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 452 · function

```
void FOpenGLES::DepthRange(GLdouble Near,GLdouble Far)
```

Передаёт управление glDepthRangef с аргументами Near, Far. Сам вызов записан как отдельная инструкция.

AST · строки 452–455

```
454 Вызывает glDepthRangef(Near, Far)
```

<a id="sym-1508007"></a>

## FOpenGLES::VertexAttribPointer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 457 · function

```
void FOpenGLES::VertexAttribPointer(GLuint Index,GLint Size,GLenum Type,GLboolean Normalized,GLsizei Stride,const GLvoid * Pointer)
```

AST · строки 457–461

```
459 Записывает в Size значение (Size == GL_BGRA) ? 4 : Size
460 Вызывает glVertexAttribPointer(Index, Size, Type, Normalized, Stride, Pointer)
```

<a id="sym-1508008"></a>

## FOpenGLES::ClearDepth

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 463 · function

```
void FOpenGLES::ClearDepth(GLdouble Depth)
```

Передаёт управление glClearDepthf с аргументами Depth. Сам вызов записан как отдельная инструкция.

AST · строки 463–466

```
465 Вызывает glClearDepthf(Depth)
```

<a id="sym-1508009"></a>

## FOpenGLES::GenerateMipmap

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 468 · function

```
void FOpenGLES::GenerateMipmap(GLenum Target)
```

Передаёт управление glGenerateMipmap с аргументами  Target. Сам вызов записан как отдельная инструкция.

AST · строки 468–471

```
470 Вызывает glGenerateMipmap( Target)
```

<a id="sym-1508010"></a>

## FOpenGLES::GetMajorVersion

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 473 · function

```
GLuint FOpenGLES::GetMajorVersion()
```

AST · строки 473–476

```
475 Возвращает 3
```

<a id="sym-1508011"></a>

## FOpenGLES::GetMinorVersion

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 478 · function

```
GLuint FOpenGLES::GetMinorVersion()
```

AST · строки 478–481

```
480 Возвращает 1
```

<a id="sym-1508012"></a>

## FOpenGLES::GetShaderPlatform

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 483 · function

```
EShaderPlatform FOpenGLES::GetShaderPlatform()
```

AST · строки 483–486

```
485 Возвращает SP_OPENGL_ES3_1_ANDROID
```

<a id="sym-1508013"></a>

## FOpenGLES::GetFeatureLevel

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 488 · function

```
ERHIFeatureLevel::Type FOpenGLES::GetFeatureLevel()
```

Границы Ctags · строки 488–491

```
490 Возвращает ERHIFeatureLevel::ES3_1
```

<a id="sym-1508014"></a>

## FOpenGLES::GetAdapterName

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 493 · function

```
FString FOpenGLES::GetAdapterName()
```

AST · строки 493–496

```
495 Возвращает (TCHAR*)ANSI_TO_TCHAR((const ANSICHAR*)glGetString(GL_RENDERER))
```

<a id="sym-1508015"></a>

## FOpenGLES::TexParameter

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 498 · function

```
void FOpenGLES::TexParameter(GLenum Target,GLenum Parameter,GLint Value)
```

Передаёт управление glTexParameteri с аргументами Target, Parameter, Value. Сам вызов записан как отдельная инструкция.

AST · строки 498–501

```
500 Вызывает glTexParameteri(Target, Parameter, Value)
```

<a id="sym-1508016"></a>

## FOpenGLES::FramebufferTexture

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 503 · function

```
void FOpenGLES::FramebufferTexture(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level)
```

Передаёт управление glFramebufferTexture с аргументами Target, Attachment, Texture, Level. Сам вызов записан как отдельная инструкция.

AST · строки 503–507

```
506 Вызывает glFramebufferTexture(Target, Attachment, Texture, Level)
```

<a id="sym-1508017"></a>

## FOpenGLES::FramebufferTexture3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 509 · function

```
void FOpenGLES::FramebufferTexture3D(GLenum Target,GLenum Attachment,GLenum TexTarget,GLuint Texture,GLint Level,GLint ZOffset)
```

Передаёт управление glFramebufferTextureLayer с аргументами Target, Attachment, Texture, Level, ZOffset. Сам вызов записан как отдельная инструкция.

AST · строки 509–513

```
512 Вызывает glFramebufferTextureLayer(Target, Attachment, Texture, Level, ZOffset)
```

<a id="sym-1508018"></a>

## FOpenGLES::FramebufferTextureLayer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 515 · function

```
void FOpenGLES::FramebufferTextureLayer(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level,GLint Layer)
```

Передаёт управление glFramebufferTextureLayer с аргументами Target, Attachment, Texture, Level, Layer. Сам вызов записан как отдельная инструкция.

AST · строки 515–518

```
517 Вызывает glFramebufferTextureLayer(Target, Attachment, Texture, Level, Layer)
```

<a id="sym-1508019"></a>

## FOpenGLES::FramebufferTexture2D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 520 · function

```
void FOpenGLES::FramebufferTexture2D(GLenum Target,GLenum Attachment,GLenum TexTarget,GLuint Texture,GLint Level)
```

AST · строки 520–530

```
522 Вызывает check(Attachment == GL_COLOR_ATTACHMENT0 || Attachment == GL_DEPTH_ATTACHMENT || Attachment == GL_STENCIL_ATTACHMENT || Attachment == GL_DEPTH_STENCIL_ATTACHMENT || (Attachment >= GL_COLOR_ATTACHMENT0 && Attachment <= GL_COLOR_ATTACHMENT7))
528 Вызывает glFramebufferTexture2D(Target, Attachment, TexTarget, Texture, Level)
529 Вызывает VERIFY_GL(FramebufferTexture_2D)
```

<a id="sym-1508020"></a>

## FOpenGLES::FramebufferTexture2DMultisample

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 532 · function

```
void FOpenGLES::FramebufferTexture2DMultisample(GLenum Target,GLenum Attachment,GLenum TexTarget,GLuint Texture,GLint Level,GLint NumSamples)
```

AST · строки 532–536

```
534 Вызывает check(glFramebufferTexture2DMultisampleEXT != nullptr)
535 Вызывает glFramebufferTexture2DMultisampleEXT(Target, Attachment, TexTarget, Texture, Level, NumSamples)
```

<a id="sym-1508021"></a>

## FOpenGLES::FramebufferTextureMultiviewOVR

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 538 · function

```
void FOpenGLES::FramebufferTextureMultiviewOVR(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level,GLint BaseViewIndex,GLsizei NumViews)
```

AST · строки 538–542

```
540 Вызывает check(glFramebufferTextureMultiviewOVR)
541 Вызывает glFramebufferTextureMultiviewOVR(Target, Attachment, Texture, Level, BaseViewIndex, NumViews)
```

<a id="sym-1508022"></a>

## FOpenGLES::FramebufferTextureMultisampleMultiviewOVR

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 544 · function

```
void FOpenGLES::FramebufferTextureMultisampleMultiviewOVR(GLenum Target,GLenum Attachment,GLuint Texture,GLint Level,GLsizei NumSamples,GLint BaseViewIndex,GLsizei NumViews)
```

AST · строки 544–548

```
546 Вызывает check(glFramebufferTextureMultisampleMultiviewOVR)
547 Вызывает glFramebufferTextureMultisampleMultiviewOVR(Target, Attachment, Texture, Level, NumSamples, BaseViewIndex, NumViews)
```

<a id="sym-1508023"></a>

## FOpenGLES::BlitFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 550 · function

```
void FOpenGLES::BlitFramebuffer(GLint SrcX0,GLint SrcY0,GLint SrcX1,GLint SrcY1,GLint DstX0,GLint DstY0,GLint DstX1,GLint DstY1,GLbitfield Mask,GLenum Filter)
```

Передаёт управление glBlitFramebuffer с аргументами SrcX0, SrcY0, SrcX1, SrcY1, DstX0, DstY0, DstX1, DstY1, Mask, Filter. Сам вызов записан как отдельная инструкция.

AST · строки 550–553

```
552 Вызывает glBlitFramebuffer(SrcX0, SrcY0, SrcX1, SrcY1, DstX0, DstY0, DstX1, DstY1, Mask, Filter)
```

<a id="sym-1508024"></a>

## FOpenGLES::TexStorage2D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 555 · function

```
bool FOpenGLES::TexStorage2D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLenum Format,GLenum Type,ETextureCreateFlags Flags)
```

AST · строки 555–560

```
557 Вызывает glTexStorage2D(Target, Levels, InternalFormat, Width, Height)
558 Вызывает VERIFY_GL(glTexStorage2D)
559 Возвращает true
```

<a id="sym-1508025"></a>

## FOpenGLES::DrawArraysInstanced

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 562 · function

```
void FOpenGLES::DrawArraysInstanced(GLenum Mode,GLint First,GLsizei Count,GLsizei InstanceCount)
```

Передаёт управление glDrawArraysInstanced с аргументами Mode, First, Count, InstanceCount. Сам вызов записан как отдельная инструкция.

AST · строки 562–565

```
564 Вызывает glDrawArraysInstanced(Mode, First, Count, InstanceCount)
```

<a id="sym-1508026"></a>

## FOpenGLES::DrawElementsInstanced

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 567 · function

```
void FOpenGLES::DrawElementsInstanced(GLenum Mode,GLsizei Count,GLenum Type,const GLvoid * Indices,GLsizei InstanceCount)
```

Передаёт управление glDrawElementsInstanced с аргументами Mode, Count, Type, Indices, InstanceCount. Сам вызов записан как отдельная инструкция.

AST · строки 567–570

```
569 Вызывает glDrawElementsInstanced(Mode, Count, Type, Indices, InstanceCount)
```

<a id="sym-1508027"></a>

## FOpenGLES::CopyBufferSubData

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 572 · function

```
void FOpenGLES::CopyBufferSubData(GLenum ReadTarget,GLenum WriteTarget,GLintptr ReadOffset,GLintptr WriteOffset,GLsizeiptr Size)
```

Передаёт управление glCopyBufferSubData с аргументами ReadTarget, WriteTarget, ReadOffset, WriteOffset, Size. Сам вызов записан как отдельная инструкция.

AST · строки 572–575

```
574 Вызывает glCopyBufferSubData(ReadTarget, WriteTarget, ReadOffset, WriteOffset, Size)
```

<a id="sym-1508028"></a>

## FOpenGLES::DrawArraysIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 577 · function

```
void FOpenGLES::DrawArraysIndirect(GLenum Mode,const void * Offset)
```

Передаёт управление glDrawArraysIndirect с аргументами Mode, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 577–580

```
579 Вызывает glDrawArraysIndirect(Mode, Offset)
```

<a id="sym-1508029"></a>

## FOpenGLES::DrawElementsIndirect

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 582 · function

```
void FOpenGLES::DrawElementsIndirect(GLenum Mode,GLenum Type,const void * Offset)
```

Передаёт управление glDrawElementsIndirect с аргументами Mode, Type, Offset. Сам вызов записан как отдельная инструкция.

AST · строки 582–585

```
584 Вызывает glDrawElementsIndirect(Mode, Type, Offset)
```

<a id="sym-1508030"></a>

## FOpenGLES::VertexAttribDivisor

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 587 · function

```
void FOpenGLES::VertexAttribDivisor(GLuint Index,GLuint Divisor)
```

Передаёт управление glVertexAttribDivisor с аргументами Index, Divisor. Сам вызов записан как отдельная инструкция.

AST · строки 587–590

```
589 Вызывает glVertexAttribDivisor(Index, Divisor)
```

<a id="sym-1508031"></a>

## FOpenGLES::TexStorage3D

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 592 · function

```
void FOpenGLES::TexStorage3D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLenum Type)
```

Передаёт управление glTexStorage3D с аргументами Target, Levels, InternalFormat, Width, Height, Depth. Сам вызов записан как отдельная инструкция.

AST · строки 592–595

```
594 Вызывает glTexStorage3D(Target, Levels, InternalFormat, Width, Height, Depth)
```

<a id="sym-1508032"></a>

## FOpenGLES::CreateDevice

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 597 · function

```
FPlatformOpenGLDevice * FOpenGLES::CreateDevice()
```

Передаёт управление glInvalidateFramebuffer с аргументами Target, NumAttachments, Attachments. Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 597–603

```
602 Вызывает glInvalidateFramebuffer(Target, NumAttachments, Attachments)
```

<a id="sym-1508033"></a>

## FOpenGLES::GenBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 605 · function

```
void FOpenGLES::GenBuffers(GLsizei n,GLuint * buffers)
```

Передаёт управление glGenBuffers с аргументами n, buffers. Сам вызов записан как отдельная инструкция.

AST · строки 605–608

```
607 Вызывает glGenBuffers(n, buffers)
```

<a id="sym-1508034"></a>

## FOpenGLES::GenTextures

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 610 · function

```
void FOpenGLES::GenTextures(GLsizei n,GLuint * textures)
```

Передаёт управление glGenTextures с аргументами n, textures. Сам вызов записан как отдельная инструкция.

AST · строки 610–613

```
612 Вызывает glGenTextures(n, textures)
```

<a id="sym-1508035"></a>

## FOpenGLES::TimerQueryDisjoint

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 615 · function

```
bool FOpenGLES::TimerQueryDisjoint()
```

AST · строки 615–627

```
617 Объявляет — bool Disjoint = false;
619 Если (bTimerQueryCanBeDisjoint)
621   Объявляет — GLint WasDisjoint = 0;
622   Вызывает glGetIntegerv(GL_GPU_DISJOINT_EXT, &WasDisjoint)
623   Записывает в Disjoint значение (WasDisjoint != 0)
626 Возвращает Disjoint
```

<a id="sym-1508036"></a>

## FOpenGLES::BindVertexBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 629 · function

```
void FOpenGLES::BindVertexBuffer(GLuint BindingIndex,GLuint Buffer,GLintptr Offset,GLsizei Stride)
```

Передаёт управление glBindVertexBuffer с аргументами BindingIndex, Buffer, Offset, Stride. Сам вызов записан как отдельная инструкция.

AST · строки 629–632

```
631 Вызывает glBindVertexBuffer(BindingIndex, Buffer, Offset, Stride)
```

<a id="sym-1508037"></a>

## FOpenGLES::VertexAttribFormat

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 633 · function

```
void FOpenGLES::VertexAttribFormat(GLuint AttribIndex,GLint Size,GLenum Type,GLboolean Normalized,GLuint RelativeOffset)
```

Передаёт управление glVertexAttribFormat с аргументами AttribIndex, Size, Type, Normalized, RelativeOffset. Сам вызов записан как отдельная инструкция.

AST · строки 633–636

```
635 Вызывает glVertexAttribFormat(AttribIndex, Size, Type, Normalized, RelativeOffset)
```

<a id="sym-1508038"></a>

## FOpenGLES::VertexAttribIFormat

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 637 · function

```
void FOpenGLES::VertexAttribIFormat(GLuint AttribIndex,GLint Size,GLenum Type,GLuint RelativeOffset)
```

Передаёт управление glVertexAttribIFormat с аргументами AttribIndex, Size, Type, RelativeOffset. Сам вызов записан как отдельная инструкция.

AST · строки 637–640

```
639 Вызывает glVertexAttribIFormat(AttribIndex, Size, Type, RelativeOffset)
```

<a id="sym-1508039"></a>

## FOpenGLES::VertexAttribBinding

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 641 · function

```
void FOpenGLES::VertexAttribBinding(GLuint AttribIndex,GLuint BindingIndex)
```

Передаёт управление glVertexAttribBinding с аргументами AttribIndex, BindingIndex. Сам вызов записан как отдельная инструкция.

AST · строки 641–644

```
643 Вызывает glVertexAttribBinding(AttribIndex, BindingIndex)
```

<a id="sym-1508040"></a>

## FOpenGLES::VertexBindingDivisor

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 645 · function

```
void FOpenGLES::VertexBindingDivisor(GLuint BindingIndex,GLuint Divisor)
```

Передаёт управление glVertexBindingDivisor с аргументами BindingIndex, Divisor. Сам вызов записан как отдельная инструкция.

AST · строки 645–648

```
647 Вызывает glVertexBindingDivisor(BindingIndex, Divisor)
```

<a id="sym-1508041"></a>

## FOpenGLES::BufferStorage

Source/Runtime/OpenGLDrv/Private/OpenGLES.h, строка 650 · function

```
void FOpenGLES::BufferStorage(GLenum Target,GLsizeiptr Size,const void * Data,GLbitfield Flags)
```

Передаёт управление glBufferStorageEXT с аргументами Target, Size, Data, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 650–653

```
652 Вызывает glBufferStorageEXT(Target, Size, Data, Flags)
```

<a id="sym-1508042"></a>

## UE::OpenGL::CanMemoryMapGLProgramCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 97 · function

```
bool UE::OpenGL::CanMemoryMapGLProgramCache()
```

AST · строки 97–100

```
99 Возвращает FPlatformProperties::SupportsMemoryMappedFiles() && GMemoryMapGLProgramCache
```

<a id="sym-1508043"></a>

## UE::OpenGL::OnGLProgramLoadedFromBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 102 · prototype

```
void UE::OpenGL::OnGLProgramLoadedFromBinaryCache(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinaryData)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508535)

<a id="sym-1508044"></a>

## UE::OpenGL::AreBinaryProgramsCompressed

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 104 · function

```
bool UE::OpenGL::AreBinaryProgramsCompressed()
```

AST · строки 104–108

```
106 Объявляет — static const auto StoreCompressedBinariesCVar = IConsoleManager::Get().FindConsoleVariable(TEXT("r.OpenGL.StoreCompressedProgramBinaries"));
107 Возвращает StoreCompressedBinariesCVar->GetInt() != 0
```

<a id="sym-1508045"></a>

## UE::OpenGL::FBinaryCacheFileHeader::GetCapabilitiesCRC

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 120 · function

```
uint32 UE::OpenGL::FBinaryCacheFileHeader::GetCapabilitiesCRC()
```

AST · строки 120–126

```
122 Объявляет — FOpenGLShaderDeviceCapabilities Capabilities;
123 Вызывает GetCurrentOpenGLShaderDeviceCapabilities(Capabilities)
124 Объявляет — uint32 crc = FCrc::MemCrc32(&Capabilities, sizeof(Capabilities));
125 Возвращает crc
```

<a id="sym-1508046"></a>

## UE::OpenGL::FBinaryCacheFileHeader::CreateHeader

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 128 · function

```
FBinaryCacheFileHeader UE::OpenGL::FBinaryCacheFileHeader::CreateHeader(const FGuid & BinaryCacheGuidIn,uint32 NumPrograms,uint32 ValidSize)
```

AST · строки 128–138

```
130 Объявляет — FBinaryCacheFileHeader NewHeader;
131 Записывает в NewHeader.Version значение GBinaryProgramFileVersion
132 Записывает в NewHeader.CapabilitiesCRC значение GetCapabilitiesCRC()
133 Записывает в NewHeader.BinaryCacheGuid значение BinaryCacheGuidIn
134 Записывает в NewHeader.bCacheUsesCompressedBinaries значение UE::OpenGL::AreBinaryProgramsCompressed()
135 Записывает в NewHeader.ProgramCount значение NumPrograms
136 Записывает в NewHeader.ValidSize значение ValidSize
137 Возвращает NewHeader
```

<a id="sym-1508047"></a>

## UE::OpenGL::operator <<

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 140 · function

```
FArchive & UE::OpenGL::operator <<(FArchive & Ar,FBinaryCacheFileHeader & Header)
```

Границы Ctags · строки 140–154

```
142 Операция — Ar << Header.Version
143 Вызывает check(Ar.IsLoading() || Header.IsValidVersion())
144 Если (Header.IsValidVersion())
146   Операция — Ar << Header.CapabilitiesCRC
147   Операция — Ar << Header.BinaryCacheGuid
148   Операция — Ar << Header.bCacheUsesCompressedBinaries
149   Операция — Ar << Header.ProgramCount
150   Операция — Ar << Header.ValidSize
153 Возвращает Ar
```

<a id="sym-1508048"></a>

## UE::OpenGL::FBinaryCacheFileHeader::IsValidVersion

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 156 · function

```
bool UE::OpenGL::FBinaryCacheFileHeader::IsValidVersion() const
```

Результат определяет оператор == для левого операнда Version и правого операнда GBinaryProgramFileVersion.

AST · строки 156–159

```
158 Возвращает Version == GBinaryProgramFileVersion
```

<a id="sym-1508049"></a>

## UE::OpenGL::FBinaryCacheFileHeader::IsValid

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 161 · function

```
bool UE::OpenGL::FBinaryCacheFileHeader::IsValid(const FGuid * OptionalWantedGuid) const
```

AST · строки 161–168

```
163 Возвращает IsValidVersion() && CapabilitiesCRC == GetCapabilitiesCRC() && (UE::OpenGL::AreBinaryProgramsCompressed() == bCacheUsesCompressedBinaries) && (OptionalWantedGuid == nullptr || (*OptionalWantedGuid == BinaryCacheGuid)) && (ProgramCount > 0)
```

<a id="sym-1508050"></a>

## UE::OpenGL::FBinaryCacheFileHeader::ToString

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 170 · function

```
FString UE::OpenGL::FBinaryCacheFileHeader::ToString() const
```

AST · строки 170–173

```
172 Возвращает FString::Format(TEXT("{0}, {1}, {2}, {3}, {4}"), { Version, bCacheUsesCompressedBinaries, *BinaryCacheGuid.ToString(), CapabilitiesCRC, ProgramCount })
```

<a id="sym-1508051"></a>

## FOpenGLProgramBinaryMapping::FOpenGLProgramBinaryMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 183 · function

```
FOpenGLProgramBinaryMapping::FOpenGLProgramBinaryMapping(TUniquePtr<IMappedFileHandle> MappedCacheFileIn,uint32 ProgramCountIfKnown)
```

AST · строки 183–183

```
183 Инициализирует — : MappedCacheFile(MoveTemp(MappedCacheFileIn))
183 Вызывает Content.Reserve(ProgramCountIfKnown)
```

<a id="sym-1508052"></a>

## FOpenGLProgramBinaryMapping::GetView

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 185 · function

```
TArrayView<const uint8> FOpenGLProgramBinaryMapping::GetView(uint32 FileOffset,uint32 NumBytes) const
```

AST · строки 185–191

```
187 Вызывает check(FileOffset >= CurrentMappingRegionOffset)
188 Объявляет — uint32 OffsetWithinMapping = FileOffset - CurrentMappingRegionOffset;
189 Вызывает check(OffsetWithinMapping + NumBytes <= GetCurrentMappedRegion()->GetMappedSize())
190 Возвращает TArrayView<const uint8>(GetCurrentMappedRegion()->GetMappedPtr() + OffsetWithinMapping, NumBytes)
```

<a id="sym-1508053"></a>

## FOpenGLProgramBinaryMapping::AddMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 193 · function

```
void FOpenGLProgramBinaryMapping::AddMapping(uint32 MappingRegionOffset,TUniquePtr<IMappedFileRegion> NewMappedRegionIn)
```

AST · строки 193–198

```
195 Вызывает check(MappingRegionOffset != 0 || MappedRegions.IsEmpty())
196 Записывает в CurrentMappingRegionOffset значение MappingRegionOffset
197 Вызывает MappedRegions.Add(MoveTemp(NewMappedRegionIn))
```

<a id="sym-1508054"></a>

## FOpenGLProgramBinaryMapping::AddProgramKey

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 200 · function

```
void FOpenGLProgramBinaryMapping::AddProgramKey(const class FOpenGLProgramKey & KeyIn)
```

AST · строки 200–200

```
200 Вызывает check(!Content.Contains(KeyIn))
200 Вызывает Content.Add(KeyIn)
```

<a id="sym-1508055"></a>

## FOpenGLProgramBinaryMapping::HasValidMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 201 · function

```
bool FOpenGLProgramBinaryMapping::HasValidMapping() const
```

AST · строки 201–201

```
201 Возвращает MappedCacheFile.IsValid() && !MappedRegions.IsEmpty() && MappedRegions.Last().IsValid()
```

<a id="sym-1508056"></a>

## FOpenGLProgramBinaryMapping::NumPrograms

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 202 · function

```
int32 FOpenGLProgramBinaryMapping::NumPrograms() const
```

Возвращает результат Content.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 202–202

```
202 Возвращает Content.Num()
```

<a id="sym-1508057"></a>

## FOpenGLProgramBinaryMapping::GetMappedCacheFile

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 204 · function

```
TUniquePtr<IMappedFileHandle> & FOpenGLProgramBinaryMapping::GetMappedCacheFile()
```

Границы Ctags · строки 204–204

```
204 Возвращает MappedCacheFile
```

<a id="sym-1508058"></a>

## FOpenGLProgramBinaryMapping::GetCurrentMappedRegion

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 206 · function

```
TUniquePtr<IMappedFileRegion> & FOpenGLProgramBinaryMapping::GetCurrentMappedRegion()
```

Границы Ctags · строки 206–210

```
208 Вызывает check(!MappedRegions.IsEmpty())
209 Возвращает MappedRegions.Last()
```

<a id="sym-1508059"></a>

## FOpenGLProgramBinaryMapping::GetCurrentMappedRegion

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 212 · function

```
const TUniquePtr<IMappedFileRegion> & FOpenGLProgramBinaryMapping::GetCurrentMappedRegion() const
```

Границы Ctags · строки 212–216

```
214 Вызывает check(!MappedRegions.IsEmpty())
215 Возвращает MappedRegions.Last()
```

<a id="sym-1508060"></a>

## FOpenGLProgramBinaryCache::FOpenGLProgramBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 232 · function

```
FOpenGLProgramBinaryCache::FOpenGLProgramBinaryCache(const FString & InCachePathRoot)
```

AST · строки 232–288

```
233 Инициализирует — : CachePathRoot(InCachePathRoot) , BinaryCacheWriteFileHandle(nullptr) , CurrentBinaryFileState(EBinaryFileState::Uninitialized)
237 Объявляет — ANSICHAR* GLVersion = (ANSICHAR*)glGetString(GL_VERSION);
238 Объявляет — ANSICHAR* GLRenderer = (ANSICHAR*)glGetString(GL_RENDERER);
239 Объявляет — FString HashString;
240 Вызывает HashString.Append(GLVersion)
241 Вызывает HashString.Append(GLRenderer)
243 Ветка препроцессора — #if PLATFORM_ANDROID
247   Объявляет — const FString BuildNumber = FAndroidMisc::GetDeviceBuildNumber();
248   Вызывает HashString.Append(BuildNumber)
250   Вызывает HashString.Append(AndroidEGL::GetInstance()->IsUsingRobustContext() ? TEXT("ROBUST") : TEXT("NRB"))
253   Объявляет — const FString* ConfigRulesGLProgramKey = FAndroidMisc::GetConfigRulesVariable(TEXT("OpenGLProgramCacheKey"));
254   Если (ConfigRulesGLProgramKey && !ConfigRulesGLProgramKey->IsEmpty())
256     Вызывает HashString.Append(*ConfigRulesGLProgramKey)
260 Объявляет — FSHAHash VersionHash;
261 Вызывает FSHA1::HashBuffer(TCHAR_TO_ANSI(*HashString), HashString.Len(), VersionHash.Hash)
263 Записывает в CacheSubDir значение LegacyShaderPlatformToShaderFormat(GMaxRHIShaderPlatform).ToString() + TEXT("_") + VersionHash.ToString()
266 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
267 Объявляет — TArray<FString> FoundFiles;
268 Вызывает IFileManager::Get().FindFiles(FoundFiles, *(CachePathRoot/TEXT("*")), true, true)
269 Перебор — for(FString& FoundFile : FoundFiles)
271   Объявляет — const FString FullPath = (CachePathRoot / FoundFile);
272   Объявляет — const bool bIsDir = PlatformFile.DirectoryExists(*FullPath);
273   Если (FoundFile != CacheSubDir || !bIsDir)
275     Объявляет — bool bSuccess;
276     Если (bIsDir)
278       Записывает в bSuccess значение PlatformFile.DeleteDirectoryRecursively(*FullPath)
280     Иначе
282       Записывает в bSuccess значение PlatformFile.DeleteFile(*FullPath)
284     Вызывает UE_LOGF(LogRHI, Verbose, "FOpenGLProgramBinaryCache Deleting %ls %ls", bIsDir ? TEXT("dir") : TEXT("file"), *FullPath )
285     Вызывает UE_CLOGF(!bSuccess, LogRHI, Warning, "FOpenGLProgramBinaryCache Failed to delete %ls", *FullPath)
```

<a id="sym-1508061"></a>

## FOpenGLProgramBinaryCache::~FOpenGLProgramBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 290 · function

```
FOpenGLProgramBinaryCache::~FOpenGLProgramBinaryCache()
```

AST · строки 290–313

```
292 Ветка препроцессора — #if PLATFORM_ANDROID
293   Если (FAndroidOpenGL::AreRemoteCompileServicesActive())
295     Вызывает FAndroidOpenGL::StopRemoteCompileServices()
299 Если (BinaryCacheWriteFileHandle)
301   Операция — delete BinaryCacheWriteFileHandle
304 Если (OnShaderPipelineCacheOpenedDelegate.IsValid())
306   Вызывает FShaderPipelineCache::GetCacheOpenedDelegate().Remove(OnShaderPipelineCacheOpenedDelegate)
309 Если (OnShaderPipelineCachePrecompilationCompleteDelegate.IsValid())
311   Вызывает FShaderPipelineCache::GetPrecompilationCompleteDelegate().Remove(OnShaderPipelineCachePrecompilationCompleteDelegate)
```

<a id="sym-1508062"></a>

## FOpenGLProgramBinaryCache::IsEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 315 · function

```
bool FOpenGLProgramBinaryCache::IsEnabled()
```

Результат определяет оператор != для левого операнда CachePtr и правого операнда nullptr.

AST · строки 315–318

```
317 Возвращает CachePtr != nullptr
```

<a id="sym-1508063"></a>

## FOpenGLProgramBinaryCache::IsBuildingCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 320 · function

```
bool FOpenGLProgramBinaryCache::IsBuildingCache()
```

AST · строки 320–327

```
322 Если (CachePtr != nullptr)
324   Возвращает CachePtr->IsBuildingCache_internal()
326 Возвращает false
```

<a id="sym-1508064"></a>

## IsPrecachingEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 329 · prototype

```
bool IsPrecachingEnabled()
```

Реализация для этой записи пока не установлена.

Употребления имени в той же области · [строка 305](symbols-1509.md#sym-1508392)

<a id="sym-1508065"></a>

## FOpenGLProgramBinaryCache::Initialize

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 331 · function

```
void FOpenGLProgramBinaryCache::Initialize()
```

AST · строки 331–403

```
333 Вызывает check(CachePtr == nullptr)
335 Если (CVarPBCEnable.GetValueOnAnyThread() == 0)
337   Вызывает UE_LOGF(LogRHI, Log, "FOpenGLProgramBinaryCache disabled by r.ProgramBinaryCache.Enable=0")
338   Завершает вызов без значения
341 Если (!FOpenGL::SupportsProgramBinary())
343   Вызывает UE_LOGF(LogRHI, Warning, "FOpenGLProgramBinaryCache disabled as devices does not support program binaries")
344   Завершает вызов без значения
347 Ветка препроцессора — #if PLATFORM_ANDROID
348   Если (FOpenGL::HasBinaryProgramRetrievalFailed())
350     Если (FOpenGL::SupportsProgramBinary())
352       Вызывает UE_LOGF(LogRHI, Warning, "FOpenGLProgramBinaryCache: Device has failed to emit program binary despite SupportsProgramBinary == true. Disabling binary cache.")
353       Завершает вызов без значения
359 Объявляет — FString CacheFolderPathRoot;
360 Объявляет — FString OldCacheFolderPathRoot;
361 Ветка препроцессора — #if PLATFORM_ANDROID && USE_ANDROID_FILE
362   Объявляет — extern FString GExternalFilePath;
363   Записывает в OldCacheFolderPathRoot значение GExternalFilePath / TEXT("ProgramBinaryCache")
364   Записывает в CacheFolderPathRoot значение GExternalFilePath / TEXT("RHICache") / TEXT("ProgramBinaryCache")
365   Ветка препроцессора — #else
366     Записывает в OldCacheFolderPathRoot значение FPaths::ProjectSavedDir() / TEXT("ProgramBinaryCache")
367     Записывает в CacheFolderPathRoot значение FPaths::ProjectSavedDir() / TEXT("RHICache") / TEXT("ProgramBinaryCache")
371 Если (FParse::Param(FCommandLine::Get(), TEXT("ClearOpenGLBinaryProgramCache")) || FParse::Param(FCommandLine::Get(), TEXT("clearPSODriverCache")))
373   Вызывает UE_LOGF(LogRHI, Log, "ClearOpenGLBinaryProgramCache specified, deleting binary program cache folder: %ls", *CacheFolderPathRoot)
374   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteDirectoryRecursively(*CacheFolderPathRoot)
377 Если (FPlatformFileManager::Get().GetPlatformFile().DirectoryExists(*OldCacheFolderPathRoot))
379   Вызывает UE_LOGF(LogRHI, Log, "Moving program binary cache: %ls -> %ls", *OldCacheFolderPathRoot, *CacheFolderPathRoot)
384   Вызывает FPlatformFileManager::Get().GetPlatformFile().CopyDirectoryTree(*CacheFolderPathRoot, *OldCacheFolderPathRoot, false)
385   Вызывает FPlatformFileManager::Get().GetPlatformFile().DeleteDirectoryRecursively(*OldCacheFolderPathRoot)
388 Записывает в CachePtr значение new FOpenGLProgramBinaryCache(CacheFolderPathRoot)
389 Вызывает UE_LOGF(LogRHI, Log, "Enabling program binary cache dir at %ls", *CachePtr->GetProgramBinaryCacheDir())
392 Если (IsPrecachingEnabled())
394   Вызывает CachePtr->InitPrecaching()
396 Иначе
399   Вызывает UE_LOGF(LogRHI, Log, "FOpenGLProgramBinaryCache will be initialized when ShaderPipelineCache opens its file")
400   Записывает в CachePtr->OnShaderPipelineCacheOpenedDelegate значение FShaderPipelineCache::GetCacheOpenedDelegate().AddRaw(CachePtr, &FOpenGLProgramBinaryCache::OnShaderPipelineCacheOpened)
401   Записывает в CachePtr->OnShaderPipelineCachePrecompilationCompleteDelegate значение FShaderPipelineCache::GetPrecompilationCompleteDelegate().AddRaw(CachePtr, &FOpenGLProgramBinaryCache::OnShaderPipelineCachePrecompilationComplete)
```

<a id="sym-1508066"></a>

## UE::OpenGL::IsBinaryCacheValid

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 423 · function

```
bool UE::OpenGL::IsBinaryCacheValid(const FString & CachePath,const FGuid * OptionalGuidCheck,bool bLogWhenInvalid,UE::OpenGL::FBinaryCacheFileHeader * HeaderOUT)
```

AST · строки 423–455

```
425 Объявляет — TUniquePtr<FArchive> BinaryProgramReader = nullptr;
426 Записывает в BinaryProgramReader значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*CachePath))
427 Если (BinaryProgramReader.IsValid())
429   Объявляет — FArchive& Ar = *BinaryProgramReader;
430   Объявляет — UE::OpenGL::FBinaryCacheFileHeader BinaryCacheHeader;
431   Если (Ar.TotalSize() > 0)
433     Операция — Ar << BinaryCacheHeader
436   Вызывает BinaryProgramReader->Close()
438   Если (BinaryCacheHeader.IsValid(OptionalGuidCheck))
440     Если (HeaderOUT)
442       Записывает в *HeaderOUT значение BinaryCacheHeader
445     Возвращает true
447   Вызывает UE_CLOGF(bLogWhenInvalid, LogRHI, Warning, "FOpenGLProgramBinaryCache: %ls is an invalid binary cache (%ls)", *CachePath, *BinaryCacheHeader.ToString())
449 Иначе
451   Вызывает UE_CLOGF(bLogWhenInvalid, LogRHI, Warning, "FOpenGLProgramBinaryCache: %ls not found.", *CachePath)
454 Возвращает false
```

<a id="sym-1508067"></a>

## FOpenGLProgramBinaryCache::InitPrecaching

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 461 · function

```
void FOpenGLProgramBinaryCache::InitPrecaching()
```

AST с фрагментами · строки 461–515

```
463 Вызывает UE_LOGF(LogRHI, Log, "FOpenGLProgramBinaryCache: using precache system.")
465 Объявляет — FScopeLock Lock(&GProgramBinaryFileCacheCS);
467 Объявляет — const FString PreCacheName("PrecacheBinaries");
469 Объявляет — const FString RootDir = CachePathRoot / CacheSubDir;
471 Объявляет — TArray<FString> CacheFileNames;
472 Вызывает IFileManager::Get().FindFiles(CacheFileNames, *RootDir, TEXT("*"))
473 Перебор — for (FString& Filename : CacheFileNames)
475   Записывает в Filename значение RootDir / Filename
479 Объявляет — UE::OpenGL::FBinaryCacheFileHeader PrecacheBinaryHeader;
481 Перебор — for (const FString& CacheFileName : CacheFileNames)
483   Объявляет — FString CacheName = FPaths::GetBaseFilename(CacheFileName);
484   Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
485   Объявляет — FFileStatData CacheStatData = PlatformFile.GetStatData(*CacheFileName);
487   Объявляет — bool bDeleteMe;
488   Если (CacheName.Equals(PreCacheName) && CacheStatData.FileSize <= GBinaryCacheMaxPermittedSizeMB * 1024 * 1024)
490     Записывает в bDeleteMe значение !UE::OpenGL::IsBinaryCacheValid(CacheFileName, nullptr, true, &PrecacheBinaryHeader)
492   Иначе
494     Записывает в bDeleteMe значение true
497   Если (bDeleteMe)
499     Вызывает UE_LOG(LogRHI, Log, TEXT("Deleting binary cache file %s (%" INT64_FMT " bytes)"), *CacheFileName, CacheStatData.FileSize)
500     Вызывает PlatformFile.DeleteFile(*CacheFileName)
505 Объявляет — FGuid CacheGuid = PrecacheBinaryHeader.IsValid(nullptr) ? PrecacheBinaryHeader.BinaryCacheGuid : FGuid::NewGuid();
506 Записывает в GShaderCachePrecompileContext значение FShaderPipelineCache::FShaderCachePrecompileContext(PreCacheName)
508 Вызывает UE_LOGF(LogRHI, Log, "InitPrecaching : Beginning new cache = %ls", *GShaderCachePrecompileContext.GetCacheName())
509 Вызывает OnShaderPipelineCacheOpened( PreCacheName, GetFeatureLevelShaderPlatform(FOpenGL::GetFeatureLevel()), 1, // count must be > 0. 0 sized caches are ignored. CacheGuid, GShaderCachePrecompileContext)
```

<a id="sym-1508068"></a>

## FOpenGLProgramBinaryCache::UpdatePrecacheMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 518 · function

```
void FOpenGLProgramBinaryCache::UpdatePrecacheMapping()
```

AST с фрагментами · строки 518–561

```
520 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLUpdatePrecacheMapping)
522 Объявляет — FScopeLock Lock(&GProgramBinaryFileCacheCS);
523 Объявляет — FArchive& DestAr = *BinaryCacheWriteFileHandle;
524 Объявляет — int64 DestPos = DestAr.Tell();
525 Объявляет — bool bBinaryCacheFileInitiallyValid = !(DestAr.IsError() || DestAr.IsCriticalError());
527 Объявляет — static bool bOneTime = true;
528 Вызывает UE_CLOGF(!bBinaryCacheFileInitiallyValid && bOneTime, LogRHI, Error, "UpdatePrecacheMapping : archive failed (%d, %d)", DestAr.IsError(), DestAr.IsCriticalError())
529 Записывает в bOneTime значение bOneTime && bBinaryCacheFileInitiallyValid
531 Если (bBinaryCacheFileInitiallyValid && DestPos >= CurrentShaderPipelineProperties.LastMappedPosition + (GBinaryCacheMMapAfterEveryMB * 1024 * 1024))
533   Объявляет — int32 ProgramCount = ProgramsInCurrentCache.Num();
534   Вызывает MarkValidContent(ProgramCount)
536   Вызывает UE_LOG(LogRHI, Log, TEXT("UpdatePrecacheMapping : Mapping program cache from %" INT64_FMT " to %" INT64_FMT " "), CurrentShaderPipelineProperties.LastMappedPosition, DestPos)
538   Объявляет — TUniquePtr<FArchive> BinaryProgramReader = TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*GetProgramBinaryCacheFilePath()));
539   Объявляет — bool bSuccess = BinaryProgramReader.IsValid();
540   Если (bSuccess)
542     Вызывает BinaryProgramReader->Seek(CurrentShaderPipelineProperties.LastMappedPosition)
543     Объявляет — int32 ProgramsToRead = ProgramCount - CurrentShaderPipelineProperties.MappedPrograms;
544     Записывает в bSuccess значение ReadProgramFile_Internal(ProgramsToRead, DestPos, GetProgramBinaryCacheFilePath(), *BinaryProgramReader)
545     Если (bSuccess)
547       Записывает в CurrentShaderPipelineProperties.MappedPrograms значение ProgramCount
549     Иначе
551       Вызывает UE_LOGF(LogRHI, Log, "UpdatePrecacheMapping : failed to re-read from program cache.")
554   Иначе
556     Вызывает UE_LOGF(LogRHI, Log, "UpdatePrecacheMapping : Mapping failed to open %ls", *GetProgramBinaryCacheFilePath())
559   Вызывает check(bSuccess)
```

<a id="sym-1508069"></a>

## FOpenGLProgramBinaryCache::OnShaderPipelineCacheOpened

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 563 · function

```
void FOpenGLProgramBinaryCache::OnShaderPipelineCacheOpened(FString const & Name,EShaderPlatform Platform,uint32 Count,const FGuid & VersionGuid,FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

AST · строки 563–595

```
565 Объявляет — FScopeLock Lock(&GProgramBinaryFileCacheCS);
567 Вызывает checkf(CurrentShaderPipelineProperties.CacheVersionGuid == FGuid(), TEXT("OGL: OnShaderPipelineCacheOpened, previous PSO cache %s (%s) has not completed!"), *CurrentShaderPipelineProperties.PipelineCacheName, *CurrentShaderPipelineProperties.CacheVersionGuid.ToString())
568 Записывает в CurrentShaderPipelineProperties.CacheVersionGuid значение VersionGuid
569 Записывает в CurrentShaderPipelineProperties.PipelineCacheName значение ShaderCachePrecompileContext.GetCacheName()
571 Если (Count == 0)
573   Вызывает check(CurrentBinaryFileState == EBinaryFileState::Uninitialized)
574   Вызывает UE_LOGF(LogRHI, Verbose, "OnShaderPipelineCacheOpened, Ignoring empty PSO cache. %ls (%ls)", *CurrentShaderPipelineProperties.PipelineCacheName, *CurrentShaderPipelineProperties.CacheVersionGuid.ToString())
575   Завершает вызов без значения
578 Вызывает UE_LOGF(LogRHI, Log, "Scanning Binary program cache, using Shader Pipeline Cache %ls (%ls)", *CurrentShaderPipelineProperties.PipelineCacheName, *CurrentShaderPipelineProperties.CacheVersionGuid.ToString())
580 Вызывает ScanProgramCacheFile()
581 Если (IsBuildingCache_internal())
583   Ветка препроцессора — #if PLATFORM_ANDROID
584     Если (GNumRemoteProgramCompileServices)
586       Вызывает check(!FAndroidOpenGL::AreRemoteCompileServicesActive() || IsPrecachingEnabled())
587       Если (FAndroidOpenGL::AreRemoteCompileServicesActive() == false)
589         Вызывает FAndroidOpenGL::StartRemoteCompileServices(GNumRemoteProgramCompileServices)
593   Вызывает ShaderCachePrecompileContext.SetPrecompilationIsSlowTask()
```

<a id="sym-1508070"></a>

## FOpenGLProgramBinaryCache::Reset

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 597 · function

```
void FOpenGLProgramBinaryCache::Reset()
```

AST · строки 597–602

```
599 Вызывает check(!BinaryCacheWriteFileHandle)
600 Записывает в CurrentBinaryFileState значение EBinaryFileState::Uninitialized
601 Вызывает ProgramsInCurrentCache.Empty()
```

<a id="sym-1508071"></a>

## FOpenGLProgramBinaryCache::OnShaderPipelineCachePrecompilationComplete

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 604 · function

```
void FOpenGLProgramBinaryCache::OnShaderPipelineCachePrecompilationComplete(uint32 Count,double Seconds,const FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

AST · строки 604–671

```
606 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLOnShaderPipelineCachePrecompilationComplete)
607 Объявляет — FScopeLock Lock(&GProgramBinaryFileCacheCS);
612 Объявляет — const bool bIsBuildingCache = IsBuildingCache_internal();
613 Объявляет — TRefCountPtr<FOpenGLProgramBinaryMapping>*FoundCache = MappedCacheFiles.Find(CurrentShaderPipelineProperties.CacheVersionGuid);
614 Объявляет — const int32 ProgramsInLoadedCache = FoundCache ? (*FoundCache)->NumPrograms() : 0;
615 Объявляет — const int32 ProgramsCached = bIsBuildingCache ? ProgramsInCurrentCache.Num() : ProgramsInLoadedCache;
617 Вызывает check(!bIsBuildingCache || Count)
618 Вызывает check(bIsBuildingCache || Count == 0 || CurrentBinaryFileState == EBinaryFileState::ValidCacheFile)
620 Объявляет — const TCHAR* CacheStatusText = bIsBuildingCache ? (ProgramsCached == 0 ? TEXT("empty cache discarded") : TEXT("cache built")) : (Count == 0 ? TEXT("ignored empty cache") : TEXT("cache loaded"));
625 Вызывает UE_LOGF(LogRHI, Log, "OnShaderPipelineCachePrecompilationComplete: %ls(%ls) - %ls %d program binaries (%d requested)", *CurrentShaderPipelineProperties.PipelineCacheName, *CurrentShaderPipelineProperties.CacheVersionGuid.ToString(), CacheStatusText, ProgramsCached, Count )
627 Если (bIsBuildingCache)
629   Ветка препроцессора — #if PLATFORM_ANDROID
630     Если ( !IsPrecachingEnabled() && FAndroidOpenGL::AreRemoteCompileServicesActive())
632       Вызывает FAndroidOpenGL::StopRemoteCompileServices()
636   Объявляет — const bool bSuccess = CloseCacheWriteHandle(ProgramsInCurrentCache.Num());
638   Если (bSuccess && CVarRestartAndroidAfterPrecompile.GetValueOnAnyThread() == 1)
640     Ветка препроцессора — #if PLATFORM_ANDROID
641       Записывает в FAndroidMisc::bNeedsRestartAfterPSOPrecompile значение true
642       Ветка препроцессора — #if USE_ANDROID_JNI
643         Объявляет — extern void AndroidThunkCpp_RestartApplication(const FString & IntentString);
644         Вызывает AndroidThunkCpp_RestartApplication(TEXT(""))
649   Вызывает Reset()
650   Если (bSuccess)
652     Вызывает ScanProgramCacheFile()
653     Вызывает check(!IsBuildingCache_internal())
654     Если (IsBuildingCache_internal())
656       Вызывает UE_LOGF( LogRHI, Error, "Failed to load just completed cache! : %ls(%ls)", *CurrentShaderPipelineProperties.PipelineCacheName, *CurrentShaderPipelineProperties.CacheVersionGuid.ToString())
658       Вызывает CloseCacheWriteHandle(ProgramsInCurrentCache.Num())
664 Вызывает Reset()
666 Записывает в CurrentShaderPipelineProperties.CacheVersionGuid значение FGuid()
667 Вызывает CurrentShaderPipelineProperties.PipelineCacheName.Reset()
668 Записывает в CurrentShaderPipelineProperties.LastMappedPosition значение 0
669 Записывает в CurrentShaderPipelineProperties.MappedPrograms значение 0
670 Записывает в CurrentShaderPipelineProperties.NumProgramsFlushed значение 0
```

<a id="sym-1508072"></a>

## FOpenGLProgramBinaryCache::GetOrAddFileMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 673 · function

```
TRefCountPtr<FOpenGLProgramBinaryMapping> FOpenGLProgramBinaryCache::GetOrAddFileMapping(const FString & ProgramCacheFilename,int32 ProgramCount,int64 Offset,int64 Size)
```

AST · строки 673–713

```
675 Объявляет — TRefCountPtr<FOpenGLProgramBinaryMapping> CurrentMapping;
676 Если (!UE::OpenGL::CanMemoryMapGLProgramCache())
678   Возвращает CurrentMapping
681 Объявляет — TRefCountPtr<FOpenGLProgramBinaryMapping>* FoundMapping = MappedCacheFiles.Find(CurrentShaderPipelineProperties.CacheVersionGuid);
682 Если ( FoundMapping == nullptr )
684   Объявляет — TUniquePtr<IMappedFileHandle> MappedCacheFile;
685   Если (UE::OpenGL::CanMemoryMapGLProgramCache())
687     Объявляет — FOpenMappedResult Result = FPlatformFileManager::Get().GetPlatformFile().OpenMappedEx(*ProgramCacheFilename);
688     Записывает в MappedCacheFile значение Result.HasError() ? nullptr : Result.StealValue()
690   Записывает в CurrentMapping значение new FOpenGLProgramBinaryMapping(MoveTemp(MappedCacheFile), ProgramCount)
691   Вызывает MappedCacheFiles.Add(CurrentShaderPipelineProperties.CacheVersionGuid, CurrentMapping)
693 Иначе
695   Записывает в CurrentMapping значение *FoundMapping
698 Если (UE::OpenGL::CanMemoryMapGLProgramCache())
700   Объявляет — TUniquePtr<IMappedFileHandle>& MappedCacheFile = CurrentMapping->GetMappedCacheFile();
703   Если (ensure(MappedCacheFile.IsValid()))
705     Вызывает check(Size)
706     Объявляет — TUniquePtr<IMappedFileRegion> MappedRegion = TUniquePtr<IMappedFileRegion>(MappedCacheFile->MapRegion(Offset, Size));
707     Вызывает check(MappedRegion.IsValid())
708     Вызывает CurrentMapping->AddMapping(Offset, MoveTemp(MappedRegion))
712 Возвращает CurrentMapping
```

<a id="sym-1508073"></a>

## FOpenGLProgramBinaryCache::ScanProgramCacheFile

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 716 · function

```
void FOpenGLProgramBinaryCache::ScanProgramCacheFile()
```

AST с фрагментами · строки 716–805

```
720 Вызывает UE_LOGF(LogRHI, Log, "OnShaderScanProgramCacheFile")
721 Объявляет — FString ProgramCacheFilename = GetProgramBinaryCacheFilePath();
722 Объявляет — FString ProgramCacheFilenameTemp = ProgramCacheFilename + TEXT(".scan");
724 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
726 Вызывает check(CurrentBinaryFileState == EBinaryFileState::Uninitialized)
727 Вызывает check(ProgramsInCurrentCache.IsEmpty())
729 Объявляет — bool bBinaryFileIsValid = false;
732 Вызывает PlatformFile.DeleteFile(*ProgramCacheFilenameTemp)
733 Вызывает PlatformFile.MoveFile(*ProgramCacheFilenameTemp, *ProgramCacheFilename)
735 Объявляет — TUniquePtr<FArchive> BinaryProgramReader = nullptr;
736 Записывает в BinaryProgramReader значение TUniquePtr<FArchive>(IFileManager::Get().CreateFileReader(*ProgramCacheFilenameTemp))
738 Если (!BinaryProgramReader)
740   Вызывает UE_LOGF(LogRHI, Log, "OnShaderScanProgramCacheFile : %ls was not found, recreating.", *ProgramCacheFilename)
742 Иначе
744   Объявляет — UE::OpenGL::FBinaryCacheFileHeader BinaryCacheHeader;
745   Объявляет — FArchive& Ar = *BinaryProgramReader;
746   Если (Ar.TotalSize() > 0)
748     Операция — Ar << BinaryCacheHeader
750   Записывает в bBinaryFileIsValid значение BinaryCacheHeader.IsValid(&CurrentShaderPipelineProperties.CacheVersionGuid)
751   Если (!bBinaryFileIsValid)
753     Вызывает UE_LOGF(LogRHI, Warning, "ScanProgramCacheFile - invalid binary cache file encountered (%ls, %lld). Rebuilding binary program cache.", *BinaryCacheHeader.ToString(), Ar.TotalSize())
754     Вызывает BinaryProgramReader->Close()
755     Вызывает PlatformFile.DeleteFile(*ProgramCacheFilenameTemp)
757   Иначе
759     Вызывает UE_LOG(LogRHI, Warning, TEXT("ScanProgramCacheFile - reading binary cache, Programs %d, ValidSize: %d, TotalSize %" INT64_FMT), BinaryCacheHeader.ProgramCount, BinaryCacheHeader.ValidSize, Ar.TotalSize())
760     Вызывает ProgramsInCurrentCache.Reserve(BinaryCacheHeader.ProgramCount)
761     Объявляет — bool bSuccess = ReadProgramFile_Internal(BinaryCacheHeader.ProgramCount, BinaryCacheHeader.ValidSize, ProgramCacheFilenameTemp, Ar);
762     Вызывает check(bSuccess)
766 Если (!bBinaryFileIsValid)
768   Если (OpenCacheWriteHandle(GetProgramBinaryCacheFilePath(), false))
770     Записывает в CurrentBinaryFileState значение EBinaryFileState::BuildingCacheFile
773     Объявляет — UE::OpenGL::FBinaryCacheFileHeader OutHeader = UE::OpenGL::FBinaryCacheFileHeader::CreateHeader(CurrentShaderPipelineProperties.CacheVersionGuid, 0, 0);
774     Объявляет — FArchive& Ar = *BinaryCacheWriteFileHandle;
775     Операция — Ar << OutHeader
776     Записывает в CurrentShaderPipelineProperties.LastMappedPosition значение Ar.Tell()
778   Иначе
781     Записывает в CurrentBinaryFileState значение EBinaryFileState::Uninitialized
782     Вызывает RHIGetPanicDelegate().ExecuteIfBound(FName("FailedBinaryProgramArchiveOpen"))
783     Вызывает UE_LOGF(LogRHI, Fatal, "ScanProgramCacheFile - Failed to open binary cache.")
786 Иначе
788   Объявляет — uint32 LastReadPos = BinaryProgramReader->Tell();
789   Вызывает BinaryProgramReader->Close()
792   Вызывает PlatformFile.MoveFile(*ProgramCacheFilename, *ProgramCacheFilenameTemp)
793   Записывает в CurrentBinaryFileState значение EBinaryFileState::ValidCacheFile
795   Если (IsPrecachingEnabled())
797     Если (OpenCacheWriteHandle(GetProgramBinaryCacheFilePath(), true))
799       Вызывает check(LastReadPos == CurrentShaderPipelineProperties.LastMappedPosition)
800       Записывает в CurrentBinaryFileState значение EBinaryFileState::BuildingCacheFile
801       Вызывает BinaryCacheWriteFileHandle->Seek(CurrentShaderPipelineProperties.LastMappedPosition)
```

<a id="sym-1508074"></a>

## FOpenGLProgramBinaryCache::ReadProgramFile_Internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 807 · function

```
bool FOpenGLProgramBinaryCache::ReadProgramFile_Internal(uint32 ProgramsToRead,int64 EndOffset,const FString & ProgramCacheFilename,FArchive & Ar)
```

AST · строки 807–860

```
809 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLReadBinaryProgramCache)
810 Объявляет — int32 ProgramIndex = 0;
811 Объявляет — FScopeLock Lock(&GPendingGLProgramCreateRequestsCS);
812 Вызывает PendingGLContainerPrograms.Reserve(ProgramsToRead)
813 Объявляет — int64 MappingSize = EndOffset - CurrentShaderPipelineProperties.LastMappedPosition;
814 Объявляет — TRefCountPtr<FOpenGLProgramBinaryMapping> CurrentMapping = GetOrAddFileMapping(ProgramCacheFilename, ProgramsToRead, CurrentShaderPipelineProperties.LastMappedPosition, MappingSize);
816 Вызывает UE_LOGF(LogRHI, Log, "OnShaderScanProgramCacheFile : %ls %ls", CurrentMapping->HasValidMapping() ? TEXT("mapped") : TEXT("opened"), *ProgramCacheFilename)
818 Цикл с условием — while (Ar.Tell() < EndOffset)
820   Объявляет — FOpenGLProgramKey ProgramKey;
821   Объявляет — uint32 ProgramBinarySize = 0;
822   Операция — Ar << ProgramKey
823   Операция — Ar << ProgramBinarySize
824   Вызывает check(ProgramKey != FOpenGLProgramKey())
825   Если (ensure(ProgramBinarySize > 0))
827     Операция — ProgramIndex++
828     Объявляет — uint32 ProgramBinaryOffset = Ar.Tell();
829     Вызывает CurrentMapping->AddProgramKey(ProgramKey)
831     Вызывает UE_LOGF(LogRHI, VeryVerbose, " scan found PSO %ls - %d", *ProgramKey.ToString(), ProgramBinarySize)
833     Вызывает ProgramsInCurrentCache.Add(ProgramKey)
835     Если (CurrentMapping->HasValidMapping())
837       Вызывает PendingGLContainerPrograms.Emplace(ProgramKey, TUniqueObj<FOpenGLProgramBinary>(CurrentMapping->GetView(ProgramBinaryOffset, ProgramBinarySize)))
838       Вызывает Ar.Seek(ProgramBinaryOffset + ProgramBinarySize)
840     Иначе
842       Вызывает check(!UE::OpenGL::CanMemoryMapGLProgramCache())
843       Объявляет — TArray<uint8> ProgramBytes;
844       Вызывает ProgramBytes.SetNumUninitialized(ProgramBinarySize)
845       Вызывает Ar.Serialize(ProgramBytes.GetData(), ProgramBinarySize)
846       Вызывает PendingGLContainerPrograms.Emplace(ProgramKey, TUniqueObj<FOpenGLProgramBinary>(MoveTemp(ProgramBytes)))
849   Иначе
851     Возвращает false
855 Записывает в CurrentShaderPipelineProperties.LastMappedPosition значение Ar.Tell()
857 Вызывает UE_LOGF(LogRHI, VeryVerbose, "Program Binary cache: Found %d cached programs", ProgramIndex)
858 Вызывает UE_CLOGF(ProgramIndex != ProgramsToRead, LogRHI, Error, "Program Binary cache: Mismatched program count! expected: %d", ProgramsToRead)
859 Возвращает true
```

<a id="sym-1508075"></a>

## FOpenGLProgramBinaryCache::OpenCacheWriteHandle

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 862 · function

```
bool FOpenGLProgramBinaryCache::OpenCacheWriteHandle(const FString & ProgramCacheFilenameToWrite,bool bAppendToExisting)
```

AST · строки 862–871

```
864 Вызывает check(BinaryCacheWriteFileHandle == nullptr)
866 Записывает в BinaryCacheWriteFileHandle значение IFileManager::Get().CreateFileWriter(*ProgramCacheFilenameToWrite, EFileWrite::FILEWRITE_AllowRead | (bAppendToExisting ? EFileWrite::FILEWRITE_Append : EFileWrite::FILEWRITE_None))
867 Вызывает UE_CLOGF(BinaryCacheWriteFileHandle, LogRHI, Log, "Opened binary cache for write (%ls)", *ProgramCacheFilenameToWrite)
868 Вызывает UE_CLOGF(BinaryCacheWriteFileHandle == nullptr, LogRHI, Warning, "Failed to open OGL binary cache output file. (%ls)", *ProgramCacheFilenameToWrite)
869 Вызывает UE_CLOGF(BinaryCacheWriteFileHandle && (BinaryCacheWriteFileHandle->IsError() || BinaryCacheWriteFileHandle->IsCriticalError()), LogRHI, Error, "OGL binary cache output archive error (%ls, %d,%d)", *ProgramCacheFilenameToWrite, BinaryCacheWriteFileHandle->IsError(), BinaryCacheWriteFileHandle->IsCriticalError())
870 Возвращает BinaryCacheWriteFileHandle != nullptr
```

<a id="sym-1508076"></a>

## FOpenGLProgramBinaryCache::MarkValidContent

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 874 · function

```
bool FOpenGLProgramBinaryCache::MarkValidContent(int32 NumPrograms)
```

AST · строки 874–906

```
876 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLMarkValidBinaryProgramCache)
877 Вызывает check(BinaryCacheWriteFileHandle != nullptr)
878 Объявляет — const bool bCacheFileIsEmpty = NumPrograms == 0;
880 Объявляет — uint32 FailCode = BinaryCacheWriteFileHandle->IsError() || BinaryCacheWriteFileHandle->IsCriticalError() ? 1 : 0;
883 Если (FailCode == 0)
885   Объявляет — FArchive& Ar = *BinaryCacheWriteFileHandle;
886   Вызывает Ar.Flush()
887   Объявляет — int64 CurrPos = Ar.Tell();
888   Вызывает Ar.Seek(0)
889   Объявляет — UE::OpenGL::FBinaryCacheFileHeader OutHeader = UE::OpenGL::FBinaryCacheFileHeader::CreateHeader(CurrentShaderPipelineProperties.CacheVersionGuid, NumPrograms, (int32)CurrPos);
890   Вызывает UE_LOGF(LogRHI, Verbose, "MarkValidContent, file valid at %d Programs, %lld bytes.", NumPrograms, CurrPos)
891   Операция — Ar << OutHeader
892   Вызывает Ar.Seek(CurrPos)
893   Вызывает Ar.Flush()
895   Записывает в FailCode значение BinaryCacheWriteFileHandle->IsError() || BinaryCacheWriteFileHandle->IsCriticalError() ? 2 : 0
898 Если (FailCode != 0)
900   Вызывает RHIGetPanicDelegate().ExecuteIfBound(FName("FailedBinaryProgramArchiveWrite"))
901   Вызывает UE_LOGF(LogRHI, Fatal, "MarkValidContent - FArchive error bit set, failed to write binary cache. %d, %d", NumPrograms, FailCode)
903 Записывает в CurrentShaderPipelineProperties.NumProgramsFlushed значение NumPrograms
905 Возвращает !bCacheFileIsEmpty
```

<a id="sym-1508077"></a>

## FOpenGLProgramBinaryCache::CloseCacheWriteHandle

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 908 · function

```
bool FOpenGLProgramBinaryCache::CloseCacheWriteHandle(int32 NumProgramsAdded)
```

AST · строки 908–945

```
910 Вызывает check(BinaryCacheWriteFileHandle != nullptr)
911 Объявляет — const bool bCacheFileIsEmpty = NumProgramsAdded == 0;
913 Объявляет — uint32 FailCode = BinaryCacheWriteFileHandle->IsError() || BinaryCacheWriteFileHandle->IsCriticalError() ? 1 : 0;
916 Если (FailCode == 0)
918   Объявляет — FArchive& Ar = *BinaryCacheWriteFileHandle;
919   Вызывает Ar.Seek(0)
920   Объявляет — UE::OpenGL::FBinaryCacheFileHeader OutHeader = UE::OpenGL::FBinaryCacheFileHeader::CreateHeader(CurrentShaderPipelineProperties.CacheVersionGuid, NumProgramsAdded, (int32)Ar.TotalSize());
921   Операция — Ar << OutHeader
922   Записывает в FailCode значение BinaryCacheWriteFileHandle->IsError() || BinaryCacheWriteFileHandle->IsCriticalError() ? 2 : 0
925 Вызывает BinaryCacheWriteFileHandle->Close()
926 Операция — delete BinaryCacheWriteFileHandle
927 Записывает в BinaryCacheWriteFileHandle значение nullptr
929 Объявляет — const FString ProgramCacheFilename = GetProgramBinaryCacheFilePath();
930 Объявляет — IPlatformFile& PlatformFile = FPlatformFileManager::Get().GetPlatformFile();
932 Если (FailCode != 0)
934   Вызывает RHIGetPanicDelegate().ExecuteIfBound(FName("FailedBinaryProgramArchiveWrite"))
935   Вызывает UE_LOGF(LogRHI, Fatal, "CloseCacheWriteHandle - FArchive error bit set, failed to write binary cache. %d", FailCode)
938 Если (bCacheFileIsEmpty)
941   Вызывает PlatformFile.DeleteFile(*ProgramCacheFilename)
944 Возвращает !bCacheFileIsEmpty
```

<a id="sym-1508078"></a>

## FOpenGLProgramBinaryCache::CacheProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 947 · function

```
void FOpenGLProgramBinaryCache::CacheProgramBinary(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinary)
```

AST · строки 947–964

```
949 Если (CachePtr)
951   Объявляет — FScopeLock Lock(&GProgramBinaryFileCacheCS);
953   Если (!CachePtr->ProgramsInCurrentCache.Contains(ProgramKey))
955     Вызывает CachePtr->AddProgramBinaryDataToBinaryCache(ProgramKey, ProgramBinary.Get())
957     Если (IsPrecachingEnabled())
960       Вызывает EnqueueBinaryForGLProgramContainer(ProgramKey, MoveTemp(ProgramBinary))
```

<a id="sym-1508079"></a>

## FOpenGLProgramBinaryCache::AddProgramBinaryDataToBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 967 · function

```
void FOpenGLProgramBinaryCache::AddProgramBinaryDataToBinaryCache(const FOpenGLProgramKey & ProgramKey,const FOpenGLProgramBinary & BinaryProgramData)
```

AST · строки 967–1014

```
969 Вызывает check(IsBuildingCache_internal())
970 Вызывает check(BinaryProgramData.IsValid())
971 Объявляет — FArchive& Ar = *BinaryCacheWriteFileHandle;
972 Объявляет — const bool bBinaryCacheFileInitiallyValid = !(Ar.IsError() || Ar.IsCriticalError());
974 Объявляет — FOpenGLProgramKey SerializedProgramKey = ProgramKey;
975 Объявляет — const TArrayView<const uint8> BinaryProgramDataView = BinaryProgramData.GetDataView();
976 Объявляет — uint32 ProgramBinarySize = (uint32)BinaryProgramDataView.Num();
977 Объявляет — const uint8* ProgramBinaryBytes = BinaryProgramDataView.GetData();
978 Объявляет — uint32 Start = Ar.Tell();
979 Вызывает check(SerializedProgramKey != FOpenGLProgramKey())
980 Операция — Ar << SerializedProgramKey
981 Объявляет — uint32 ProgramBinaryOffset = Ar.Tell();
982 Вызывает check(ProgramBinarySize > 0)
983 Операция — Ar << ProgramBinarySize
984 Вызывает Ar.Serialize(const_cast<uint8*>(ProgramBinaryBytes), ProgramBinarySize)
985 Объявляет — uint32 End = Ar.Tell();
987 Объявляет — const bool bBinaryCacheValidAfterwards = !(Ar.IsError() || Ar.IsCriticalError());
988 Вызывает UE_CLOGF(!bBinaryCacheValidAfterwards, LogRHI, Error, "AddProgramBinaryDataToBinaryCache : archive failed (%d, %d, %d, %d, %d, %d, %d)", Ar.IsError(), Ar.IsCriticalError(), Start, End, ProgramBinarySize, bBinaryCacheFileInitiallyValid, FPlatformMisc::GetLastError())
989 Вызывает UE_LOGF(LogRHI, VeryVerbose, "AddProgramBinaryDataToBinaryCache : added %d bytes to cache", End-Start)
991 Если (UE::OpenGL::AreBinaryProgramsCompressed())
993   Объявляет — static uint32 TotalUncompressed = 0;
994   Объявляет — static uint32 TotalCompressed = 0;
996   Объявляет — const UE::OpenGL::FCompressedProgramBinaryHeader* Header = (UE::OpenGL::FCompressedProgramBinaryHeader*)ProgramBinaryBytes;
997   Обновляет TotalUncompressed операцией += с Header->UncompressedSize
998   Обновляет TotalCompressed операцией += с ProgramBinarySize
1000   Вызывает UE_LOGF(LogRHI, Verbose, "AddProgramBinaryDataToBinaryCache: total Uncompressed: %d, total Compressed %d, Total saved so far: %d", TotalUncompressed, TotalCompressed, TotalUncompressed - TotalCompressed)
1002 Вызывает UE_LOGF(LogRHI, VeryVerbose, "AddProgramBinaryDataToBinaryCache: written Program %ls to cache (%d bytes)", *ProgramKey.ToString(), BinaryProgramDataView.Num())
1004 Вызывает ProgramsInCurrentCache.Add(ProgramKey)
1006 Если (IsPrecachingEnabled() && bBinaryCacheValidAfterwards)
1008   Объявляет — int32 NumProgramsStored = ProgramsInCurrentCache.Num();
1009   Если (NumProgramsStored >= CurrentShaderPipelineProperties.NumProgramsFlushed + GBinaryCachePeriodicFlushProgramCount)
1011     Вызывает MarkValidContent(NumProgramsStored)
```

<a id="sym-1508080"></a>

## FOpenGLProgramBinaryCache::EnqueueBinaryForGLProgramContainer

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1016 · function

```
void FOpenGLProgramBinaryCache::EnqueueBinaryForGLProgramContainer(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinary)
```

AST · строки 1016–1023

```
1018 Если (CachePtr)
1020   Объявляет — FScopeLock Lock(&GPendingGLProgramCreateRequestsCS);
1021   Вызывает CachePtr->PendingGLContainerPrograms.Emplace(ProgramKey, MoveTemp(ProgramBinary))
```

<a id="sym-1508081"></a>

## FOpenGLProgramBinaryCache::Shutdown

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1025 · function

```
void FOpenGLProgramBinaryCache::Shutdown()
```

AST · строки 1025–1032

```
1027 Если (CachePtr)
1029   Операция — delete CachePtr
1030   Записывает в CachePtr значение nullptr
```

<a id="sym-1508082"></a>

## FOpenGLProgramBinaryCache::RequiresCaching

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1034 · function

```
bool FOpenGLProgramBinaryCache::RequiresCaching(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1034–1042

```
1036 Если (CachePtr)
1038   Объявляет — FScopeLock Lock(&GProgramBinaryFileCacheCS);
1039   Возвращает CachePtr->RequiresCaching_Internal(ProgramKey)
1041 Возвращает false
```

<a id="sym-1508083"></a>

## FOpenGLProgramBinaryCache::RequiresCaching_Internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1044 · function

```
bool FOpenGLProgramBinaryCache::RequiresCaching_Internal(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1044–1047

```
1046 Возвращает !ProgramsInCurrentCache.Contains(ProgramKey)
```

<a id="sym-1508084"></a>

## FOpenGLProgramBinaryCache::GetProgramBinaryCacheFilePath

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1049 · function

```
FString FOpenGLProgramBinaryCache::GetProgramBinaryCacheFilePath() const
```

AST · строки 1049–1054

```
1051 Вызывает check(CurrentShaderPipelineProperties.CacheVersionGuid != FGuid())
1052 Объявляет — FString ProgramFilename = CachePathRoot / CacheSubDir / CurrentShaderPipelineProperties.PipelineCacheName;
1053 Возвращает ProgramFilename
```

<a id="sym-1508085"></a>

## FOpenGLProgramBinaryCache::TickBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1056 · function

```
void FOpenGLProgramBinaryCache::TickBinaryCache()
```

AST · строки 1056–1072

```
1058 Если (CachePtr)
1060   Если (IsPrecachingEnabled())
1062     Вызывает CachePtr->UpdatePrecacheMapping()
1066   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLCheckPendingGLProgramCreateRequests)
1067   Вызывает check(IsInRenderingThread() || IsInRHIThread())
1068   Объявляет — FScopeLock Lock(&GPendingGLProgramCreateRequestsCS);
1069   Вызывает CachePtr->CheckPendingGLProgramCreateRequests_internal()
```

<a id="sym-1508086"></a>

## FOpenGLProgramBinaryCache::CheckPendingGLProgramCreateRequests_internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1076 · function

```
void FOpenGLProgramBinaryCache::CheckPendingGLProgramCreateRequests_internal()
```

AST · строки 1076–1096

```
1078 Если (PendingGLContainerPrograms.Num() > 0)
1081   Объявляет — float TimeRemainingS = (float)GMaxBinaryProgramLoadTimeMS / 1000.0f;
1082   Объявляет — double StartTime = FPlatformTime::Seconds();
1083   Объявляет — int32 Count = 0;
1085   Цикл — for (auto It = PendingGLContainerPrograms.CreateIterator(); It && TimeRemainingS > 0.0f; ++It)
1087     Вызывает UE::OpenGL::OnGLProgramLoadedFromBinaryCache(It->Key, MoveTemp(It->Value))
1088     Обновляет TimeRemainingS операцией -= с (float)(FPlatformTime::Seconds() - StartTime)
1089     Записывает в StartTime значение FPlatformTime::Seconds()
1090     Операция — Count++
1091     Вызывает It.RemoveCurrent()
1093   Объявляет — float TimeTaken = (float)GMaxBinaryProgramLoadTimeMS - (TimeRemainingS * 1000.0f);
1094   Вызывает UE_LOGF(LogRHI, Verbose, "CheckPendingGLProgramCreateRequests : iter count = %d, time taken = %f ms (remaining %d)", Count, TimeTaken, PendingGLContainerPrograms.Num())
```

<a id="sym-1508087"></a>

## FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1098 · function

```
bool FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1098–1107

```
1100 Если (CachePtr)
1102   Вызывает check(IsInRenderingThread() || IsInRHIThread())
1103   Объявляет — FScopeLock Lock(&GPendingGLProgramCreateRequestsCS);
1104   Возвращает CachePtr->CheckSinglePendingGLProgramCreateRequest_internal(ProgramKey)
1106 Возвращает false
```

<a id="sym-1508088"></a>

## FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest_internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.cpp, строка 1110 · function

```
bool FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest_internal(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1110–1119

```
1112 Объявляет — TUniqueObj<FOpenGLProgramBinary> ProgFound;
1113 Если (PendingGLContainerPrograms.RemoveAndCopyValue(ProgramKey, ProgFound))
1115   Вызывает UE::OpenGL::OnGLProgramLoadedFromBinaryCache(ProgramKey, MoveTemp(ProgFound))
1116   Возвращает true
1118 Возвращает false
```

<a id="sym-1508089"></a>

## FOpenGLProgramBinaryCache::Initialize

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 20 · prototype

```
void FOpenGLProgramBinaryCache::Initialize()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508065)

<a id="sym-1508090"></a>

## FOpenGLProgramBinaryCache::Shutdown

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 21 · prototype

```
void FOpenGLProgramBinaryCache::Shutdown()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508081)

<a id="sym-1508091"></a>

## FOpenGLProgramBinaryCache::IsEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 23 · prototype

```
bool FOpenGLProgramBinaryCache::IsEnabled()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508062)

<a id="sym-1508092"></a>

## FOpenGLProgramBinaryCache::RequiresCaching

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 26 · prototype

```
bool FOpenGLProgramBinaryCache::RequiresCaching(const FOpenGLProgramKey & ProgramKey)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508082)

Комментарий исходника

```
has the program already been encountered
```

<a id="sym-1508093"></a>

## FOpenGLProgramBinaryCache::CacheProgramBinary

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 30 · prototype

```
void FOpenGLProgramBinaryCache::CacheProgramBinary(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinary)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508078)

Комментарий исходника

```
Take an existing program binary and store on disk. Only when ProgramBinaryCache is enabled
```

<a id="sym-1508094"></a>

## FOpenGLProgramBinaryCache::TickBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 33 · prototype

```
void FOpenGLProgramBinaryCache::TickBinaryCache()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508085)

Комментарий исходника

```
Create any pending GL programs that have come from shader library requests
```

<a id="sym-1508095"></a>

## FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 36 · prototype

```
bool FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest(const FOpenGLProgramKey & ProgramKey)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508087)

Комментарий исходника

```
Create any single GL program that have come from shader library requests
```

<a id="sym-1508096"></a>

## FOpenGLProgramBinaryCache::IsBuildingCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 39 · prototype

```
bool FOpenGLProgramBinaryCache::IsBuildingCache()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508063)

Комментарий исходника

```
true if the program binary cache is currently in cache build mode
```

<a id="sym-1508097"></a>

## FOpenGLProgramBinaryCache::EnqueueBinaryForGLProgramContainer

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 42 · prototype

```
void FOpenGLProgramBinaryCache::EnqueueBinaryForGLProgramContainer(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinary)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508080)

Комментарий исходника

```
Add a binary program to the GL container queue, it is moved at a later point to the GL program container
```

<a id="sym-1508098"></a>

## FOpenGLProgramBinaryCache::FOpenGLProgramBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 45 · prototype

```
FOpenGLProgramBinaryCache::FOpenGLProgramBinaryCache(const FString & InCachePath)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508060)

<a id="sym-1508099"></a>

## FOpenGLProgramBinaryCache::~FOpenGLProgramBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 46 · prototype

```
FOpenGLProgramBinaryCache::~FOpenGLProgramBinaryCache()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508061)

<a id="sym-1508100"></a>

## FOpenGLProgramBinaryCache::GetProgramBinaryCacheFilePath

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 48 · prototype

```
FString FOpenGLProgramBinaryCache::GetProgramBinaryCacheFilePath() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508084)

<a id="sym-1508101"></a>

## FOpenGLProgramBinaryCache::Reset

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 91 · prototype

```
void FOpenGLProgramBinaryCache::Reset()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508070)

<a id="sym-1508102"></a>

## FOpenGLProgramBinaryCache::ScanProgramCacheFile

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 93 · prototype

```
void FOpenGLProgramBinaryCache::ScanProgramCacheFile()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508073)

<a id="sym-1508103"></a>

## FOpenGLProgramBinaryCache::OpenCacheWriteHandle

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 95 · prototype

```
bool FOpenGLProgramBinaryCache::OpenCacheWriteHandle(const FString & ProgramCacheFilenameToWrite,bool bAppendToExisting)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508075)

<a id="sym-1508104"></a>

## FOpenGLProgramBinaryCache::MarkValidContent

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 98 · prototype

```
bool FOpenGLProgramBinaryCache::MarkValidContent(int32 NumPrograms)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508076)

Комментарий исходника

```
set the file header to the current write position and program count, then flush the cache to storage.
```

<a id="sym-1508105"></a>

## FOpenGLProgramBinaryCache::CloseCacheWriteHandle

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 101 · prototype

```
bool FOpenGLProgramBinaryCache::CloseCacheWriteHandle(int32 NumProgramsAdded)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508077)

Комментарий исходника

```
finalize the current cache file, returns true if a valid file was created.
```

<a id="sym-1508106"></a>

## FOpenGLProgramBinaryCache::RequiresCaching_Internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 103 · prototype

```
bool FOpenGLProgramBinaryCache::RequiresCaching_Internal(const FOpenGLProgramKey & ProgramKey)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508083)

<a id="sym-1508107"></a>

## FOpenGLProgramBinaryCache::AddProgramBinaryDataToBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 105 · prototype

```
void FOpenGLProgramBinaryCache::AddProgramBinaryDataToBinaryCache(const FOpenGLProgramKey & ProgramKey,const FOpenGLProgramBinary & BinaryProgramData)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508079)

<a id="sym-1508108"></a>

## FOpenGLProgramBinaryCache::CheckPendingGLProgramCreateRequests_internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 107 · prototype

```
void FOpenGLProgramBinaryCache::CheckPendingGLProgramCreateRequests_internal()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508086)

<a id="sym-1508109"></a>

## FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest_internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 108 · prototype

```
bool FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest_internal(const FOpenGLProgramKey & ProgramKey)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508088)

<a id="sym-1508110"></a>

## FOpenGLProgramBinaryCache::OnShaderPipelineCacheOpened

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 111 · prototype

```
void FOpenGLProgramBinaryCache::OnShaderPipelineCacheOpened(FString const & Name,EShaderPlatform Platform,uint32 Count,const FGuid & VersionGuid,FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508069)

Комментарий исходника

```
Delegate handlers to track the ShaderPipelineCache precompile.
```

<a id="sym-1508111"></a>

## FOpenGLProgramBinaryCache::OnShaderPipelineCachePrecompilationComplete

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 112 · prototype

```
void FOpenGLProgramBinaryCache::OnShaderPipelineCachePrecompilationComplete(uint32 Count,double Seconds,const FShaderPipelineCache::FShaderCachePrecompileContext & ShaderCachePrecompileContext)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508071)

<a id="sym-1508112"></a>

## FOpenGLProgramBinaryCache::InitPrecaching

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 114 · prototype

```
void FOpenGLProgramBinaryCache::InitPrecaching()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508067)

<a id="sym-1508113"></a>

## FOpenGLProgramBinaryCache::UpdatePrecacheMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 115 · prototype

```
void FOpenGLProgramBinaryCache::UpdatePrecacheMapping()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508068)

<a id="sym-1508114"></a>

## FOpenGLProgramBinaryCache::GetOrAddFileMapping

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 118 · prototype

```
TRefCountPtr<FOpenGLProgramBinaryMapping> FOpenGLProgramBinaryCache::GetOrAddFileMapping(const FString & ProgramCacheFilename,int32 ProgramCount,int64 Offset,int64 Size)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508072)

<a id="sym-1508115"></a>

## FOpenGLProgramBinaryCache::GetProgramBinaryCacheDir

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 120 · function

```
FString FOpenGLProgramBinaryCache::GetProgramBinaryCacheDir() const
```

AST · строки 120–120

```
120 Возвращает (CachePathRoot / CacheSubDir)
```

<a id="sym-1508116"></a>

## FOpenGLProgramBinaryCache::ReadProgramFile_Internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 121 · prototype

```
bool FOpenGLProgramBinaryCache::ReadProgramFile_Internal(uint32 ProgramsToRead,int64 EndOffset,const FString & ProgramCacheFilename,FArchive & Ar)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508074)

<a id="sym-1508117"></a>

## FOpenGLProgramBinaryCache::IsBuildingCache_internal

Source/Runtime/OpenGLDrv/Private/OpenGLProgramBinaryFileCache.h, строка 142 · function

```
bool FOpenGLProgramBinaryCache::IsBuildingCache_internal() const
```

Результат определяет оператор == для левого операнда CurrentBinaryFileState и правого операнда EBinaryFileState::BuildingCacheFile.

AST · строки 142–142

```
142 Возвращает CurrentBinaryFileState == EBinaryFileState::BuildingCacheFile
```

<a id="sym-1508118"></a>

## FOpenGLRenderQuery::~FOpenGLRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 16 · function

```
FOpenGLRenderQuery::~FOpenGLRenderQuery()
```

AST · строки 16–20

```
18 Вызывает VERIFY_GL_SCOPE()
19 Вызывает ReleaseGlQuery()
```

<a id="sym-1508119"></a>

## FOpenGLRenderQuery::Link

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 22 · function

```
void FOpenGLRenderQuery::Link()
```

AST · строки 22–46

```
26 Вызывает Unlink()
28 Если (!ActiveQueries.First)
30   Вызывает check(!ActiveQueries.Last)
31   Вызывает check(Next == nullptr)
33   Записывает в ActiveQueries.First значение this
34   Записывает в Prev значение &ActiveQueries.First
36 Иначе
38   Вызывает check(ActiveQueries.Last)
39   Вызывает check(ActiveQueries.Last->Next == nullptr)
41   Записывает в ActiveQueries.Last->Next значение this
42   Записывает в Prev значение &ActiveQueries.Last->Next
45 Записывает в ActiveQueries.Last значение this
```

<a id="sym-1508120"></a>

## FOpenGLRenderQuery::Unlink

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 48 · function

```
void FOpenGLRenderQuery::Unlink()
```

AST · строки 48–79

```
50 Если (!IsLinked())
51   Завершает вызов без значения
53 Если (ActiveQueries.Last == this)
56   Если (Prev == &ActiveQueries.First)
60     Записывает в ActiveQueries.Last значение nullptr
62   Иначе
70     Записывает в ActiveQueries.Last значение reinterpret_cast<FOpenGLRenderQuery*>(reinterpret_cast<uintptr_t>(Prev) - offsetof(FOpenGLRenderQuery, Next))
74 Если (Next)
74   Записывает в Next->Prev значение Prev
75 Если (Prev)
75   Записывает в *Prev значение Next
77 Записывает в Next значение nullptr
78 Записывает в Prev значение nullptr
```

<a id="sym-1508121"></a>

## FOpenGLRenderQuery::AcquireGlQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 81 · function

```
void FOpenGLRenderQuery::AcquireGlQuery()
```

AST · строки 81–108

```
83 Вызывает VERIFY_GL_SCOPE()
85 Если (Resource != 0)
88   Завершает вызов без значения
91 Цикл с условием — while (ActiveQueries.First && ActiveQueries.Count >= GRHIMaximumInFlightQueries)
95   Вызывает ActiveQueries.First->CacheResult(true)
98 Операция — ActiveQueries.Count++
100 Если (PooledQueries[Type].Num())
102   Записывает в Resource значение PooledQueries[Type].Pop()
104 Иначе
106   Вызывает FOpenGL::GenQueries(1, &Resource)
```

<a id="sym-1508122"></a>

## FOpenGLRenderQuery::ReleaseGlQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 110 · function

```
void FOpenGLRenderQuery::ReleaseGlQuery()
```

AST · строки 110–129

```
112 Вызывает VERIFY_GL_SCOPE()
114 Если (Resource == 0)
117   Вызывает check(!IsLinked())
118   Завершает вызов без значения
121 Вызывает check(ActiveQueries.Count > 0)
122 Операция — ActiveQueries.Count--
124 Вызывает PooledQueries[Type].Add(Resource)
126 Записывает в Resource значение 0
128 Вызывает Unlink()
```

<a id="sym-1508123"></a>

## FOpenGLRenderQuery::Begin

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 131 · function

```
void FOpenGLRenderQuery::Begin()
```

AST · строки 131–155

```
133 Вызывает VERIFY_GL_SCOPE()
135 Вызывает check(!IsLinked())
136 Вызывает AcquireGlQuery()
138 Вызывает check(Resource)
140 Выбор ветви — switch(Type)
142   Ветка default
143     Вызывает checkNoEntry()
144     Выходит из ближайшего цикла или switch — break;
146   Ветка EType::Occlusion
147     Вызывает FOpenGL::BeginQuery( FOpenGL::SupportsExactOcclusionQueries() ? UGL_SAMPLES_PASSED : UGL_ANY_SAMPLES_PASSED , Resource )
153     Выходит из ближайшего цикла или switch — break;
154 Операция — ;
```

<a id="sym-1508124"></a>

## FOpenGLRenderQuery::End

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 157 · function

```
void FOpenGLRenderQuery::End(uint64 * InTarget)
```

AST · строки 157–188

```
159 Вызывает VERIFY_GL_SCOPE()
160 Вызывает AcquireGlQuery()
162 Вызывает check(Resource)
164 Выбор ветви — switch (Type)
166   Ветка EType::Occlusion
167     Вызывает check(Resource)
168     Вызывает FOpenGL::EndQuery(FOpenGL::SupportsExactOcclusionQueries() ? UGL_SAMPLES_PASSED : UGL_ANY_SAMPLES_PASSED )
172     Выходит из ближайшего цикла или switch — break;
174   Ветка EType::Timestamp
175     Вызывает FOpenGL::QueryTimestampCounter(Resource)
176     Выходит из ближайшего цикла или switch — break;
178   Ветка EType::Profiler
179     Вызывает FOpenGL::QueryTimestampCounter(Resource)
180     Выходит из ближайшего цикла или switch — break;
183 Операция — BOPCounter++
185 Записывает в Target значение InTarget
187 Вызывает Link()
```

<a id="sym-1508125"></a>

## FOpenGLRenderQuery::IsCached

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 190 · function

```
bool FOpenGLRenderQuery::IsCached()
```

AST · строки 190–193

```
192 Возвращает BOPCounter == LastCachedBOPCounter.load(std::memory_order_relaxed)
```

<a id="sym-1508126"></a>

## FOpenGLRenderQuery::CacheResult

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 195 · function

```
bool FOpenGLRenderQuery::CacheResult(bool bWait)
```

AST · строки 195–280

```
197 Вызывает VERIFY_GL_SCOPE()
199 Если (IsCached())
202   Вызывает check(!IsLinked())
203   Возвращает true
206 Вызывает check(Resource)
208 Если (!bWait)
211   Объявляет — GLuint IsAvailable = GL_FALSE;
212   Вызывает FOpenGL::GetQueryObject(Resource, FOpenGL::QM_ResultAvailable, &IsAvailable)
214   Если (IsAvailable == GL_FALSE)
217     Возвращает false
222 Выбор ветви — switch (Type)
224   Ветка default
225     Вызывает checkNoEntry()
226     Выходит из ближайшего цикла или switch — break;
228   Ветка EType::Occlusion
230     Объявляет — GLuint Result32 = 0;
231     Вызывает FOpenGL::GetQueryObject(Resource, FOpenGL::QM_Result, &Result32)
232     Вызывает SetResult(Result32 * (FOpenGL::SupportsExactOcclusionQueries() ? 1 : 500000))
234     Выходит из ближайшего цикла или switch — break;
236   Ветка EType::Timestamp
238     Объявляет — GLuint64 Value = 0;
239     Вызывает FOpenGL::GetQueryObject(Resource, FOpenGL::QM_Result, &Value)
242     Вызывает SetResult(Value / 1000)
244     Выходит из ближайшего цикла или switch — break;
246   Ветка EType::Profiler
248     Объявляет — FOpenGLDynamicRHI& RHI = FOpenGLDynamicRHI::Get();
253     Если (FOpenGL::TimerQueryDisjoint())
255       Цикл — for (FOpenGLRenderQuery* Other = this; Other; Other = Other->Next)
257         Если (Other->Type == EType::Profiler)
259           Вызывает Other->SetResult(RHI.Profiler.ResolveQuery(0, Other->Target, true))
262           Вызывает RHI.Profiler.QueryPool.Push(Other)
266     Иначе
268       Объявляет — GLuint64 Value;
269       Вызывает FOpenGL::GetQueryObject(Resource, FOpenGL::QM_Result, &Value)
270       Вызывает SetResult(RHI.Profiler.ResolveQuery(Value, Target, false))
273       Вызывает RHI.Profiler.QueryPool.Push(this)
276     Выходит из ближайшего цикла или switch — break;
279 Возвращает true
```

<a id="sym-1508127"></a>

## FOpenGLRenderQuery::SetResult

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 282 · function

```
void FOpenGLRenderQuery::SetResult(uint64 Value)
```

AST · строки 282–294

```
284 Если (Target)
286   Записывает в *Target значение Value
287   Записывает в Target значение nullptr
290 Записывает в Result значение Value
291 Вызывает ReleaseGlQuery()
293 Вызывает LastCachedBOPCounter.store(BOPCounter, std::memory_order_release)
```

<a id="sym-1508128"></a>

## FOpenGLRenderQuery_RHI::GetResult

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 296 · function

```
bool FOpenGLRenderQuery_RHI::GetResult(bool bWait,uint64 & OutResult)
```

AST · строки 296–336

```
298 Если (TOPCounter == LastCachedBOPCounter.load(std::memory_order_acquire))
301   Вызывает check(!IsLinked())
302   Записывает в OutResult значение FOpenGLRenderQuery::GetResult()
303   Возвращает true
306 Если (!bWait)
312   Записывает в OutResult значение 0
313   Возвращает false
316 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
322 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate&) { // Fetch the query result if it hasn't arrived yet... CacheResult(true); })
329 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
331 Вызывает checkf(TOPCounter == LastCachedBOPCounter, TEXT("Attempting to get data from an RHI render query which was never issued."))
332 Вызывает check(!IsLinked())
334 Записывает в OutResult значение FOpenGLRenderQuery::GetResult()
335 Возвращает true
```

<a id="sym-1508129"></a>

## FOpenGLRenderQuery_RHI::GetResult::__anonc8a2c2ee0102

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 323 · function

```
FOpenGLRenderQuery_RHI::GetResult::__anonc8a2c2ee0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 323–326

```
322 Захват лямбды — [this]
325 Вызывает CacheResult(true)
```

<a id="sym-1508130"></a>

## FOpenGLRenderQuery::PollQueryResults

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 338 · function

```
bool FOpenGLRenderQuery::PollQueryResults(FOpenGLRenderQuery * TargetQuery)
```

AST · строки 338–373

```
340 Если (!PlatformOpenGLThreadHasRenderingContext())
343   Возвращает false
346 Если (TargetQuery && TargetQuery->IsCached())
348   Возвращает true
351 Если (ActiveQueries.First)
353   Вызывает TRACE_CPUPROFILER_EVENT_SCOPE(PollQueryResults)
355   Тело цикла — do
357     Объявляет — FOpenGLRenderQuery* Current = ActiveQueries.First;
358     Если (!Current->CacheResult(/*bWait = */ false))
361       Возвращает false
364     Если (Current == TargetQuery)
366       Возвращает true
355   Условие продолжения — (ActiveQueries.First)
372 Возвращает TargetQuery == nullptr
```

<a id="sym-1508131"></a>

## FOpenGLRenderQuery::Cleanup

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 375 · function

```
void FOpenGLRenderQuery::Cleanup()
```

AST · строки 375–389

```
377 Вызывает VERIFY_GL_SCOPE()
378 Вызывает check(ActiveQueries.Count == 0)
380 Перебор — for (auto& Array : PooledQueries)
382   Перебор — for (GLuint Resource : Array)
384     Вызывает FOpenGL::DeleteQueries(1, &Resource)
387   Вызывает Array.Reset()
```

<a id="sym-1508132"></a>

## FOpenGLDynamicRHI::RHICreateRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 391 · function

```
FRenderQueryRHIRef FOpenGLDynamicRHI::RHICreateRenderQuery(ERenderQueryType QueryType)
```

AST · строки 391–400

```
393 Вызывает check(QueryType == RQT_Occlusion || QueryType == RQT_AbsoluteTime)
394 Если (QueryType == RQT_AbsoluteTime && FOpenGL::SupportsTimestampQueries() == false)
396   Возвращает nullptr
399 Возвращает new FOpenGLRenderQuery_RHI(QueryType)
```

<a id="sym-1508133"></a>

## FOpenGLDynamicRHI::RHIBeginRenderQuery_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 402 · function

```
void FOpenGLDynamicRHI::RHIBeginRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 402–408

```
404 Если (!RenderQuery)
405   Завершает вызов без значения
407 Вызывает FDynamicRHI::RHIBeginRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1508134"></a>

## FOpenGLDynamicRHI::RHIEndRenderQuery_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 410 · function

```
void FOpenGLDynamicRHI::RHIEndRenderQuery_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIRenderQuery * RenderQuery)
```

AST · строки 410–417

```
412 Если (!RenderQuery)
413   Завершает вызов без значения
415 Вызывает ResourceCast(RenderQuery)->End_TopOfPipe()
416 Вызывает FDynamicRHI::RHIEndRenderQuery_TopOfPipe(RHICmdList, RenderQuery)
```

<a id="sym-1508135"></a>

## FOpenGLDynamicRHI::RHIBeginRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 419 · function

```
void FOpenGLDynamicRHI::RHIBeginRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 419–422

```
421 Вызывает ResourceCast(RenderQuery)->Begin()
```

<a id="sym-1508136"></a>

## FOpenGLDynamicRHI::RHIEndRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 424 · function

```
void FOpenGLDynamicRHI::RHIEndRenderQuery(FRHIRenderQuery * RenderQuery)
```

AST · строки 424–428

```
426 Объявляет — FOpenGLRenderQuery_RHI* Query = ResourceCast(RenderQuery);
427 Вызывает Query->End()
```

<a id="sym-1508137"></a>

## FOpenGLDynamicRHI::RHIGetRenderQueryResult

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 430 · function

```
bool FOpenGLDynamicRHI::RHIGetRenderQueryResult(FRHIRenderQuery * QueryRHI,uint64 & OutResult,bool bWait,uint32 GPUIndex)
```

AST · строки 430–440

```
432 Если (!QueryRHI)
434   Записывает в OutResult значение 0
435   Возвращает true
438 Объявляет — FOpenGLRenderQuery_RHI* Query = ResourceCast(QueryRHI);
439 Возвращает Query->GetResult(bWait, OutResult)
```

<a id="sym-1508138"></a>

## FOpenGLEventQuery::IssueEvent

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 442 · function

```
void FOpenGLEventQuery::IssueEvent()
```

AST · строки 442–454

```
444 Вызывает VERIFY_GL_SCOPE()
445 Если (Sync)
447   Вызывает FOpenGL::DeleteSync(Sync)
448   Записывает в Sync значение UGLsync()
450 Записывает в Sync значение FOpenGL::FenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0)
451 Вызывает FOpenGL::Flush()
453 Вызывает checkSlow(FOpenGL::IsSync(Sync))
```

<a id="sym-1508139"></a>

## FOpenGLEventQuery::WaitForCompletion

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 456 · function

```
void FOpenGLEventQuery::WaitForCompletion()
```

AST · строки 456–486

```
458 Вызывает VERIFY_GL_SCOPE()
460 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FOpenGLEventQuery_WaitForCompletion)
462 Вызывает checkSlow(FOpenGL::IsSync(Sync))
465 Объявляет — FOpenGL::EFenceResult Status = FOpenGL::ClientWaitSync( Sync, 0, 500*1000*1000);
467 Выбор ветви — switch (Status)
469   Ветка FOpenGL::FR_AlreadySignaled
470   Ветка FOpenGL::FR_ConditionSatisfied
471     Выходит из ближайшего цикла или switch — break;
473   Ветка FOpenGL::FR_TimeoutExpired
474     Вызывает UE_LOGF(LogRHI, Log, "Timed out while waiting for GPU to catch up. (500 ms)")
475     Выходит из ближайшего цикла или switch — break;
477   Ветка FOpenGL::FR_WaitFailed
478     Вызывает UE_LOGF(LogRHI, Log, "Wait on GPU failed in driver")
479     Выходит из ближайшего цикла или switch — break;
481   Ветка default
482     Вызывает UE_LOGF(LogRHI, Log, "Unknown error while waiting on GPU")
483     Вызывает check(0)
484     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1508140"></a>

## FOpenGLEventQuery::FOpenGLEventQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 488 · function

```
FOpenGLEventQuery::FOpenGLEventQuery()
```

AST · строки 488–496

```
490 Вызывает VERIFY_GL_SCOPE()
493 Вызывает IssueEvent()
495 Вызывает check(FOpenGL::IsSync(Sync))
```

<a id="sym-1508141"></a>

## FOpenGLEventQuery::~FOpenGLEventQuery

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 498 · function

```
FOpenGLEventQuery::~FOpenGLEventQuery()
```

AST · строки 498–502

```
500 Вызывает VERIFY_GL_SCOPE()
501 Вызывает FOpenGL::DeleteSync(Sync)
```

<a id="sym-1508142"></a>

## FOpenGLGPUFence::FOpenGLGPUFence

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 506 · function

```
FOpenGLGPUFence::FOpenGLGPUFence(FName InName)
```

AST · строки 506–509

```
507 Инициализирует — : FRHIGPUFence(InName)
508 Пустое тело функции.
```

<a id="sym-1508143"></a>

## FOpenGLGPUFence::Clear

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 511 · function

```
void FOpenGLGPUFence::Clear()
```

Выполняет присваивание Event из nullptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 511–514

```
513 Записывает в Event значение nullptr
```

<a id="sym-1508144"></a>

## FOpenGLGPUFence::Poll

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 516 · function

```
bool FOpenGLGPUFence::Poll() const
```

AST · строки 516–519

```
518 Возвращает Event && Event->IsComplete()
```

<a id="sym-1508145"></a>

## FOpenGLGPUFence::Wait

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 521 · function

```
void FOpenGLGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

AST · строки 521–543

```
523 Если (Event && !Event->IsComplete())
532   Вызывает RHICmdList.EnqueueLambda([Event = Event](FRHICommandListImmediate&) { if (!Event->IsComplete()) { PollFencesUntil(Event); } })
539   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::DispatchToRHIThread)
541   Вызывает Event->Wait()
```

<a id="sym-1508146"></a>

## FOpenGLGPUFence::Wait::__anonc8a2c2ee0202

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 533 · function

```
FOpenGLGPUFence::Wait::__anonc8a2c2ee0202(FRHICommandListImmediate&)
```

Лямбда AST · строки 533–538

```
532 Захват лямбды — [Event = Event]
534 Если (!Event->IsComplete())
536   Вызывает PollFencesUntil(Event)
```

<a id="sym-1508147"></a>

## FOpenGLGPUFence::PollFencesUntil

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 545 · function

```
void FOpenGLGPUFence::PollFencesUntil(FGraphEvent * Target)
```

AST · строки 545–594

```
547 Если (!PlatformOpenGLThreadHasRenderingContext() && !Target)
550   Завершает вызов без значения
553 Вызывает VERIFY_GL_SCOPE()
555 Цикл с условием — while (FGLSync* Sync = ActiveSyncs.Peek())
557   Объявляет — bool const bTarget = Sync->Event == Target;
560   Объявляет — uint64 const Timeout = bTarget ? 0xffffffff'ffffffff : 0;
562   Выбор ветви — switch (FOpenGL::ClientWaitSync(Sync->GLSync, 0, Timeout))
564     Ветка FOpenGL::FR_AlreadySignaled
565     Ветка FOpenGL::FR_ConditionSatisfied
566       Выходит из ближайшего цикла или switch — break;
568     Ветка FOpenGL::FR_TimeoutExpired
569       Завершает вызов без значения
571     Ветка default
572       Вызывает checkNoEntry()
573       Операция — [[fallthrough]];
574     Ветка FOpenGL::FR_WaitFailed
576       Вызывает UE_LOGF(LogOpenGL, Fatal, "Waiting on FGLSync fence 0x%p failed.", Sync)
577       Завершает вызов без значения
581   Вызывает Sync->Event->DispatchSubsequents()
582   Вызывает FOpenGL::DeleteSync(Sync->GLSync)
584   Вызывает ActiveSyncs.Pop()
586   Если (bTarget)
589     Завершает вызов без значения
593 Вызывает checkf(!Target, TEXT("Attempt to poll for a specific fence, but it was not found in the queue."))
```

<a id="sym-1508148"></a>

## FOpenGLGPUFence::WriteGPUFence_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 596 · function

```
void FOpenGLGPUFence::WriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList)
```

AST · строки 596–607

```
598 Записывает в Event значение FGraphEvent::CreateGraphEvent()
600 Вызывает RHICmdList.EnqueueLambda([Event = Event](FRHICommandListBase&) mutable { VERIFY_GL_SCOPE(); UGLsync Fence = FOpenGL::FenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0); ActiveSyncs.Enqueue(FGLSync(MoveTemp(Event), Fence)); })
```

<a id="sym-1508149"></a>

## FOpenGLGPUFence::WriteGPUFence_TopOfPipe::__anonc8a2c2ee0302

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 601 · function

```
FOpenGLGPUFence::WriteGPUFence_TopOfPipe::__anonc8a2c2ee0302(FRHICommandListBase&)
```

Лямбда AST · строки 601–606

```
600 Захват лямбды — [Event = Event]
602 Вызывает VERIFY_GL_SCOPE()
604 Объявляет — UGLsync Fence = FOpenGL::FenceSync(GL_SYNC_GPU_COMMANDS_COMPLETE, 0);
605 Вызывает ActiveSyncs.Enqueue(FGLSync(MoveTemp(Event), Fence))
```

<a id="sym-1508150"></a>

## FOpenGLDynamicRHI::RHIWriteGPUFence_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 609 · function

```
void FOpenGLDynamicRHI::RHIWriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList,FRHIGPUFence * FenceRHI)
```

AST · строки 609–612

```
611 Вызывает ResourceCast(FenceRHI)->WriteGPUFence_TopOfPipe(RHICmdList)
```

<a id="sym-1508151"></a>

## FOpenGLDynamicRHI::RHIWriteGPUFence

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 614 · function

```
void FOpenGLDynamicRHI::RHIWriteGPUFence(FRHIGPUFence * FenceRHI)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 614–617

```
616 Вызывает checkNoEntry()
```

<a id="sym-1508152"></a>

## FOpenGLDynamicRHI::RHICreateGPUFence

Source/Runtime/OpenGLDrv/Private/OpenGLQuery.cpp, строка 619 · function

```
FGPUFenceRHIRef FOpenGLDynamicRHI::RHICreateGPUFence(const FName & Name)
```

AST · строки 619–622

```
621 Возвращает new FOpenGLGPUFence(Name)
```

<a id="sym-1508153"></a>

## FOpenGLFramebufferKey::FOpenGLFramebufferKey

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 40 · function

```
FOpenGLFramebufferKey::FOpenGLFramebufferKey(uint32 InNumRenderTargets,FOpenGLTexture ** InRenderTargets,const uint32 * InRenderTargetArrayIndices,const uint32 * InRenderTargetMipmapLevels,FOpenGLTexture * InDepthStencilTarget,FExclusiveDepthStencil DepthStencilAccess,int32 InNumRenderingSamples)
```

AST · строки 40–67

```
49 Инициализирует — : DepthStencilTarget(InDepthStencilTarget) , DepthStencilAccessIndex(DepthStencilAccess.GetIndex()) , NumRenderingSamples(InNumRenderingSamples)
53 Объявляет — uint32 RenderTargetIndex;
54 Цикл — for( RenderTargetIndex = 0; RenderTargetIndex < InNumRenderTargets; ++RenderTargetIndex )
56   Вызывает FMemory::Memzero(RenderTargets[RenderTargetIndex])
57   Записывает в RenderTargets[RenderTargetIndex].Texture значение InRenderTargets ? InRenderTargets[RenderTargetIndex] : nullptr
58   Записывает в RenderTargets[RenderTargetIndex].Resource значение (InRenderTargets && InRenderTargets[RenderTargetIndex]) ? InRenderTargets[RenderTargetIndex]->GetResource() : 0
59   Записывает в RenderTargets[RenderTargetIndex].MipmapLevel значение InRenderTargetMipmapLevels[RenderTargetIndex]
60   Записывает в RenderTargets[RenderTargetIndex].ArrayIndex значение (InRenderTargetArrayIndices == NULL || InRenderTargetArrayIndices[RenderTargetIndex] == -1) ? ALL_SLICES : InRenderTargetArrayIndices[RenderTargetIndex]
62 Цикл — for( ; RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex )
64   Вызывает FMemory::Memzero(RenderTargets[RenderTargetIndex])
65   Записывает в RenderTargets[RenderTargetIndex].ArrayIndex значение ALL_SLICES
```

<a id="sym-1508154"></a>

## operator ==

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 74 · function

```
bool operator ==(const FOpenGLFramebufferKey & A,const FOpenGLFramebufferKey & B)
```

AST · строки 74–81

```
76 Возвращает !FMemory::Memcmp(A.RenderTargets, B.RenderTargets, sizeof(A.RenderTargets) ) && A.DepthStencilTarget == B.DepthStencilTarget && A.DepthStencilAccessIndex == B.DepthStencilAccessIndex && A.NumRenderingSamples == B.NumRenderingSamples
```

<a id="sym-1508155"></a>

## GetTypeHash

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 88 · function

```
uint32 GetTypeHash(const FOpenGLFramebufferKey & Key)
```

AST · строки 88–91

```
90 Возвращает FCrc::MemCrc_DEPRECATED(Key.RenderTargets, sizeof(Key.RenderTargets)) ^ GetTypeHash(Key.DepthStencilTarget) ^ GetTypeHash(Key.DepthStencilAccessIndex) ^ GetTypeHash(Key.NumRenderingSamples)
```

<a id="sym-1508156"></a>

## FOpenGLFramebufferKey::GetRenderTarget

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 93 · function

```
const FOpenGLTexture * FOpenGLFramebufferKey::GetRenderTarget(int32 Index) const
```

AST · строки 93–93

```
93 Возвращает RenderTargets[Index].Texture
```

<a id="sym-1508157"></a>

## FOpenGLFramebufferKey::GetDepthStencilTarget

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 94 · function

```
const FOpenGLTexture * FOpenGLFramebufferKey::GetDepthStencilTarget(void) const
```

AST · строки 94–94

```
94 Возвращает DepthStencilTarget
```

<a id="sym-1508158"></a>

## FOpenGLFramebufferKey::GetNumRenderingSamples

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 95 · function

```
int32 FOpenGLFramebufferKey::GetNumRenderingSamples(void) const
```

AST · строки 95–95

```
95 Возвращает NumRenderingSamples
```

<a id="sym-1508159"></a>

## ConditionallyAllocateRenderbufferStorage

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 105 · function

```
void ConditionallyAllocateRenderbufferStorage(FOpenGLTexture & RenderTarget)
```

AST · строки 105–124

```
107 Если (RenderTarget.bMultisampleRenderbuffer && RenderTarget.GetAllocatedStorageForMip(0,0) == false)
110   Вызывает check(RenderTarget.IsMultisampled())
111   Вызывает check(RenderTarget.Target == GL_RENDERBUFFER)
113   Объявляет — GLuint TextureID = RenderTarget.GetRawResourceName();
114   Объявляет — const FRHITextureDesc& Desc = RenderTarget.GetDesc();
115   Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[Desc.Format];
116   Объявляет — const bool bSRGB = EnumHasAnyFlags(Desc.Flags, TexCreate_SRGB);
118   Вызывает glBindRenderbuffer(GL_RENDERBUFFER, TextureID)
119   Вызывает FOpenGL::RenderbufferStorageMultisample(GL_RENDERBUFFER, Desc.NumSamples, GLFormat.InternalFormat[bSRGB], Desc.Extent.X, Desc.Extent.Y)
120   Вызывает glBindRenderbuffer(GL_RENDERBUFFER, 0)
122   Вызывает RenderTarget.SetAllocatedStorage(true)
```

<a id="sym-1508160"></a>

## GetOpenGLFramebufferCache

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 129 · function

```
FOpenGLFramebufferCache & GetOpenGLFramebufferCache()
```

Границы Ctags · строки 129–133

```
131 Объявляет — static FOpenGLFramebufferCache OpenGLFramebufferCache;
132 Возвращает OpenGLFramebufferCache
```

<a id="sym-1508161"></a>

## FOpenGLDynamicRHI::GetOpenGLFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 135 · function

```
GLuint FOpenGLDynamicRHI::GetOpenGLFramebuffer(uint32 NumSimultaneousRenderTargets,FOpenGLTexture ** RenderTargets,const uint32 * ArrayIndices,const uint32 * MipmapLevels,FOpenGLTexture * DepthStencilTarget)
```

AST · строки 135–139

```
137 Объявляет — const int32 NumRenderingSamples = 1;
138 Возвращает GetOpenGLFramebuffer(NumSimultaneousRenderTargets, RenderTargets, ArrayIndices, MipmapLevels, DepthStencilTarget, FExclusiveDepthStencil(), NumRenderingSamples)
```

<a id="sym-1508162"></a>

## FOpenGLDynamicRHI::GetOpenGLFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 141 · function

```
GLuint FOpenGLDynamicRHI::GetOpenGLFramebuffer(uint32 NumSimultaneousRenderTargets,FOpenGLTexture ** RenderTargets,const uint32 * ArrayIndices,const uint32 * MipmapLevels,FOpenGLTexture * DepthStencilTarget,FExclusiveDepthStencil DepthStencilAccess,int32 NumRenderingSamples)
```

AST с фрагментами · строки 141–373

```
143 Вызывает VERIFY_GL_SCOPE()
145 Вызывает check( NumSimultaneousRenderTargets <= MaxSimultaneousRenderTargets )
147 Объявляет — uint32 FramebufferRet = GetOpenGLFramebufferCache().FindRef(FOpenGLFramebufferKey(NumSimultaneousRenderTargets, RenderTargets, ArrayIndices, MipmapLevels, DepthStencilTarget, DepthStencilAccess, NumRenderingSamples));
148 Если ( FramebufferRet > 0 )
151   Возвращает FramebufferRet-1
154 Объявляет — const bool bRenderTargetsDefined = (RenderTargets != nullptr) && RenderTargets[0];
157 Если (NumSimultaneousRenderTargets > 0 && bRenderTargetsDefined && RenderTargets[0]->GetResource() == GL_NONE)
160   Возвращает GL_NONE
164 Объявляет — GLuint Framebuffer;
165 Вызывает glGenFramebuffers(1, &Framebuffer)
166 Вызывает VERIFY_GL(glGenFramebuffer)
167 Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Framebuffer)
168 Вызывает VERIFY_GL(glBindFramebuffer)
170 Объявляет — static const auto CVarMobileMultiView = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("vr.MobileMultiView"));
175 Объявляет — const bool bValidMultiViewDepthTarget = !DepthStencilTarget || DepthStencilTarget->Target == GL_TEXTURE_2D_ARRAY;
176 Объявляет — const bool bUsingArrayTextures = (bRenderTargetsDefined) ? (RenderTargets[0]->Target == GL_TEXTURE_2D_ARRAY && bValidMultiViewDepthTarget) : false;
177 Объявляет — const bool bMultiViewCVar = CVarMobileMultiView && CVarMobileMultiView->GetValueOnAnyThread() != 0;
179 Если (bUsingArrayTextures && FOpenGL::SupportsMobileMultiView() && bMultiViewCVar)
181   Объявляет — FOpenGLTexture* const RenderTarget = RenderTargets[0];
182   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, 0)
183   Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, Framebuffer)
185   Если (NumRenderingSamples > 1)
187     Вызывает FOpenGL::FramebufferTextureMultisampleMultiviewOVR(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, RenderTarget->GetResource(), 0, NumRenderingSamples, 0, 2)
188     Вызывает VERIFY_GL(glFramebufferTextureMultisampleMultiviewOVR)
190     Если (DepthStencilTarget)
192       Вызывает FOpenGL::FramebufferTextureMultisampleMultiviewOVR(GL_DRAW_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, DepthStencilTarget->GetResource(), 0, NumRenderingSamples, 0, 2)
193       Вызывает VERIFY_GL(glFramebufferTextureMultisampleMultiviewOVR)
196   Иначе
198     Вызывает FOpenGL::FramebufferTextureMultiviewOVR(GL_DRAW_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, RenderTarget->GetResource(), 0, 0, 2)
199     Вызывает VERIFY_GL(glFramebufferTextureMultiviewOVR)
201     Если (DepthStencilTarget)
203       Вызывает FOpenGL::FramebufferTextureMultiviewOVR(GL_DRAW_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, DepthStencilTarget->GetResource(), 0, 0, 2)
204       Вызывает VERIFY_GL(glFramebufferTextureMultiviewOVR)
208   Вызывает FOpenGL::CheckFrameBuffer()
210   Вызывает FOpenGL::ReadBuffer(GL_NONE)
211   Вызывает FOpenGL::DrawBuffer(GL_COLOR_ATTACHMENT0)
213   Вызывает GetOpenGLFramebufferCache().Add(FOpenGLFramebufferKey(NumSimultaneousRenderTargets, RenderTargets, ArrayIndices, MipmapLevels, DepthStencilTarget, DepthStencilAccess, NumRenderingSamples), Framebuffer + 1)
215   Возвращает Framebuffer
218 Объявляет — int32 FirstNonzeroRenderTarget = -1;
219 Цикл — for (int32 RenderTargetIndex = NumSimultaneousRenderTargets - 1; RenderTargetIndex >= 0 && bRenderTargetsDefined; --RenderTargetIndex)
221   Объявляет — FOpenGLTexture* RenderTarget = RenderTargets[RenderTargetIndex];
222   Если (!RenderTarget)
224     Переходит к следующей итерации — continue;
227   Если (ArrayIndices == NULL || ArrayIndices[RenderTargetIndex] == -1)
230     Выбор ветви — switch (RenderTarget->Target)
232       Ветка GL_RENDERBUFFER
235         Вызывает ConditionallyAllocateRenderbufferStorage(*RenderTarget)
236         Вызывает glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, GL_RENDERBUFFER, RenderTarget->GetResource())
237         Выходит из ближайшего цикла или switch — break;
239       Ветка GL_TEXTURE_2D
240       Ветка GL_TEXTURE_EXTERNAL_OES
241       Ветка GL_TEXTURE_2D_MULTISAMPLE
243         Если (NumRenderingSamples > 1)
246           Вызывает FOpenGL::FramebufferTexture2DMultisample(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->Target, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex], NumRenderingSamples)
248         Иначе
250           Вызывает FOpenGL::FramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->Target, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex])
252         Выходит из ближайшего цикла или switch — break;
254       Ветка GL_TEXTURE_3D
255       Ветка GL_TEXTURE_2D_ARRAY
256       Ветка GL_TEXTURE_CUBE_MAP
257       Ветка GL_TEXTURE_CUBE_MAP_ARRAY
258         Вызывает FOpenGL::FramebufferTexture(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex])
259         Выходит из ближайшего цикла или switch — break;
260       Ветка default
261         Вызывает FOpenGL::FramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, GL_RENDERBUFFER, RenderTarget->GetResource())
262         Выходит из ближайшего цикла или switch — break;
265   Иначе
268     Выбор ветви — switch( RenderTarget->Target )
270       Ветка GL_RENDERBUFFER
272         Вызывает check(ArrayIndices[RenderTargetIndex] == 0)
274         Вызывает ConditionallyAllocateRenderbufferStorage(*RenderTarget)
275         Вызывает glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, GL_RENDERBUFFER, RenderTarget->GetResource())
276         Выходит из ближайшего цикла или switch — break;
278       Ветка GL_TEXTURE_2D
279       Ветка GL_TEXTURE_EXTERNAL_OES
280       Ветка GL_TEXTURE_2D_MULTISAMPLE
282         Вызывает check(ArrayIndices[RenderTargetIndex] == 0)
283         Если (NumRenderingSamples > 1)
286           Вызывает FOpenGL::FramebufferTexture2DMultisample(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->Target, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex], NumRenderingSamples)
288         Иначе
290           Вызывает FOpenGL::FramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->Target, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex])
292         Выходит из ближайшего цикла или switch — break;
294       Ветка GL_TEXTURE_3D
295         Вызывает FOpenGL::FramebufferTexture3D(GL_FRAMEBUFFER,GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->Target, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex], ArrayIndices[RenderTargetIndex])
296         Выходит из ближайшего цикла или switch — break;
297       Ветка GL_TEXTURE_CUBE_MAP
298         Вызывает check( ArrayIndices[RenderTargetIndex] < 6)
299         Вызывает FOpenGL::FramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, GL_TEXTURE_CUBE_MAP_POSITIVE_X + ArrayIndices[RenderTargetIndex], RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex])
300         Выходит из ближайшего цикла или switch — break;
301       Ветка GL_TEXTURE_2D_ARRAY
302       Ветка GL_TEXTURE_CUBE_MAP_ARRAY
303         Вызывает FOpenGL::FramebufferTextureLayer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, RenderTarget->GetResource(), MipmapLevels[RenderTargetIndex], ArrayIndices[RenderTargetIndex])
304         Выходит из ближайшего цикла или switch — break;
305       Ветка default
306         Вызывает check( ArrayIndices[RenderTargetIndex] == 0)
307         Вызывает FOpenGL::FramebufferRenderbuffer(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0 + RenderTargetIndex, GL_RENDERBUFFER, RenderTarget->GetResource())
308         Выходит из ближайшего цикла или switch — break;
311   Записывает в FirstNonzeroRenderTarget значение RenderTargetIndex
314 Если (DepthStencilTarget)
316   Выбор ветви — switch (DepthStencilTarget->Target)
318     Ветка GL_TEXTURE_2D
319     Ветка GL_TEXTURE_EXTERNAL_OES
320     Ветка GL_TEXTURE_2D_MULTISAMPLE
322       Вызывает FOpenGL::FramebufferTexture2D(GL_FRAMEBUFFER, DepthStencilTarget->Attachment, DepthStencilTarget->Target, DepthStencilTarget->GetResource(), 0)
323       Выходит из ближайшего цикла или switch — break;
325     Ветка GL_RENDERBUFFER
328       Вызывает ConditionallyAllocateRenderbufferStorage(*DepthStencilTarget)
329       Вызывает glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_DEPTH_ATTACHMENT, GL_RENDERBUFFER, DepthStencilTarget->GetResource())
330       Вызывает glFramebufferRenderbuffer(GL_FRAMEBUFFER, GL_STENCIL_ATTACHMENT, GL_RENDERBUFFER, DepthStencilTarget->GetResource())
331       Вызывает VERIFY_GL(glFramebufferRenderbuffer)
332       Выходит из ближайшего цикла или switch — break;
334     Ветка GL_TEXTURE_3D
335     Ветка GL_TEXTURE_2D_ARRAY
336     Ветка GL_TEXTURE_CUBE_MAP
337     Ветка GL_TEXTURE_CUBE_MAP_ARRAY
338       Вызывает FOpenGL::FramebufferTexture(GL_FRAMEBUFFER, DepthStencilTarget->Attachment, DepthStencilTarget->GetResource(), 0)
339       Выходит из ближайшего цикла или switch — break;
340     Ветка default
341       Вызывает FOpenGL::FramebufferRenderbuffer(GL_FRAMEBUFFER, DepthStencilTarget->Attachment, GL_RENDERBUFFER, DepthStencilTarget->GetResource())
342       Выходит из ближайшего цикла или switch — break;
346 Если (FirstNonzeroRenderTarget != -1)
348   Вызывает FOpenGL::ReadBuffer(GL_COLOR_ATTACHMENT0 + FirstNonzeroRenderTarget)
349   Вызывает FOpenGL::DrawBuffer(GL_COLOR_ATTACHMENT0 + FirstNonzeroRenderTarget)
351 Иначе
353   Вызывает FOpenGL::ReadBuffer(GL_NONE)
354   Вызывает FOpenGL::DrawBuffer(GL_NONE)
361 Если ( FirstNonzeroRenderTarget == -1 && !DepthStencilTarget )
363   Вызывает glDeleteFramebuffers( 1, &Framebuffer)
364   Записывает в Framebuffer значение 0
365   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Framebuffer)
368 Вызывает FOpenGL::CheckFrameBuffer()
370 Вызывает GetOpenGLFramebufferCache().Add(FOpenGLFramebufferKey(NumSimultaneousRenderTargets, RenderTargets, ArrayIndices, MipmapLevels, DepthStencilTarget, DepthStencilAccess, NumRenderingSamples), Framebuffer+1)
372 Возвращает Framebuffer
```

<a id="sym-1508163"></a>

## ReleaseOpenGLFramebuffers

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 375 · function

```
void ReleaseOpenGLFramebuffers(FRHITexture * TextureRHI)
```

AST · строки 375–418

```
377 Вызывает VERIFY_GL_SCOPE()
379 Объявляет — const FOpenGLTexture* Texture = FOpenGLDynamicRHI::ResourceCast(TextureRHI);
381 Если (Texture)
383   Цикл — for (FOpenGLFramebufferCache::TIterator It(GetOpenGLFramebufferCache()); It; ++It)
385     Объявляет — bool bPurgeFramebuffer = false;
386     Объявляет — FOpenGLFramebufferKey Key = It.Key();
388     Объявляет — const FOpenGLTexture* DepthStencilTarget = Key.GetDepthStencilTarget();
389     Если ( DepthStencilTarget && DepthStencilTarget->Target == Texture->Target && DepthStencilTarget->GetRawResourceName() == Texture->GetRawResourceName() )
391       Записывает в bPurgeFramebuffer значение true
393     Иначе
395       Цикл — for( uint32 RenderTargetIndex = 0; RenderTargetIndex < MaxSimultaneousRenderTargets; ++RenderTargetIndex )
397         Объявляет — const FOpenGLTexture* RenderTarget = Key.GetRenderTarget(RenderTargetIndex);
398         Если ( RenderTarget && RenderTarget->Target == Texture->Target && RenderTarget->GetRawResourceName() == Texture->GetRawResourceName() )
400           Записывает в bPurgeFramebuffer значение true
401           Выходит из ближайшего цикла или switch — break;
406     Если ( bPurgeFramebuffer )
408       Объявляет — GLuint FramebufferToDelete = It.Value()-1;
409       Вызывает check(FramebufferToDelete > 0)
411       Вызывает FOpenGLDynamicRHI::Get().PurgeFramebufferFromCaches( FramebufferToDelete )
412       Вызывает glDeleteFramebuffers( 1, &FramebufferToDelete )
414       Вызывает It.RemoveCurrent()
```

<a id="sym-1508164"></a>

## FOpenGLDynamicRHI::PurgeFramebufferFromCaches

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 420 · function

```
void FOpenGLDynamicRHI::PurgeFramebufferFromCaches(GLuint Framebuffer)
```

AST · строки 420–438

```
422 Вызывает VERIFY_GL_SCOPE()
424 Если (Framebuffer == PendingState.Framebuffer)
426   Записывает в PendingState.Framebuffer значение 0
427   Вызывает FMemory::Memset(PendingState.RenderTargets, 0, sizeof(PendingState.RenderTargets))
428   Вызывает FMemory::Memset(PendingState.RenderTargetMipmapLevels, 0, sizeof(PendingState.RenderTargetMipmapLevels))
429   Вызывает FMemory::Memset(PendingState.RenderTargetArrayIndex, 0, sizeof(PendingState.RenderTargetArrayIndex))
430   Записывает в PendingState.DepthStencil значение 0
431   Записывает в PendingState.bFramebufferSetupInvalid значение true
434 Если (Framebuffer == ContextState.Framebuffer)
436   Записывает в ContextState.Framebuffer значение -1
```

<a id="sym-1508165"></a>

## FOpenGLDynamicRHI::ReadSurfaceDataRaw

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 440 · function

```
void FOpenGLDynamicRHI::ReadSurfaceDataRaw(FRHITexture * TextureRHI,FIntRect Rect,TArray<uint8> & OutData,FReadSurfaceDataFlags InFlags)
```

AST с фрагментами · строки 440–735

```
442 Вызывает VERIFY_GL_SCOPE()
444 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
445 Если ( !Texture)
447   Завершает вызов без значения
450 Объявляет — GLuint FramebufferToDelete = 0;
451 Объявляет — GLuint RenderbufferToDelete = 0;
452 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[TextureRHI->GetFormat()];
454 Объявляет — bool bFloatFormat = false;
455 Объявляет — bool bUnsupportedFormat = false;
456 Объявляет — bool bDepthFormat = false;
457 Объявляет — bool bDepthStencilFormat = false;
459 Выбор ветви — switch( TextureRHI->GetFormat() )
461   Ветка PF_DepthStencil
462     Записывает в bDepthStencilFormat значение true
464   Ветка PF_ShadowDepth
465   Ветка PF_D24
466     Записывает в bDepthFormat значение true
467     Выходит из ближайшего цикла или switch — break;
469   Ветка PF_A32B32G32R32F
470   Ветка PF_FloatRGBA
471   Ветка PF_FloatRGB
472   Ветка PF_R32_FLOAT
473   Ветка PF_G16R16F
474   Ветка PF_G16R16F_FILTER
475   Ветка PF_G32R32F
476   Ветка PF_R16F
477   Ветка PF_R16F_FILTER
478   Ветка PF_FloatR11G11B10
479     Записывает в bFloatFormat значение true
480     Выходит из ближайшего цикла или switch — break;
482   Ветка PF_DXT1
483   Ветка PF_DXT3
484   Ветка PF_DXT5
485   Ветка PF_UYVY
486   Ветка PF_BC5
487   Ветка PF_PVRTC2
488   Ветка PF_PVRTC4
489   Ветка PF_ATC_RGB
490   Ветка PF_ATC_RGBA_E
491   Ветка PF_ATC_RGBA_I
492     Записывает в bUnsupportedFormat значение true
493     Выходит из ближайшего цикла или switch — break;
495   Ветка default
496     Выходит из ближайшего цикла или switch — break;
499 Если ( bUnsupportedFormat )
501   Ветка препроцессора — #if UE_BUILD_DEBUG
502     Вызывает check(0)
504   Завершает вызов без значения
507 Вызывает check( !bDepthFormat || FOpenGL::SupportsDepthStencilReadSurface() )
508 Вызывает check( !bFloatFormat || FOpenGL::SupportsFloatReadSurface() )
509 Объявляет — const GLenum Attachment = bDepthFormat ? (bDepthStencilFormat ? GL_DEPTH_STENCIL_ATTACHMENT : GL_DEPTH_ATTACHMENT) : GL_COLOR_ATTACHMENT0;
510 Объявляет — const bool bIsColorBuffer = (Texture->Attachment == GL_COLOR_ATTACHMENT0) || (Texture->Attachment == 0);
512 Объявляет — const uint32 MipmapLevel = InFlags.GetMip();
513 Объявляет — GLuint SourceFramebuffer = bIsColorBuffer ? GetOpenGLFramebuffer(1, &Texture, NULL, &MipmapLevel, NULL) : GetOpenGLFramebuffer(0, NULL, NULL, NULL, Texture);
514 Если (TextureRHI->IsMultisampled())
517   Вызывает glGenFramebuffers(1, &FramebufferToDelete)
518   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, FramebufferToDelete)
520   Объявляет — GLuint Renderbuffer = 0;
521   Вызывает glGenRenderbuffers(1, &RenderbufferToDelete)
522   Вызывает glBindRenderbuffer(GL_RENDERBUFFER, RenderbufferToDelete)
523   Вызывает glRenderbufferStorage(GL_RENDERBUFFER, GLFormat.InternalFormat[false], Texture->GetSizeX(), Texture->GetSizeY())
524   Вызывает glBindRenderbuffer(GL_RENDERBUFFER, 0)
526   Вызывает glFramebufferRenderbuffer(GL_FRAMEBUFFER, Attachment, GL_RENDERBUFFER, RenderbufferToDelete)
527   Вызывает FOpenGL::CheckFrameBuffer()
528   Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
529   Вызывает FOpenGL::BlitFramebuffer( 0, 0, Texture->GetSizeX(), Texture->GetSizeY(), 0, 0, Texture->GetSizeX(), Texture->GetSizeY(), (bDepthFormat ? (bDepthStencilFormat ? (GL_DEPTH_BUFFER_BIT | GL_STENCIL_BUFFER_BIT) : GL_DEPTH_BUFFER_BIT) : GL_COLOR_BUFFER_BIT), GL_NEAREST )
536   Записывает в SourceFramebuffer значение FramebufferToDelete
539 Объявляет — uint32 SizeX = Rect.Width();
540 Объявляет — uint32 SizeY = Rect.Height();
542 Вызывает OutData.Empty( SizeX * SizeY * sizeof(FColor) )
543 Объявляет — uint8* TargetBuffer = (uint8*)&OutData[OutData.AddUninitialized(SizeX * SizeY * sizeof(FColor))];
545 Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
546 Вызывает FOpenGL::ReadBuffer( (!bDepthFormat && !bDepthStencilFormat && !SourceFramebuffer) ? GL_BACK : Attachment)
547 Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 1)
549 Если ( bDepthFormat )
554   Объявляет — int32 DepthValueCount = SizeX * SizeY;
555   Объявляет — int32 FloatDepthDataSize = sizeof(float) * DepthValueCount;
556   Объявляет — float* FloatDepthData = (float*)FMemory::Malloc( FloatDepthDataSize );
557   Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_DEPTH_COMPONENT, GL_FLOAT, FloatDepthData )
560   Объявляет — float MinValue = FLT_MAX;
561   Объявляет — float MaxValue = FLT_MIN;
562   Объявляет — float* DataPtr = FloatDepthData;
563   Цикл — for( int32 DepthValueIndex = 0; DepthValueIndex < DepthValueCount; ++DepthValueIndex, ++DataPtr )
565     Если ( *DataPtr < MinValue )
567       Записывает в MinValue значение *DataPtr
570     Если ( *DataPtr > MaxValue )
572       Записывает в MaxValue значение *DataPtr
577   Если ( ( MinValue < 0.f ) || ( MaxValue > 1.f ) )
579     Записывает в DataPtr значение FloatDepthData
580     Объявляет — float RescaleFactor = MaxValue - MinValue;
581     Цикл — for( int32 DepthValueIndex = 0; DepthValueIndex < DepthValueCount; ++DepthValueIndex, ++DataPtr )
583       Записывает в *DataPtr значение ( *DataPtr - MinValue ) / RescaleFactor
588   Записывает в DataPtr значение FloatDepthData
589   Объявляет — uint8* TargetPtr = TargetBuffer;
590   Цикл — for( int32 DepthValueIndex = 0; DepthValueIndex < DepthValueCount; ++DepthValueIndex )
592     Объявляет — uint8 Value = FColor::QuantizeUNormFloatTo8( *DataPtr++ );
593     Записывает в *TargetPtr++ значение Value
594     Записывает в *TargetPtr++ значение Value
595     Записывает в *TargetPtr++ значение Value
596     Записывает в *TargetPtr++ значение 255
599   Вызывает FMemory::Free( FloatDepthData )
601 Иначе
601   Если ( bFloatFormat )
603     Объявляет — bool bLinearToGamma = InFlags.GetLinearToGamma();
607     Объявляет — int32 PixelComponentCount = 4 * SizeX * SizeY;
608     Объявляет — int32 FloatBGRADataSize = sizeof(float) * PixelComponentCount;
609     Объявляет — float* FloatBGRAData = (float*)FMemory::Malloc( FloatBGRADataSize );
610     Если ( FOpenGL::SupportsBGRA8888() )
612       Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_BGRA, GL_FLOAT, FloatBGRAData )
613       Объявляет — GLenum Error = glGetError();
614       Если (Error != GL_NO_ERROR)
616         Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_FLOAT, FloatBGRAData )
617         Записывает в Error значение glGetError()
618         Если (Error == GL_NO_ERROR)
620           Объявляет — float* FloatDataPtr = FloatBGRAData;
621           Объявляет — float* FloatDataPtrEnd = FloatBGRAData + PixelComponentCount;
622           Цикл с условием — while (FloatDataPtr != FloatDataPtrEnd)
624             Объявляет — float Temp = FloatDataPtr[0];
625             Записывает в FloatDataPtr[0] значение FloatDataPtr[2]
626             Записывает в FloatDataPtr[2] значение Temp
627             Обновляет FloatDataPtr операцией += с 4
632     Иначе
634       Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_FLOAT, FloatBGRAData )
637     Объявляет — float MinValue[4] = { 0.0f, 0.0f, 0.0f, 0.0f };
638     Объявляет — float MaxValue[4] = { 1.0f, 1.0f, 1.0f, 1.0f };
639     Объявляет — float* DataPtr = FloatBGRAData;
640     Цикл — for( int32 PixelComponentIndex = 0; PixelComponentIndex < PixelComponentCount; ++PixelComponentIndex, ++DataPtr )
642       Объявляет — int32 ComponentIndex = PixelComponentIndex % 4;
643       Записывает в MinValue[ComponentIndex] значение FMath::Min<float>(*DataPtr,MinValue[ComponentIndex])
644       Записывает в MaxValue[ComponentIndex] значение FMath::Max<float>(*DataPtr,MaxValue[ComponentIndex])
648     Записывает в DataPtr значение FloatBGRAData
649     Объявляет — uint8* TargetPtr = TargetBuffer;
650     Объявляет — float RescaleFactor[4] = { MaxValue[0] - MinValue[0], MaxValue[1] - MinValue[1], MaxValue[2] - MinValue[2], MaxValue[3] - MinValue[3] };
651     Цикл — for( int32 PixelIndex = 0; PixelIndex < PixelComponentCount / 4; ++PixelIndex )
653       Объявляет — float R = (DataPtr[2] - MinValue[2]) / RescaleFactor[2];
654       Объявляет — float G = (DataPtr[1] - MinValue[1]) / RescaleFactor[1];
655       Объявляет — float B = (DataPtr[0] - MinValue[0]) / RescaleFactor[0];
656       Объявляет — float A = (DataPtr[3] - MinValue[3]) / RescaleFactor[3];
658       Если ( !FOpenGL::SupportsBGRA8888() )
660         Вызывает Swap<float>( R,B )
662       Объявляет — FColor NormalizedColor = FLinearColor( R,G,B,A ).ToFColor(bLinearToGamma);
663       Вызывает FMemory::Memcpy(TargetPtr,&NormalizedColor,sizeof(FColor))
664       Обновляет DataPtr операцией += с 4
665       Обновляет TargetPtr операцией += с 4
668     Вызывает FMemory::Free( FloatBGRAData )
670 Ветка препроцессора — #if PLATFORM_ANDROID
671   Операция — else { // Flip texture data only for render targets, textures loaded from disk have Attachment set to 0 and don't need flipping. const bool bFlipTextureData = Texture->Attachment != 0; GLubyte* RGBAData = TargetBuffer
676   Если (bFlipTextureData)
679     Объявляет — const int32 PixelComponentCount = 4 * SizeX * SizeY;
680     Объявляет — const int32 RGBADataSize = sizeof(GLubyte) * PixelComponentCount;
681     Записывает в RGBAData значение (GLubyte*)FMemory::Malloc(RGBADataSize)
684   Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_UNSIGNED_BYTE, RGBAData)
686   Если (bFlipTextureData)
689     Объявляет — uint8* TargetPtr = TargetBuffer;
690     Объявляет — int32 Stride = SizeX * 4;
691     Объявляет — int32 FlipHeight = SizeY;
692     Объявляет — GLubyte* LinePtr = RGBAData + (SizeY - 1) * Stride;
694     Цикл с условием — while (FlipHeight--)
696       Объявляет — GLubyte* DataPtr = LinePtr;
697       Объявляет — int32 Pixels = SizeX;
698       Цикл с условием — while (Pixels--)
700         Записывает в TargetPtr[0] значение DataPtr[2]
701         Записывает в TargetPtr[1] значение DataPtr[1]
702         Записывает в TargetPtr[2] значение DataPtr[0]
703         Записывает в TargetPtr[3] значение DataPtr[3]
704         Обновляет DataPtr операцией += с 4
705         Обновляет TargetPtr операцией += с 4
707       Обновляет LinePtr операцией -= с Stride
710     Вызывает FMemory::Free(RGBAData)
712   Фрагмент с неоднозначным синтаксисом — }
713   Ветка препроцессора — #else
714     Операция — else { // It's a simple int format. OpenGL converts them internally to what we want. glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_BGRA, UGL_ABGR8, TargetBuffer ); }
721 Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 4)
723 Если ( FramebufferToDelete )
725   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, 0)
726   Вызывает glDeleteFramebuffers( 1, &FramebufferToDelete )
729 Если ( RenderbufferToDelete )
731   Вызывает glDeleteRenderbuffers( 1, &RenderbufferToDelete )
734 Записывает в ContextState.Framebuffer значение (GLuint)-1
```

<a id="sym-1508166"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceData

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 737 · function

```
void FOpenGLDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 737–761

```
739 Объявляет — const uint32 Size = Rect.Width() * Rect.Height();
740 Вызывает OutData.SetNumUninitialized(Size)
742 Если (!ensure(TextureRHI))
744   Вызывает FMemory::Memzero(OutData.GetData(), Size * sizeof(FColor))
745   Завершает вызов без значения
748 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
750 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, Rect, InFlags, &OutData](FRHICommandListImmediate&) { const uint32 Size = Rect.Width() * Rect.Height(); TArray<uint8> Temp; ReadSurfaceDataRaw(TextureRHI, Rect, Temp, InFlags); FMemory::Memcpy(OutData.GetData(), Temp.GetData(), Size * sizeof(FColor)); })
759 Операция — RHITHREAD_GLTRACE_BLOCKING
760 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1508167"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceData::__anoneb831b1f0102

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 751 · function

```
FOpenGLDynamicRHI::RHIReadSurfaceData::__anoneb831b1f0102(FRHICommandListImmediate&)
```

Лямбда AST · строки 751–757

```
750 Захват лямбды — [this, TextureRHI, Rect, InFlags, &OutData]
752 Объявляет — const uint32 Size = Rect.Width() * Rect.Height();
753 Объявляет — TArray<uint8> Temp;
755 Вызывает ReadSurfaceDataRaw(TextureRHI, Rect, Temp, InFlags)
756 Вызывает FMemory::Memcpy(OutData.GetData(), Temp.GetData(), Size * sizeof(FColor))
```

<a id="sym-1508168"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceData

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 763 · function

```
void FOpenGLDynamicRHI::RHIReadSurfaceData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FLinearColor> & OutData,FReadSurfaceDataFlags InFlags)
```

AST · строки 763–809

```
767 Если (!ensure(FOpenGL::SupportsFloatReadSurface()) || !ensure(TextureRHI))
769   Завершает вызов без значения
772 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
774 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, Rect, InFlags, &OutData](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGLTexture* Texture = ResourceCast(TextureRHI); if (!ensure(Texture)) { return; } // Get framebuffer for texture const uint32 MipmapLevel = InFlags.GetMip(); GLuint SourceFramebuffer = GetOpenGLFramebuffer(1, &Texture, NULL, &MipmapLevel, NULL); uint32 SizeX = Rect.Width(); uint32 SizeY = Rect.Height(); // Initialize output OutData.SetNumUninitialized(SizeX * SizeY); // Bind the framebuffer // @TODO: Do we need to worry about multisampling? glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer); FOpenGL::ReadBuffer(SourceFramebuffer == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0); // Read the float data from the buffer directly into the output data // @TODO: Do we need to support BGRA? glPixelStorei(GL_PACK_ALIGNMENT, 1); glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_FLOAT, OutData.GetData()); glPixelStorei(GL_PACK_ALIGNMENT, 4); ContextState.Framebuffer = (GLuint)-1; })
807 Операция — RHITHREAD_GLTRACE_BLOCKING
808 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1508169"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceData::__anoneb831b1f0202

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 775 · function

```
FOpenGLDynamicRHI::RHIReadSurfaceData::__anoneb831b1f0202(FRHICommandListImmediate&)
```

Лямбда AST · строки 775–806

```
774 Захват лямбды — [this, TextureRHI, Rect, InFlags, &OutData]
776 Вызывает VERIFY_GL_SCOPE()
778 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
779 Если (!ensure(Texture))
781   Завершает вызов без значения
785 Объявляет — const uint32 MipmapLevel = InFlags.GetMip();
786 Объявляет — GLuint SourceFramebuffer = GetOpenGLFramebuffer(1, &Texture, NULL, &MipmapLevel, NULL);
788 Объявляет — uint32 SizeX = Rect.Width();
789 Объявляет — uint32 SizeY = Rect.Height();
792 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
796 Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
797 Вызывает FOpenGL::ReadBuffer(SourceFramebuffer == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0)
801 Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 1)
802 Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_FLOAT, OutData.GetData())
803 Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 4)
805 Записывает в ContextState.Framebuffer значение (GLuint)-1
```

<a id="sym-1508170"></a>

## FOpenGLDynamicRHI::RHIMapStagingSurface_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 811 · function

```
void FOpenGLDynamicRHI::RHIMapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * TextureRHI,uint32 GPUIndex,FRHIGPUFence * Fence,void * & OutData,int32 & OutWidth,int32 & OutHeight)
```

AST · строки 811–832

```
814 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
816 Вызывает RHICmdList.EnqueueLambda([TextureRHI, &OutData, &OutWidth, &OutHeight](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGLTexture* Texture = ResourceCast(TextureRHI->GetTexture2D()); check(Texture); check(EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_CPUReadback)); OutWidth = Texture->GetSizeX(); OutHeight = Texture->GetSizeY(); uint32 Stride = 0; OutData = Texture->Lock( 0, 0, RLM_ReadOnly, Stride ); })
830 Операция — RHITHREAD_GLTRACE_BLOCKING
831 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1508171"></a>

## FOpenGLDynamicRHI::RHIMapStagingSurface_RenderThread::__anoneb831b1f0302

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 817 · function

```
FOpenGLDynamicRHI::RHIMapStagingSurface_RenderThread::__anoneb831b1f0302(FRHICommandListImmediate&)
```

Лямбда AST · строки 817–829

```
816 Захват лямбды — [TextureRHI, &OutData, &OutWidth, &OutHeight]
818 Вызывает VERIFY_GL_SCOPE()
820 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI->GetTexture2D());
821 Вызывает check(Texture)
822 Вызывает check(EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_CPUReadback))
824 Записывает в OutWidth значение Texture->GetSizeX()
825 Записывает в OutHeight значение Texture->GetSizeY()
827 Объявляет — uint32 Stride = 0;
828 Записывает в OutData значение Texture->Lock( 0, 0, RLM_ReadOnly, Stride )
```

<a id="sym-1508172"></a>

## FOpenGLDynamicRHI::RHIUnmapStagingSurface_RenderThread

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 834 · function

```
void FOpenGLDynamicRHI::RHIUnmapStagingSurface_RenderThread(class FRHICommandListImmediate & RHICmdList,FRHITexture * TextureRHI,uint32 GPUIndex)
```

AST · строки 834–843

```
836 Вызывает RHICmdList.EnqueueLambda([TextureRHI = TextureRHI](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGLTexture* Texture = ResourceCast(TextureRHI->GetTexture2D()); check(Texture); Texture->Unlock( 0, 0 ); })
```

<a id="sym-1508173"></a>

## FOpenGLDynamicRHI::RHIUnmapStagingSurface_RenderThread::__anoneb831b1f0402

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 837 · function

```
FOpenGLDynamicRHI::RHIUnmapStagingSurface_RenderThread::__anoneb831b1f0402(FRHICommandListImmediate&)
```

Лямбда AST · строки 837–842

```
836 Захват лямбды — [TextureRHI = TextureRHI]
838 Вызывает VERIFY_GL_SCOPE()
839 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI->GetTexture2D());
840 Вызывает check(Texture)
841 Вызывает Texture->Unlock( 0, 0 )
```

<a id="sym-1508174"></a>

## FOpenGLDynamicRHI::RHIMapStagingSurface

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 845 · function

```
void FOpenGLDynamicRHI::RHIMapStagingSurface(FRHITexture * TextureRHI,FRHIGPUFence * FenceRHI,void * & OutData,int32 & OutWidth,int32 & OutHeight,uint32 GPUIndex)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 845–849

```
848 Вызывает checkNoEntry()
```

<a id="sym-1508175"></a>

## FOpenGLDynamicRHI::RHIUnmapStagingSurface

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 851 · function

```
void FOpenGLDynamicRHI::RHIUnmapStagingSurface(FRHITexture * TextureRHI,uint32 GPUIndex)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 851–855

```
854 Вызывает checkNoEntry()
```

<a id="sym-1508176"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceFloatData

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 857 · function

```
void FOpenGLDynamicRHI::RHIReadSurfaceFloatData(FRHITexture * TextureRHI,FIntRect Rect,TArray<FFloat16Color> & OutData,ECubeFace CubeFace,int32 ArrayIndex,int32 MipIndex)
```

AST · строки 857–932

```
859 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
861 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, Rect, CubeFace, ArrayIndex, MipIndex, &OutData](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); //reading from arrays only supported on SM5 and up. check(FOpenGL::SupportsFloatReadSurface() && (ArrayIndex == 0 || GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)); FOpenGLTexture* Texture = ResourceCast(TextureRHI); check(TextureRHI->GetFormat() == PF_FloatRGBA); const uint32 MipmapLevel = MipIndex; // Temp FBO is introduced to prevent a ballooning of FBO objects, which can have a detrimental // impact on object management performance in the driver, only for CubeMapArray presently // as it is the target that really drives FBO permutations const bool bTempFBO = Texture->Target == GL_TEXTURE_CUBE_MAP_ARRAY; uint32 Index = uint32(CubeFace) + ( (Texture->Target == GL_TEXTURE_CUBE_MAP_ARRAY) ? 6 : 1) * ArrayIndex; GLuint SourceFramebuffer = 0; if (bTempFBO) { glGenFramebuffers( 1, &SourceFramebuffer); glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer); FOpenGL::FramebufferTextureLayer(UGL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, Texture->GetResource(), MipmapLevel, Index); } else { SourceFramebuffer = GetOpenGLFramebuffer(1, &Texture, &Index, &MipmapLevel, NULL); } uint32 SizeX = Rect.Width(); uint32 SizeY = Rect.Height(); OutData.SetNumUninitialized(SizeX * SizeY); glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer); FOpenGL::ReadBuffer(SourceFramebuffer == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0); glPixelStorei(GL_PACK_ALIGNMENT, 1); if (FOpenGL::GetReadHalfFloatPixelsEnum() == GL_FLOAT) { // Slow path: Some Adreno devices won't work with HALF_FLOAT ReadPixels TArray<FLinearColor> FloatData; // 4 float components per texel (RGBA) FloatData.AddUninitialized(SizeX * SizeY); FMemory::Memzero(FloatData.GetData(),SizeX * SizeY*sizeof(FLinearColor)); glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_FLOAT, FloatData.GetData()); FLinearColor* FloatDataPtr = FloatData.GetData(); for (uint32 DataIndex = 0; DataIndex < SizeX * SizeY; ++DataIndex, ++FloatDataPtr) { OutData[DataIndex] = FFloat16Color(*FloatDataPtr); } } else { glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, FOpenGL::GetReadHalfFloatPixelsEnum(), OutData.GetData()); } glPixelStorei(GL_PACK_ALIGNMENT, 4); if (bTempFBO) { glDeleteFramebuffers( 1, &SourceFramebuffer); } ContextState.Framebuffer = (GLuint)-1; })
930 Операция — RHITHREAD_GLTRACE_BLOCKING
931 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1508177"></a>

## FOpenGLDynamicRHI::RHIReadSurfaceFloatData::__anoneb831b1f0502

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 862 · function

```
FOpenGLDynamicRHI::RHIReadSurfaceFloatData::__anoneb831b1f0502(FRHICommandListImmediate&)
```

Лямбда AST · строки 862–929

```
861 Захват лямбды — [this, TextureRHI, Rect, CubeFace, ArrayIndex, MipIndex, &OutData]
863 Вызывает VERIFY_GL_SCOPE()
866 Вызывает check(FOpenGL::SupportsFloatReadSurface() && (ArrayIndex == 0 || GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5))
867 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
868 Вызывает check(TextureRHI->GetFormat() == PF_FloatRGBA)
870 Объявляет — const uint32 MipmapLevel = MipIndex;
875 Объявляет — const bool bTempFBO = Texture->Target == GL_TEXTURE_CUBE_MAP_ARRAY;
876 Объявляет — uint32 Index = uint32(CubeFace) + ( (Texture->Target == GL_TEXTURE_CUBE_MAP_ARRAY) ? 6 : 1) * ArrayIndex;
878 Объявляет — GLuint SourceFramebuffer = 0;
880 Если (bTempFBO)
882   Вызывает glGenFramebuffers( 1, &SourceFramebuffer)
884   Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
886   Вызывает FOpenGL::FramebufferTextureLayer(UGL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, Texture->GetResource(), MipmapLevel, Index)
888 Иначе
890   Записывает в SourceFramebuffer значение GetOpenGLFramebuffer(1, &Texture, &Index, &MipmapLevel, NULL)
893 Объявляет — uint32 SizeX = Rect.Width();
894 Объявляет — uint32 SizeY = Rect.Height();
896 Вызывает OutData.SetNumUninitialized(SizeX * SizeY)
898 Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
899 Вызывает FOpenGL::ReadBuffer(SourceFramebuffer == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0)
900 Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 1)
902 Если (FOpenGL::GetReadHalfFloatPixelsEnum() == GL_FLOAT)
905   Объявляет — TArray<FLinearColor> FloatData;
907   Вызывает FloatData.AddUninitialized(SizeX * SizeY)
908   Вызывает FMemory::Memzero(FloatData.GetData(),SizeX * SizeY*sizeof(FLinearColor))
909   Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, GL_FLOAT, FloatData.GetData())
910   Объявляет — FLinearColor* FloatDataPtr = FloatData.GetData();
911   Цикл — for (uint32 DataIndex = 0; DataIndex < SizeX * SizeY; ++DataIndex, ++FloatDataPtr)
913     Записывает в OutData[DataIndex] значение FFloat16Color(*FloatDataPtr)
916 Иначе
918   Вызывает glReadPixels(Rect.Min.X, Rect.Min.Y, SizeX, SizeY, GL_RGBA, FOpenGL::GetReadHalfFloatPixelsEnum(), OutData.GetData())
921 Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 4)
923 Если (bTempFBO)
925   Вызывает glDeleteFramebuffers( 1, &SourceFramebuffer)
928 Записывает в ContextState.Framebuffer значение (GLuint)-1
```

<a id="sym-1508178"></a>

## FOpenGLDynamicRHI::RHIRead3DSurfaceFloatData

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 934 · function

```
void FOpenGLDynamicRHI::RHIRead3DSurfaceFloatData(FRHITexture * TextureRHI,FIntRect Rect,FIntPoint ZMinMax,TArray<FFloat16Color> & OutData)
```

AST · строки 934–992

```
936 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
938 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, Rect, ZMinMax, &OutData](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); check( FOpenGL::SupportsFloatReadSurface() ); check( FOpenGL::SupportsTexture3D() ); check( TextureRHI->GetFormat() == PF_FloatRGBA ); FOpenGLTexture* Texture = ResourceCast(TextureRHI); uint32 SizeX = Rect.Width(); uint32 SizeY = Rect.Height(); uint32 SizeZ = ZMinMax.Y - ZMinMax.X; // Allocate the output buffer. OutData.SetNumUninitialized(SizeX * SizeY * SizeZ); // Set up the source as a temporary FBO uint32 MipmapLevel = 0; uint32 Index = 0; GLuint SourceFramebuffer = 0; glGenFramebuffers( 1, &SourceFramebuffer); glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer); // Set up the destination as a temporary texture GLuint TempTexture = 0; FOpenGL::GenTextures(1, &TempTexture); glActiveTexture( GL_TEXTURE0 ); glBindTexture( GL_TEXTURE_3D, TempTexture ); FOpenGL::TexImage3D( GL_TEXTURE_3D, 0, GL_RGBA16F, SizeX, SizeY, SizeZ, 0, GL_RGBA, GL_HALF_FLOAT, NULL ); // Copy the pixels within the specified region, minimizing the amount of data that needs to be transferred from GPU to CPU memory for ( uint32 Z=0; Z < SizeZ; ++Z ) { FOpenGL::FramebufferTextureLayer(UGL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, Texture->GetResource(), MipmapLevel, ZMinMax.X + Z); FOpenGL::ReadBuffer(SourceFramebuffer == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0); FOpenGL::CopyTexSubImage3D( GL_TEXTURE_3D, 0, 0, 0, Z, Rect.Min.X, Rect.Min.Y, SizeX, SizeY ); } // Grab the raw data from the temp texture. glPixelStorei( GL_PACK_ALIGNMENT, 1 ); FOpenGL::GetTexImage( GL_TEXTURE_3D, 0, GL_RGBA, GL_HALF_FLOAT, OutData.GetData() ); glPixelStorei( GL_PACK_ALIGNMENT, 4 ); // Clean up auto& TextureState = ContextState.Textures[0]; glBindTexture(GL_TEXTURE_3D, (TextureState.Target == GL_TEXTURE_3D) ? TextureState.Resource : 0); glActiveTexture( GL_TEXTURE0 + ContextState.ActiveTexture ); glDeleteFramebuffers( 1, &SourceFramebuffer); FOpenGL::DeleteTextures( 1, &TempTexture ); ContextState.Framebuffer = (GLuint)-1; })
990 Операция — RHITHREAD_GLTRACE_BLOCKING
991 Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
```

<a id="sym-1508179"></a>

## FOpenGLDynamicRHI::RHIRead3DSurfaceFloatData::__anoneb831b1f0602

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 939 · function

```
FOpenGLDynamicRHI::RHIRead3DSurfaceFloatData::__anoneb831b1f0602(FRHICommandListImmediate&)
```

Лямбда AST · строки 939–989

```
938 Захват лямбды — [this, TextureRHI, Rect, ZMinMax, &OutData]
940 Вызывает VERIFY_GL_SCOPE()
942 Вызывает check( FOpenGL::SupportsFloatReadSurface() )
943 Вызывает check( FOpenGL::SupportsTexture3D() )
944 Вызывает check( TextureRHI->GetFormat() == PF_FloatRGBA )
946 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
948 Объявляет — uint32 SizeX = Rect.Width();
949 Объявляет — uint32 SizeY = Rect.Height();
950 Объявляет — uint32 SizeZ = ZMinMax.Y - ZMinMax.X;
953 Вызывает OutData.SetNumUninitialized(SizeX * SizeY * SizeZ)
956 Объявляет — uint32 MipmapLevel = 0;
957 Объявляет — uint32 Index = 0;
958 Объявляет — GLuint SourceFramebuffer = 0;
959 Вызывает glGenFramebuffers( 1, &SourceFramebuffer)
960 Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
963 Объявляет — GLuint TempTexture = 0;
964 Вызывает FOpenGL::GenTextures(1, &TempTexture)
965 Вызывает glActiveTexture( GL_TEXTURE0 )
966 Вызывает glBindTexture( GL_TEXTURE_3D, TempTexture )
967 Вызывает FOpenGL::TexImage3D( GL_TEXTURE_3D, 0, GL_RGBA16F, SizeX, SizeY, SizeZ, 0, GL_RGBA, GL_HALF_FLOAT, NULL )
970 Цикл — for ( uint32 Z=0; Z < SizeZ; ++Z )
972   Вызывает FOpenGL::FramebufferTextureLayer(UGL_READ_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, Texture->GetResource(), MipmapLevel, ZMinMax.X + Z)
973   Вызывает FOpenGL::ReadBuffer(SourceFramebuffer == 0 ? GL_BACK : GL_COLOR_ATTACHMENT0)
974   Вызывает FOpenGL::CopyTexSubImage3D( GL_TEXTURE_3D, 0, 0, 0, Z, Rect.Min.X, Rect.Min.Y, SizeX, SizeY )
978 Вызывает glPixelStorei( GL_PACK_ALIGNMENT, 1 )
979 Вызывает FOpenGL::GetTexImage( GL_TEXTURE_3D, 0, GL_RGBA, GL_HALF_FLOAT, OutData.GetData() )
980 Вызывает glPixelStorei( GL_PACK_ALIGNMENT, 4 )
983 Объявляет — auto& TextureState = ContextState.Textures[0];
984 Вызывает glBindTexture(GL_TEXTURE_3D, (TextureState.Target == GL_TEXTURE_3D) ? TextureState.Resource : 0)
985 Вызывает glActiveTexture( GL_TEXTURE0 + ContextState.ActiveTexture )
986 Вызывает glDeleteFramebuffers( 1, &SourceFramebuffer)
987 Вызывает FOpenGL::DeleteTextures( 1, &TempTexture )
988 Записывает в ContextState.Framebuffer значение (GLuint)-1
```

<a id="sym-1508180"></a>

## FOpenGLDynamicRHI::BindPendingFramebuffer

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 996 · function

```
void FOpenGLDynamicRHI::BindPendingFramebuffer()
```

AST · строки 996–1027

```
998 Вызывает VERIFY_GL_SCOPE()
1000 Вызывает check((GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5) || !PendingState.bFramebufferSetupInvalid)
1002 Если (ContextState.Framebuffer != PendingState.Framebuffer)
1004   Если (PendingState.Framebuffer)
1006     Вызывает glBindFramebuffer(GL_FRAMEBUFFER, PendingState.Framebuffer)
1008     Вызывает FOpenGL::ReadBuffer( PendingState.FirstNonzeroRenderTarget >= 0 ? GL_COLOR_ATTACHMENT0 + PendingState.FirstNonzeroRenderTarget : GL_NONE)
1009     Объявляет — GLenum DrawFramebuffers[MaxSimultaneousRenderTargets];
1010     Объявляет — const GLint MaxDrawBuffers = GMaxOpenGLDrawBuffers;
1012     Цикл — for (int32 RenderTargetIndex = 0; RenderTargetIndex < MaxDrawBuffers; ++RenderTargetIndex)
1014       Записывает в DrawFramebuffers[RenderTargetIndex] значение PendingState.RenderTargets[RenderTargetIndex] ? GL_COLOR_ATTACHMENT0 + RenderTargetIndex : GL_NONE
1016     Вызывает FOpenGL::DrawBuffers(MaxDrawBuffers, DrawFramebuffers)
1018   Иначе
1020     Вызывает glBindFramebuffer(GL_FRAMEBUFFER, 0)
1021     Вызывает FOpenGL::ReadBuffer(GL_BACK)
1022     Вызывает FOpenGL::DrawBuffer(GL_BACK)
1025   Записывает в ContextState.Framebuffer значение PendingState.Framebuffer
```

<a id="sym-1508181"></a>

## SetupMultisampleRenderingInfo

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 1030 · function

```
int32 SetupMultisampleRenderingInfo(FRHISetRenderTargetsInfo & RTInfo)
```

AST · строки 1030–1050

```
1032 Если (FOpenGL::GetMaxMSAASamplesTileMem() > 1 && RTInfo.NumColorRenderTargets > 0)
1034   Объявляет — int32 NumRenderingSamples = RTInfo.ColorRenderTarget[0].Texture->GetDesc().NumSamples;
1035   Если (NumRenderingSamples > 1)
1037     Цикл — for (int32 i = 0; i < RTInfo.NumColorRenderTargets; ++i)
1039       Если (RTInfo.ColorResolveRenderTarget[i].Texture)
1041         Записывает в RTInfo.ColorRenderTarget[i].Texture значение RTInfo.ColorResolveRenderTarget[i].Texture
1045     Возвращает NumRenderingSamples
1049 Возвращает 1
```

<a id="sym-1508182"></a>

## FOpenGLDynamicRHI::RHIBeginRenderPass

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 1052 · function

```
void FOpenGLDynamicRHI::RHIBeginRenderPass(const FRHIRenderPassInfo & InInfo,const TCHAR * InName)
```

AST · строки 1052–1080

```
1054 Объявляет — FRHISetRenderTargetsInfo RTInfo;
1055 Вызывает InInfo.ConvertToRenderTargetsInfo(RTInfo)
1057 Записывает в PendingState.NumRenderingSamples значение SetupMultisampleRenderingInfo(RTInfo)
1058 Вызывает SetRenderTargetsAndClear(RTInfo)
1060 Записывает в RenderPassInfo значение InInfo
1062 Ветка препроцессора — #if PLATFORM_ANDROID
1063   Если (RenderPassInfo.SubpassHint == ESubpassHint::DeferredShadingSubpass && FOpenGL::SupportsPixelLocalStorage() && FOpenGL::SupportsShaderDepthStencilFetch())
1066     Вызывает glEnable(GL_SHADER_PIXEL_LOCAL_STORAGE_EXT)
1069   Если (FAndroidOpenGL::RequiresAdrenoTilingModeHint())
1071     Вызывает FAndroidOpenGL::EnableAdrenoTilingModeHint(FCString::Strcmp(InName, TEXT("SceneColorRendering")) == 0)
1075   Если (!ContextState.bNonCoherentFramebufferFetchEnabled)
1077     Записывает в ContextState.bNonCoherentFramebufferFetchEnabled значение FAndroidOpenGL::ResetNonCoherentFramebufferFetch()
```

<a id="sym-1508183"></a>

## FOpenGLDynamicRHI::RHIEndRenderPass

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 1082 · function

```
void FOpenGLDynamicRHI::RHIEndRenderPass()
```

AST · строки 1082–1127

```
1085 Записывает в PendingState.NumRenderingSamples значение 1
1088 Объявляет — uint32 ColorMask = 0u;
1089 Цикл — for (int32 ColorIndex = 0; ColorIndex < MaxSimultaneousRenderTargets; ++ColorIndex)
1091   Объявляет — const FRHIRenderPassInfo::FColorEntry& Entry = RenderPassInfo.ColorRenderTargets[ColorIndex];
1092   Если (!Entry.RenderTarget)
1094     Выходит из ближайшего цикла или switch — break;
1097   Если (GetStoreAction(Entry.Action) == ERenderTargetStoreAction::ENoAction)
1099     Обновляет ColorMask операцией |= с (1u << ColorIndex)
1104 Объявляет — bool bDiscardDepthStencil = false;
1105 Если (RenderPassInfo.DepthStencilRenderTarget.DepthStencilTarget)
1107   Объявляет — ERenderTargetActions DepthActions = GetDepthActions(RenderPassInfo.DepthStencilRenderTarget.Action);
1108   Записывает в bDiscardDepthStencil значение GetStoreAction(DepthActions) == ERenderTargetStoreAction::ENoAction
1111 Если (bDiscardDepthStencil || ColorMask != 0)
1113   Вызывает DiscardRenderTargets(bDiscardDepthStencil, bDiscardDepthStencil, ColorMask)
1116 Объявляет — FRHIRenderTargetView RTV(nullptr, ERenderTargetLoadAction::ENoAction);
1117 Объявляет — FRHIDepthRenderTargetView DepthRTV(nullptr, ERenderTargetLoadAction::ENoAction, ERenderTargetStoreAction::ENoAction);
1118 Вызывает SetRenderTargets(1, &RTV, &DepthRTV)
1120 Ветка препроцессора — #if PLATFORM_ANDROID
1121   Если (RenderPassInfo.SubpassHint == ESubpassHint::DeferredShadingSubpass && FOpenGL::SupportsPixelLocalStorage() && FOpenGL::SupportsShaderDepthStencilFetch())
1124     Вызывает glDisable(GL_SHADER_PIXEL_LOCAL_STORAGE_EXT)
```

<a id="sym-1508184"></a>

## FOpenGLDynamicRHI::RHINextSubpass

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 1129 · function

```
void FOpenGLDynamicRHI::RHINextSubpass()
```

AST · строки 1129–1141

```
1131 Вызывает IRHICommandContext::RHINextSubpass()
1133 Если (RenderPassInfo.SubpassHint == ESubpassHint::DepthReadSubpass || RenderPassInfo.SubpassHint == ESubpassHint::DeferredShadingSubpass)
1136   Если (ContextState.bNonCoherentFramebufferFetchEnabled)
1138     Вызывает FOpenGL::FrameBufferFetchBarrier()
```

<a id="sym-1508185"></a>

## FOpenGLDynamicRHI::RHIBeginTransitions

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 1143 · function

```
void FOpenGLDynamicRHI::RHIBeginTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1143–1145

```
1144 Пустое тело функции.
```

<a id="sym-1508186"></a>

## FOpenGLDynamicRHI::RHIEndTransitions

Source/Runtime/OpenGLDrv/Private/OpenGLRenderTarget.cpp, строка 1147 · function

```
void FOpenGLDynamicRHI::RHIEndTransitions(TArrayView<const FRHITransition * > Transitions)
```

AST · строки 1147–1149

```
1148 Пустое тело функции.
```

<a id="sym-1508187"></a>

## OpenGLBufferStats::UpdateUniformBufferStats

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 57 · prototype

```
void OpenGLBufferStats::UpdateUniformBufferStats(int64 BufferSize,bool bAllocating)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508761)

<a id="sym-1508188"></a>

## OpenGLBufferStats::UpdateBufferStats

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 58 · prototype

```
void OpenGLBufferStats::UpdateBufferStats(const FRHIBufferDesc & BufferDesc,bool bAllocating)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508762)

<a id="sym-1508189"></a>

## FOpenGLViewableResource::~FOpenGLViewableResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 81 · function

```
FOpenGLViewableResource::~FOpenGLViewableResource()
```

AST · строки 81–84

```
83 Вызывает checkf(!HasLinkedViews(), TEXT("All linked views must have been removed before the underlying resource can be deleted."))
```

<a id="sym-1508190"></a>

## FOpenGLViewableResource::HasLinkedViews

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 86 · function

```
bool FOpenGLViewableResource::HasLinkedViews() const
```

Результат определяет оператор != для левого операнда LinkedViews и правого операнда nullptr.

AST · строки 86–89

```
88 Возвращает LinkedViews != nullptr
```

<a id="sym-1508191"></a>

## FOpenGLViewableResource::UpdateLinkedViews

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 91 · prototype

```
void FOpenGLViewableResource::UpdateLinkedViews()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508668)

<a id="sym-1508192"></a>

## FOpenGLBufferBase::FOpenGLBufferBase

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 102 · function

```
FOpenGLBufferBase::FOpenGLBufferBase(GLenum Type)
```

AST · строки 102–104

```
103 Инициализирует — : Type(Type)
104 Пустое тело функции.
```

<a id="sym-1508193"></a>

## FOpenGLBufferBase::Bind

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 110 · prototype

```
void FOpenGLBufferBase::Bind()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507462)

<a id="sym-1508194"></a>

## FOpenGLBufferBase::OnBufferDeletion

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 111 · prototype

```
void FOpenGLBufferBase::OnBufferDeletion()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507463)

<a id="sym-1508195"></a>

## TOpenGLBuffer::LoadData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 117 · function

```
void TOpenGLBuffer::LoadData(uint32 InOffset,uint32 InSize,const void * InData)
```

AST · строки 117–140

```
119 Вызывает VERIFY_GL_SCOPE()
120 Объявляет — const uint8* Data = (const uint8*)InData;
121 Объявляет — const uint32 BlockSize = OpenGLConsoleVariables::MaxSubDataSize;
123 Если (BlockSize > 0)
125   Цикл с условием — while ( InSize > 0)
127     Объявляет — const uint32 BufferSize = FMath::Min<uint32>( BlockSize, InSize);
129     Вызывает FOpenGL::BufferSubData( Type, InOffset, BufferSize, Data)
131     Обновляет InOffset операцией += с BufferSize
132     Обновляет InSize операцией -= с BufferSize
133     Обновляет Data операцией += с BufferSize
136 Иначе
138   Вызывает FOpenGL::BufferSubData( Type, InOffset, InSize, InData)
```

<a id="sym-1508196"></a>

## TOpenGLBuffer::GetAccess

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 142 · function

```
GLenum TOpenGLBuffer::GetAccess()
```

AST · строки 142–147

```
146 Возвращает IsDynamic() ? GL_DYNAMIC_DRAW : GL_STATIC_DRAW
```

<a id="sym-1508197"></a>

## TOpenGLBuffer::TOpenGLBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 150 · function

```
TOpenGLBuffer::TOpenGLBuffer(FRHICommandListBase * RHICmdList,GLenum InType,const FRHIBufferCreateDesc & CreateDesc,const void * InData)
```

AST · строки 150–190

```
151 Инициализирует — : BaseType(CreateDesc) , FOpenGLBufferBase(InType)
154 Если (RHICmdList && RHICmdList->IsTopOfPipe() && InData)
156   Записывает в InData значение RHICmdList->AllocCopy(InData, CreateDesc.Size, 16)
159 Объявляет — auto InitLambda = [this, InData]() { VERIFY_GL_SCOPE(); FOpenGL::GenBuffers(1, &Resource); Bind(); #if !RESTRICT_SUBDATA_SIZE glBufferData(Type, BaseType::GetSize(), InData, GetAccess()); #else glBufferData(Type, BaseType::GetSize(), nullptr, GetAccess()); if (InData != nullptr) { LoadData(0, BaseType::GetSize(), InData); } #endif BaseType::UpdateBufferStats(true); };
179 Если (!CreateDesc.IsNull())
181   Если (RHICmdList)
183     Вызывает RHICmdList->EnqueueLambda([Lambda = MoveTemp(InitLambda)](FRHICommandListBase&) { Lambda(); })
185   Иначе
187     Вызывает InitLambda()
```

<a id="sym-1508198"></a>

## TOpenGLBuffer::TOpenGLBuffer::__anonc5cb6bb80102

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 160 · function

```
TOpenGLBuffer::TOpenGLBuffer::__anonc5cb6bb80102()
```

Лямбда AST · строки 160–177

```
159 Захват лямбды — [this, InData]
161 Вызывает VERIFY_GL_SCOPE()
163 Вызывает FOpenGL::GenBuffers(1, &Resource)
165 Вызывает Bind()
167 Ветка препроцессора — #if !RESTRICT_SUBDATA_SIZE
168   Вызывает glBufferData(Type, BaseType::GetSize(), InData, GetAccess())
169   Ветка препроцессора — #else
170     Вызывает glBufferData(Type, BaseType::GetSize(), nullptr, GetAccess())
171     Если (InData != nullptr)
173       Вызывает LoadData(0, BaseType::GetSize(), InData)
176 Вызывает BaseType::UpdateBufferStats(true)
```

<a id="sym-1508199"></a>

## TOpenGLBuffer::TOpenGLBuffer::__anonc5cb6bb80202

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 183 · function

```
TOpenGLBuffer::TOpenGLBuffer::__anonc5cb6bb80202(FRHICommandListBase&)
```

Лямбда AST · строки 183–183

```
183 Захват лямбды — [Lambda = MoveTemp(InitLambda)]
183 Вызывает Lambda()
```

<a id="sym-1508200"></a>

## TOpenGLBuffer::~TOpenGLBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 192 · function

```
TOpenGLBuffer::~TOpenGLBuffer()
```

Передаёт управление ReleaseOwnership без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 192–195

```
194 Вызывает ReleaseOwnership()
```

<a id="sym-1508201"></a>

## TOpenGLBuffer::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 197 · function

```
uint8 * TOpenGLBuffer::Lock(uint32 InOffset,uint32 InSize,bool bReadOnly,bool bDiscard)
```

AST · строки 197–270

```
199 Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLMapBufferTime)
200 Вызывает check(InOffset + InSize <= BaseType::GetSize())
202 Вызывает check( !bIsLocked )
203 Вызывает VERIFY_GL_SCOPE()
205 Вызывает Bind()
207 Записывает в bIsLocked значение true
208 Записывает в bIsLockReadOnly значение bReadOnly
209 Объявляет — uint8 *Data = NULL;
212 Записывает в bDiscard значение (bDiscard || (!bReadOnly && InSize == BaseType::GetSize())) && FOpenGL::DiscardFrameBufferToResize()
215 Объявляет — bool const bUseMapBuffer = (bReadOnly || OpenGLConsoleVariables::bUseMapBuffer);
219 Объявляет — uint32 DiscardSize = (bDiscard && !bUseMapBuffer && InSize == BaseType::GetSize() && !RESTRICT_SUBDATA_SIZE) ? 0 : BaseType::GetSize();
221 Если (bDiscard && OpenGLConsoleVariables::bUseBufferDiscard)
223   Вызывает glBufferData(Type, DiscardSize, NULL, GetAccess())
226 Если ( bUseMapBuffer)
228   Объявляет — FOpenGL::EResourceLockMode LockMode = bReadOnly ? FOpenGL::EResourceLockMode::RLM_ReadOnly : FOpenGL::EResourceLockMode::RLM_WriteOnly;
229   Записывает в Data значение static_cast<uint8*>( FOpenGL::MapBufferRange( Type, InOffset, InSize, LockMode ) )
232   Записывает в LockOffset значение InOffset
233   Записывает в LockSize значение InSize
234   Записывает в LockBuffer значение Data
235   Записывает в bLockBufferWasAllocated значение false
237 Иначе
240   Записывает в LockOffset значение InOffset
241   Записывает в LockSize значение InSize
242   Если (CachedBuffer && InSize <= CachedBufferSize)
244     Записывает в LockBuffer значение CachedBuffer
245     Записывает в CachedBuffer значение nullptr
248   Иначе
250     Вызывает ReleaseCachedBuffer()
251     Записывает в LockBuffer значение FMemory::Malloc( InSize )
252     Записывает в CachedBufferSize значение InSize
254   Записывает в Data значение static_cast<uint8*>( LockBuffer )
255   Записывает в bLockBufferWasAllocated значение true
258 Если (Data == nullptr)
260   Вызывает UE_LOGF(LogRHI, Fatal, "Failed to lock buffer: Resource %u, Size %u, Offset %u, bReadOnly %d, bUseMapBuffer %d, glError (0x%x)", (uint32)Resource, InSize, InOffset, bReadOnly ? 1:0, bUseMapBuffer ? 1:0, glGetError())
269 Возвращает Data
```

<a id="sym-1508202"></a>

## TOpenGLBuffer::LockWriteOnlyUnsynchronized

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 272 · function

```
uint8 * TOpenGLBuffer::LockWriteOnlyUnsynchronized(uint32 InOffset,uint32 InSize,bool bDiscard)
```

AST · строки 272–342

```
275 Вызывает check(InOffset + InSize <= BaseType::GetSize())
277 Вызывает check( !bIsLocked )
278 Вызывает VERIFY_GL_SCOPE()
280 Вызывает Bind()
282 Записывает в bIsLocked значение true
283 Записывает в bIsLockReadOnly значение false
284 Объявляет — uint8 *Data = NULL;
287 Записывает в bDiscard значение (bDiscard || InSize == BaseType::GetSize()) && FOpenGL::DiscardFrameBufferToResize()
290 Объявляет — bool const bUseMapBuffer = OpenGLConsoleVariables::bUseMapBuffer;
294 Объявляет — uint32 DiscardSize = (bDiscard && !bUseMapBuffer && InSize == BaseType::GetSize() && !RESTRICT_SUBDATA_SIZE) ? 0 : BaseType::GetSize();
296 Если (bDiscard && OpenGLConsoleVariables::bUseBufferDiscard)
298   Вызывает glBufferData( Type, DiscardSize, NULL, GetAccess())
301 Если ( bUseMapBuffer)
303   Объявляет — FOpenGL::EResourceLockMode LockMode = bDiscard ? FOpenGL::EResourceLockMode::RLM_WriteOnly : FOpenGL::EResourceLockMode::RLM_WriteOnlyUnsynchronized;
304   Записывает в Data значение static_cast<uint8*>( FOpenGL::MapBufferRange( Type, InOffset, InSize, LockMode ) )
305   Записывает в LockOffset значение InOffset
306   Записывает в LockSize значение InSize
307   Записывает в LockBuffer значение Data
308   Записывает в bLockBufferWasAllocated значение false
310 Иначе
313   Записывает в LockOffset значение InOffset
314   Записывает в LockSize значение InSize
315   Если (CachedBuffer && InSize <= CachedBufferSize)
317     Записывает в LockBuffer значение CachedBuffer
318     Записывает в CachedBuffer значение nullptr
321   Иначе
323     Вызывает ReleaseCachedBuffer()
324     Записывает в LockBuffer значение FMemory::Malloc( InSize )
325     Записывает в CachedBufferSize значение InSize
327   Записывает в Data значение static_cast<uint8*>( LockBuffer )
328   Записывает в bLockBufferWasAllocated значение true
331 Если (Data == nullptr)
333   Вызывает UE_LOGF(LogRHI, Fatal, "Failed to lock buffer (write only): Resource %u, Size %u, Offset %u, bUseMapBuffer %d, glError (0x%x)", (uint32)Resource, InSize, InOffset, bUseMapBuffer ? 1:0, glGetError())
341 Возвращает Data
```

<a id="sym-1508203"></a>

## TOpenGLBuffer::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 344 · function

```
void TOpenGLBuffer::Unlock()
```

AST · строки 344–405

```
347 Вызывает VERIFY_GL_SCOPE()
348 Если (bIsLocked)
350   Вызывает Bind()
352   Если (OpenGLConsoleVariables::bUseMapBuffer || bIsLockReadOnly)
354     Вызывает check(!bLockBufferWasAllocated)
355     Вызывает FOpenGL::UnmapBufferRange(Type, LockOffset, LockSize)
356     Записывает в LockBuffer значение NULL
358   Иначе
360     Ветка препроцессора — #if !RESTRICT_SUBDATA_SIZE
362       Если (LockSize == BaseType::GetSize())
364         Если (FOpenGL::DiscardFrameBufferToResize())
366           Вызывает glBufferData(Type, BaseType::GetSize(), LockBuffer, GetAccess())
368         Иначе
370           Вызывает FOpenGL::BufferSubData(Type, 0, LockSize, LockBuffer)
372         Вызывает check( LockBuffer != NULL )
374       Иначе
377         Вызывает FOpenGL::BufferSubData(Type, LockOffset, LockSize, LockBuffer)
378         Вызывает check( LockBuffer != NULL )
380       Ветка препроцессора — #else
381         Вызывает LoadData(LockOffset, LockSize, LockBuffer)
382         Вызывает check(LockBuffer != NULL)
385     Вызывает check(bLockBufferWasAllocated)
387     Если (EnumHasAnyFlags(this->GetUsage(), BUF_Volatile))
389       Вызывает ReleaseCachedBuffer()
391       Записывает в CachedBuffer значение LockBuffer
393       Записывает в CachedBufferSize значение FMath::Max<GLuint>(CachedBufferSize, LockSize)
395     Иначе
397       Вызывает FMemory::Free(LockBuffer)
399     Записывает в LockBuffer значение NULL
400     Записывает в bLockBufferWasAllocated значение false
401     Записывает в LockSize значение 0
403   Записывает в bIsLocked значение false
```

<a id="sym-1508204"></a>

## TOpenGLBuffer::Update

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 407 · function

```
void TOpenGLBuffer::Update(void * InData,uint32 InOffset,uint32 InSize,bool bDiscard)
```

AST · строки 407–417

```
409 Вызывает check(InOffset + InSize <= BaseType::GetSize())
410 Вызывает VERIFY_GL_SCOPE()
411 Вызывает Bind()
412 Ветка препроцессора — #if !RESTRICT_SUBDATA_SIZE
413   Вызывает FOpenGL::BufferSubData(Type, InOffset, InSize, InData)
414   Ветка препроцессора — #else
415     Вызывает LoadData(InOffset, InSize, InData)
```

<a id="sym-1508205"></a>

## TOpenGLBuffer::IsDynamic

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 419 · function

```
bool TOpenGLBuffer::IsDynamic() const
```

AST · строки 419–419

```
419 Возвращает EnumHasAnyFlags(this->GetUsage(), BUF_AnyDynamic)
```

<a id="sym-1508206"></a>

## TOpenGLBuffer::IsLocked

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 420 · function

```
bool TOpenGLBuffer::IsLocked() const
```

AST · строки 420–420

```
420 Возвращает bIsLocked
```

<a id="sym-1508207"></a>

## TOpenGLBuffer::IsLockReadOnly

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 421 · function

```
bool TOpenGLBuffer::IsLockReadOnly() const
```

AST · строки 421–421

```
421 Возвращает bIsLockReadOnly
```

<a id="sym-1508208"></a>

## TOpenGLBuffer::GetLockedBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 422 · function

```
void * TOpenGLBuffer::GetLockedBuffer() const
```

AST · строки 422–422

```
422 Возвращает LockBuffer
```

<a id="sym-1508209"></a>

## TOpenGLBuffer::ReleaseCachedBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 424 · function

```
void TOpenGLBuffer::ReleaseCachedBuffer()
```

AST · строки 424–433

```
426 Если (CachedBuffer)
428   Вызывает FMemory::Free(CachedBuffer)
429   Записывает в CachedBuffer значение nullptr
430   Записывает в CachedBufferSize значение 0
```

<a id="sym-1508210"></a>

## TOpenGLBuffer::TakeOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 435 · function

```
void TOpenGLBuffer::TakeOwnership(TOpenGLBuffer & Other)
```

AST · строки 435–453

```
437 Вызывает VERIFY_GL_SCOPE()
438 Вызывает check(!bIsLocked && !Other.bIsLocked)
440 Вызывает ReleaseOwnership()
442 Вызывает BaseType::TakeOwnership(Other)
444 Записывает в Type значение Other.Type
445 Записывает в Resource значение Other.Resource
446 Записывает в CachedBuffer значение Other.CachedBuffer
447 Записывает в CachedBufferSize значение Other.CachedBufferSize
449 Записывает в Other.Type значение 0
450 Записывает в Other.Resource значение 0
451 Записывает в Other.CachedBuffer значение nullptr
452 Записывает в Other.CachedBufferSize значение 0
```

<a id="sym-1508211"></a>

## TOpenGLBuffer::ReleaseOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 455 · function

```
void TOpenGLBuffer::ReleaseOwnership()
```

AST · строки 455–485

```
457 Вызывает VERIFY_GL_SCOPE()
459 Если (Resource != 0)
461   Если (LockBuffer != NULL)
463     Если (bLockBufferWasAllocated)
465       Вызывает FMemory::Free(LockBuffer)
467     Иначе
469       Вызывает UE_LOGF(LogRHI, Warning, "Destroying TOpenGLBuffer without returning memory to the driver; possibly called RHIMapStagingSurface() but didn't call RHIUnmapStagingSurface()? Resource %u", Resource)
473   Вызывает OnBufferDeletion()
475   Вызывает FOpenGL::DeleteBuffers(1, &Resource)
476   Записывает в Resource значение 0
478   Записывает в LockBuffer значение nullptr
479   Вызывает BaseType::UpdateBufferStats(false)
481   Вызывает ReleaseCachedBuffer()
484 Вызывает BaseType::ReleaseOwnership()
```

<a id="sym-1508212"></a>

## FOpenGLBasePixelBuffer::FOpenGLBasePixelBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 505 · function

```
FOpenGLBasePixelBuffer::FOpenGLBasePixelBuffer(const FRHIBufferCreateDesc & CreateDesc)
```

AST · строки 505–507

```
506 Инициализирует — : Desc(CreateDesc)
507 Пустое тело функции.
```

<a id="sym-1508213"></a>

## FOpenGLBasePixelBuffer::GetDesc

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 509 · function

```
const FRHIBufferDesc & FOpenGLBasePixelBuffer::GetDesc() const
```

Границы Ctags · строки 509–509

```
509 Возвращает Desc
```

<a id="sym-1508214"></a>

## FOpenGLBasePixelBuffer::GetSize

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 510 · function

```
uint32 FOpenGLBasePixelBuffer::GetSize() const
```

AST · строки 510–510

```
510 Возвращает Desc.Size
```

<a id="sym-1508215"></a>

## FOpenGLBasePixelBuffer::GetUsage

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 511 · function

```
EBufferUsageFlags FOpenGLBasePixelBuffer::GetUsage() const
```

AST · строки 511–511

```
511 Возвращает Desc.Usage
```

<a id="sym-1508216"></a>

## FOpenGLBasePixelBuffer::TakeOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 513 · function

```
void FOpenGLBasePixelBuffer::TakeOwnership(FOpenGLBasePixelBuffer & Other)
```

AST · строки 513–517

```
515 Записывает в Desc значение Other.Desc
516 Записывает в Other.Desc значение FRHIBufferDesc::Null()
```

<a id="sym-1508217"></a>

## FOpenGLBasePixelBuffer::ReleaseOwnership

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 519 · function

```
void FOpenGLBasePixelBuffer::ReleaseOwnership()
```

AST · строки 519–522

```
521 Записывает в Desc значение FRHIBufferDesc::Null()
```

<a id="sym-1508218"></a>

## FOpenGLBasePixelBuffer::UpdateBufferStats

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 528 · function

```
void FOpenGLBasePixelBuffer::UpdateBufferStats(bool bAllocating)
```

Передаёт управление OpenGLBufferStats::UpdateBufferStats с аргументами Desc, bAllocating. Сам вызов записан как отдельная инструкция.

AST · строки 528–531

```
530 Вызывает OpenGLBufferStats::UpdateBufferStats(Desc, bAllocating)
```

<a id="sym-1508219"></a>

## FOpenGLBaseBuffer::FOpenGLBaseBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 537 · function

```
FOpenGLBaseBuffer::FOpenGLBaseBuffer(const FRHIBufferCreateDesc & InCreateDesc)
```

AST · строки 537–540

```
538 Инициализирует — : FRHIBuffer(InCreateDesc)
539 Пустое тело функции.
```

<a id="sym-1508220"></a>

## FOpenGLBaseBuffer::UpdateBufferStats

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 544 · function

```
void FOpenGLBaseBuffer::UpdateBufferStats(bool bAllocating)
```

AST · строки 544–551

```
546 Объявляет — int64 AllocSize = ( bAllocating ? 1 : -1 ) * static_cast<int64>( GetSize() );
547 Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT(ELLMTag::GraphicsPlatform, AllocSize, ELLMTracker::Platform, ELLMAllocType::None)
548 Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT(ELLMTag::Meshes, AllocSize, ELLMTracker::Default, ELLMAllocType::None)
550 Вызывает OpenGLBufferStats::UpdateBufferStats(GetDesc(), bAllocating)
```

<a id="sym-1508221"></a>

## FOpenGLEUniformBufferData::FOpenGLEUniformBufferData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 559 · function

```
FOpenGLEUniformBufferData::FOpenGLEUniformBufferData(uint32 SizeInBytes)
```

AST · строки 559–565

```
561 Объявляет — uint32 SizeInUint32s = (SizeInBytes + 3) / 4;
562 Вызывает Data.Empty(SizeInUint32s)
563 Вызывает Data.AddUninitialized(SizeInUint32s)
564 Вызывает OpenGLBufferStats::UpdateUniformBufferStats(Data.GetAllocatedSize(), true)
```

<a id="sym-1508222"></a>

## FOpenGLEUniformBufferData::~FOpenGLEUniformBufferData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 567 · function

```
FOpenGLEUniformBufferData::~FOpenGLEUniformBufferData()
```

AST · строки 567–570

```
569 Вызывает OpenGLBufferStats::UpdateUniformBufferStats(Data.GetAllocatedSize(), false)
```

<a id="sym-1508223"></a>

## FOpenGLUniformBuffer::FOpenGLUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 610 · prototype

```
FOpenGLUniformBuffer::FOpenGLUniformBuffer(const FRHIUniformBufferLayout * InLayout)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508699)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1508224"></a>

## FOpenGLUniformBuffer::SetGLUniformBufferParams

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 612 · prototype

```
void FOpenGLUniformBuffer::SetGLUniformBufferParams(GLuint InResource,uint32 InOffset,uint8 * InPersistentlyMappedBuffer,uint32 InAllocatedSize,FOpenGLEUniformBufferDataRef InEmulatedBuffer,bool bInStreamDraw)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508700)

<a id="sym-1508225"></a>

## FOpenGLUniformBuffer::~FOpenGLUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 615 · prototype

```
FOpenGLUniformBuffer::~FOpenGLUniformBuffer()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508701)

Комментарий исходника

```
Destructor.
```

<a id="sym-1508226"></a>

## FOpenGLUniformBuffer::GetResourceTable

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 619 · function

```
TArray<TRefCountPtr<FRHIResource>> & FOpenGLUniformBuffer::GetResourceTable()
```

Границы Ctags · строки 619–619

```
619 Возвращает ResourceTable
```

<a id="sym-1508227"></a>

## FOpenGLUniformBuffer::SetLayoutTable

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 621 · prototype

```
void FOpenGLUniformBuffer::SetLayoutTable(const void * Contents,EUniformBufferValidation Validation)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508702)

<a id="sym-1508228"></a>

## TOpenGLStreamedBufferArray::TOpenGLStreamedBufferArray

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 632 · function

```
TOpenGLStreamedBufferArray::TOpenGLStreamedBufferArray(void)
```

AST · строки 632–632

```
632 Пустое тело функции.
```

<a id="sym-1508229"></a>

## TOpenGLStreamedBufferArray::~TOpenGLStreamedBufferArray

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 633 · prototype

```
TOpenGLStreamedBufferArray::~TOpenGLStreamedBufferArray(void)
```

Явное объявление · строки 633–633

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1508230"></a>

## TOpenGLStreamedBufferArray::Init

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 635 · function

```
void TOpenGLStreamedBufferArray::Init(uint32 InitialBufferSize)
```

AST · строки 635–645

```
637 Цикл — for( int32 BufferIndex = 0; BufferIndex < MAX_STREAMED_BUFFERS_IN_ARRAY; ++BufferIndex )
639   Записывает в Buffer[BufferIndex] значение new BaseType(Stride, InitialBufferSize, BUF_Volatile, NULL, true)
641 Записывает в CurrentBufferIndex значение 0
642 Записывает в CurrentOffset значение 0
643 Записывает в LastOffset значение 0
644 Записывает в MinNeededBufferSize значение InitialBufferSize / MIN_DRAWS_IN_SINGLE_BUFFER
```

<a id="sym-1508231"></a>

## TOpenGLStreamedBufferArray::Cleanup

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 647 · function

```
void TOpenGLStreamedBufferArray::Cleanup(void)
```

AST · строки 647–653

```
649 Цикл — for( int32 BufferIndex = 0; BufferIndex < MAX_STREAMED_BUFFERS_IN_ARRAY; ++BufferIndex )
651   Вызывает Buffer[BufferIndex].SafeRelease()
```

<a id="sym-1508232"></a>

## TOpenGLStreamedBufferArray::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 655 · function

```
uint8 * TOpenGLStreamedBufferArray::Lock(uint32 DataSize)
```

AST · строки 655–693

```
657 Вызывает check(!Buffer[CurrentBufferIndex]->IsLocked())
658 Записывает в DataSize значение Align(DataSize, (1<<8))
661 Объявляет — uint32 NeededBufSize = Align( MIN_DRAWS_IN_SINGLE_BUFFER * DataSize, (1 << 20) );
662 Если (NeededBufSize > MinNeededBufferSize)
664   Записывает в MinNeededBufferSize значение NeededBufSize
668 Объявляет — bool bDiscard = false;
669 Если (Buffer[CurrentBufferIndex]->GetSize() < CurrentOffset + DataSize)
672   Операция — ++CurrentBufferIndex
673   Если (CurrentBufferIndex == MAX_STREAMED_BUFFERS_IN_ARRAY)
675     Записывает в CurrentBufferIndex значение 0
677   Записывает в CurrentOffset значение 0
680   Если (MinNeededBufferSize > Buffer[CurrentBufferIndex]->GetSize())
682     Вызывает Buffer[CurrentBufferIndex].SafeRelease()
683     Записывает в Buffer[CurrentBufferIndex] значение new BaseType(Stride, MinNeededBufferSize, BUF_Volatile)
686   Записывает в bDiscard значение true
689 Записывает в LastOffset значение CurrentOffset
690 Обновляет CurrentOffset операцией += с DataSize
692 Возвращает Buffer[CurrentBufferIndex]->LockWriteOnlyUnsynchronized(LastOffset, DataSize, bDiscard)
```

<a id="sym-1508233"></a>

## TOpenGLStreamedBufferArray::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 695 · function

```
void TOpenGLStreamedBufferArray::Unlock(void)
```

AST · строки 695–699

```
697 Вызывает check(Buffer[CurrentBufferIndex]->IsLocked())
698 Вызывает Buffer[CurrentBufferIndex]->Unlock()
```

<a id="sym-1508234"></a>

## TOpenGLStreamedBufferArray::GetPendingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 701 · function

```
BaseType * TOpenGLStreamedBufferArray::GetPendingBuffer(void)
```

Возвращает результат индексирования Buffer значением CurrentBufferIndex. Проверка допустимости индекса внутри оператора [] зависит от типа Buffer.

AST · строки 701–701

```
701 Возвращает Buffer[CurrentBufferIndex]
```

<a id="sym-1508235"></a>

## TOpenGLStreamedBufferArray::GetPendingOffset

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 702 · function

```
uint32 TOpenGLStreamedBufferArray::GetPendingOffset(void)
```

AST · строки 702–702

```
702 Возвращает LastOffset
```

<a id="sym-1508236"></a>

## FOpenGLVertexElement::FOpenGLVertexElement

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 725 · function

```
FOpenGLVertexElement::FOpenGLVertexElement()
```

AST · строки 725–728

```
726 Инициализирует — : Padding(0)
727 Пустое тело функции.
```

<a id="sym-1508237"></a>

## FOpenGLVertexDeclaration::FOpenGLVertexDeclaration

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 744 · function

```
FOpenGLVertexDeclaration::FOpenGLVertexDeclaration(const FOpenGLVertexElements & InElements,const uint16 * InStrides)
```

AST · строки 744–748

```
745 Инициализирует — : VertexElements(InElements)
747 Вызывает FMemory::Memcpy(StreamStrides, InStrides, sizeof(StreamStrides))
```

<a id="sym-1508238"></a>

## FOpenGLVertexDeclaration::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 750 · prototype

```
bool FOpenGLVertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508770)

<a id="sym-1508239"></a>

## FOpenGLBoundShaderState::FindOrCreateLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 760 · prototype

```
FOpenGLLinkedProgram * FOpenGLBoundShaderState::FindOrCreateLinkedProgram(FOpenGLVertexShader * VertexShader,FOpenGLPixelShader * PixelShader,FOpenGLGeometryShader * GeometryShader)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508513)

<a id="sym-1508240"></a>

## FOpenGLBoundShaderState::FOpenGLBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 775 · prototype

```
FOpenGLBoundShaderState::FOpenGLBoundShaderState(FOpenGLVertexDeclaration * InVertexDeclarationRHI,FOpenGLVertexShader * InVertexShaderRHI,FOpenGLPixelShader * InPixelShaderRHI,FOpenGLGeometryShader * InGeometryShaderRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508514)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1508241"></a>

## FOpenGLBoundShaderState::GetTextureNeeds

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 782 · prototype

```
const TBitArray<> & FOpenGLBoundShaderState::GetTextureNeeds(int32 & OutMaxTextureStageUsed)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508518)

<a id="sym-1508242"></a>

## FOpenGLBoundShaderState::GetUAVNeeds

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 783 · prototype

```
const TBitArray<> & FOpenGLBoundShaderState::GetUAVNeeds(int32 & OutMaxUAVUnitUsed) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508519)

<a id="sym-1508243"></a>

## FOpenGLBoundShaderState::GetNumUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 784 · prototype

```
void FOpenGLBoundShaderState::GetNumUniformBuffers(int32 NumVertexUniformBuffers[SF_NumGraphicsFrequencies])
```

Реализация для этой записи пока не установлена.

<a id="sym-1508244"></a>

## FOpenGLBoundShaderState::NeedsTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 786 · prototype

```
bool FOpenGLBoundShaderState::NeedsTextureStage(int32 TextureStageIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508516)

<a id="sym-1508245"></a>

## FOpenGLBoundShaderState::MaxTextureStageUsed

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 787 · prototype

```
int32 FOpenGLBoundShaderState::MaxTextureStageUsed()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508517)

<a id="sym-1508246"></a>

## FOpenGLBoundShaderState::RequiresDriverInstantiation

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 788 · prototype

```
bool FOpenGLBoundShaderState::RequiresDriverInstantiation()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508521)

<a id="sym-1508247"></a>

## FOpenGLBoundShaderState::GetVertexShader

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 790 · function

```
FOpenGLVertexShader * FOpenGLBoundShaderState::GetVertexShader()
```

AST · строки 790–794

```
792 Вызывает check(IsValidRef(VertexShader))
793 Возвращает VertexShader
```

<a id="sym-1508248"></a>

## FOpenGLBoundShaderState::GetPixelShader

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 796 · function

```
FOpenGLPixelShader * FOpenGLBoundShaderState::GetPixelShader()
```

AST · строки 796–800

```
798 Вызывает check(IsValidRef(PixelShader))
799 Возвращает PixelShader
```

<a id="sym-1508249"></a>

## FOpenGLBoundShaderState::GetGeometryShader

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 802 · function

```
FOpenGLGeometryShader * FOpenGLBoundShaderState::GetGeometryShader()
```

AST · строки 802–805

```
804 Возвращает GeometryShader
```

<a id="sym-1508250"></a>

## FOpenGLBoundShaderState::~FOpenGLBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 807 · prototype

```
FOpenGLBoundShaderState::~FOpenGLBoundShaderState()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508515)

<a id="sym-1508251"></a>

## FTextureEvictionLRU::GetLRUContainer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 816 · function

```
FOpenGLTextureLRUContainer & FTextureEvictionLRU::GetLRUContainer()
```

Границы Ctags · строки 816–821

```
818 Объявляет — const int32 MaxNumLRUs = 10000;
819 Объявляет — static FOpenGLTextureLRUContainer TextureLRU(MaxNumLRUs);
820 Возвращает TextureLRU
```

<a id="sym-1508252"></a>

## FTextureEvictionLRU::Get

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 825 · function

```
FTextureEvictionLRU & FTextureEvictionLRU::Get()
```

Границы Ctags · строки 825–829

```
827 Объявляет — static FTextureEvictionLRU Lru;
828 Возвращает Lru
```

<a id="sym-1508253"></a>

## FTextureEvictionLRU::Num

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 830 · function

```
uint32 FTextureEvictionLRU::Num() const
```

AST · строки 830–830

```
830 Возвращает GetLRUContainer().Num()
```

<a id="sym-1508254"></a>

## FTextureEvictionLRU::Remove

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 832 · prototype

```
void FTextureEvictionLRU::Remove(FOpenGLTexture * TextureBase)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508659)

<a id="sym-1508255"></a>

## FTextureEvictionLRU::Add

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 833 · prototype

```
bool FTextureEvictionLRU::Add(FOpenGLTexture * TextureBase)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508660)

<a id="sym-1508256"></a>

## FTextureEvictionLRU::Touch

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 834 · prototype

```
void FTextureEvictionLRU::Touch(FOpenGLTexture * TextureBase)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508661)

<a id="sym-1508257"></a>

## FTextureEvictionLRU::TickEviction

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 835 · prototype

```
void FTextureEvictionLRU::TickEviction()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508658)

<a id="sym-1508258"></a>

## FTextureEvictionLRU::GetLeastRecent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 836 · prototype

```
FOpenGLTexture * FTextureEvictionLRU::GetLeastRecent()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508662)

<a id="sym-1508259"></a>

## FTextureEvictionParams::FTextureEvictionParams

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 841 · prototype

```
FTextureEvictionParams::FTextureEvictionParams(uint32 NumMips)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508663)

<a id="sym-1508260"></a>

## FTextureEvictionParams::~FTextureEvictionParams

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 842 · prototype

```
FTextureEvictionParams::~FTextureEvictionParams()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508664)

<a id="sym-1508261"></a>

## FTextureEvictionParams::SetDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 851 · function

```
void FTextureEvictionParams::SetDebugLabelName(const FAnsiString & TextureDebugNameIn)
```

Выполняет присваивание TextureDebugName из TextureDebugNameIn. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 851–851

```
851 Записывает в TextureDebugName значение TextureDebugNameIn
```

<a id="sym-1508262"></a>

## FTextureEvictionParams::SetDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 852 · function

```
void FTextureEvictionParams::SetDebugLabelName(const ANSICHAR * TextureDebugNameIn)
```

AST · строки 852–852

```
852 Вызывает TextureDebugName.Append(TextureDebugNameIn, FCStringAnsi::Strlen(TextureDebugNameIn) + 1)
```

<a id="sym-1508263"></a>

## FTextureEvictionParams::GetDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 853 · function

```
FAnsiString & FTextureEvictionParams::GetDebugLabelName()
```

Границы Ctags · строки 853–853

```
853 Возвращает TextureDebugName
```

<a id="sym-1508264"></a>

## FTextureEvictionParams::SetDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 855 · function

```
void FTextureEvictionParams::SetDebugLabelName(const FAnsiString & TextureDebugNameIn)
```

Передаёт управление checkNoEntry без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 855–855

```
855 Вызывает checkNoEntry()
```

<a id="sym-1508265"></a>

## FTextureEvictionParams::GetDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 856 · function

```
FAnsiCharArray & FTextureEvictionParams::GetDebugLabelName()
```

Границы Ctags · строки 856–856

```
856 Вызывает checkNoEntry()
856 Объявляет — static FAnsiCharArray Dummy;
856 Возвращает Dummy
```

<a id="sym-1508266"></a>

## FTextureEvictionParams::SetMipData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 859 · prototype

```
void FTextureEvictionParams::SetMipData(uint32 MipIndex,const void * Data,uint32 Bytes)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508665)

<a id="sym-1508267"></a>

## FTextureEvictionParams::ReleaseMipData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 860 · prototype

```
void FTextureEvictionParams::ReleaseMipData(uint32 RetainMips)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508667)

<a id="sym-1508268"></a>

## FTextureEvictionParams::CloneMipData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 862 · prototype

```
void FTextureEvictionParams::CloneMipData(const FTextureEvictionParams & Src,uint32 NumMips,int32 SrcOffset,int DstOffset)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508666)

<a id="sym-1508269"></a>

## FTextureEvictionParams::GetTotalAllocated

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 864 · function

```
uint32 FTextureEvictionParams::GetTotalAllocated() const
```

AST · строки 864–872

```
866 Объявляет — uint32 TotalAllocated = 0;
867 Перебор — for (const auto& MipData : MipImageData)
869   Обновляет TotalAllocated операцией += с MipData.Num()
871 Возвращает TotalAllocated
```

<a id="sym-1508270"></a>

## FTextureEvictionParams::AreAllMipsPresent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 874 · function

```
bool FTextureEvictionParams::AreAllMipsPresent() const
```

AST · строки 874–882

```
876 Объявляет — bool bRet = MipImageData.Num() > 0;
877 Перебор — for (const auto& MipData : MipImageData)
879   Записывает в bRet значение bRet && MipData.Num() > 0
881 Возвращает bRet
```

<a id="sym-1508271"></a>

## FOpenGLTextureDesc::FOpenGLTextureDesc

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 888 · prototype

```
FOpenGLTextureDesc::FOpenGLTextureDesc(FRHITextureDesc const & InDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508597)

<a id="sym-1508272"></a>

## FOpenGLTextureDesc::CanDeferTextureCreation

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 904 · prototype

```
bool FOpenGLTextureDesc::CanDeferTextureCreation()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508624)

<a id="sym-1508273"></a>

## FOpenGLTextureCreateDesc::FOpenGLTextureCreateDesc

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 910 · function

```
FOpenGLTextureCreateDesc::FOpenGLTextureCreateDesc(FRHITextureCreateDesc const & CreateDesc)
```

AST · строки 910–914

```
911 Инициализирует — : FRHITextureCreateDesc(CreateDesc) , FOpenGLTextureDesc(CreateDesc)
913 Пустое тело функции.
```

<a id="sym-1508274"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 920 · prototype

```
FOpenGLTexture::FOpenGLTexture(FOpenGLTexture const &)
```

Явное объявление · строки 920–920

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1508275"></a>

## FOpenGLTexture::operator =

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 921 · prototype

```
FOpenGLTexture & FOpenGLTexture::operator =(FOpenGLTexture const &)
```

Явное объявление · строки 921–921

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1508276"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 925 · prototype

```
UE_API FOpenGLTexture::FOpenGLTexture(FOpenGLTextureCreateDesc const & CreateDesc)
```

Комментарий исходника

```
Standard constructor.
```

<a id="sym-1508277"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 928 · prototype

```
UE_API FOpenGLTexture::FOpenGLTexture(FRHICommandListBase & RHICmdList,FOpenGLTextureCreateDesc const & CreateDesc,const AHardwareBuffer_Desc & HardwareBufferDesc,AHardwareBuffer * HardwareBuffer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508602)

Комментарий исходника

```
Constructor for external hardware buffer.
```

<a id="sym-1508278"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 932 · prototype

```
UE_API FOpenGLTexture::FOpenGLTexture(FOpenGLTextureCreateDesc const & CreateDesc,GLuint Resource)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508601)

Комментарий исходника

```
Constructor for external resources (RHICreateTexture2DFromResource etc).
```

<a id="sym-1508279"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 936 · prototype

```
UE_API FOpenGLTexture::FOpenGLTexture(FOpenGLTexture & Texture,const FString & Name,EAliasConstructorParam)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508598)

<a id="sym-1508280"></a>

## FOpenGLTexture::~FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 938 · prototype

```
UE_API FOpenGLTexture::~FOpenGLTexture()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508605)

<a id="sym-1508281"></a>

## FOpenGLTexture::Initialize

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 940 · prototype

```
UE_API void FOpenGLTexture::Initialize(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508606)

<a id="sym-1508282"></a>

## FOpenGLTexture::AliasResources

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 941 · prototype

```
UE_API void FOpenGLTexture::AliasResources(FOpenGLTexture & Texture)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508600)

<a id="sym-1508283"></a>

## FOpenGLTexture::GetResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 943 · function

```
GLuint FOpenGLTexture::GetResource()
```

AST · строки 943–947

```
945 Вызывает TryRestoreGLResource()
946 Возвращает Resource
```

<a id="sym-1508284"></a>

## FOpenGLTexture::GetResourceRef

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 949 · function

```
GLuint & FOpenGLTexture::GetResourceRef()
```

Границы Ctags · строки 949–954

```
951 Вызывает VERIFY_GL_SCOPE()
952 Вызывает TryRestoreGLResource()
953 Возвращает Resource
```

<a id="sym-1508285"></a>

## FOpenGLTexture::GetRawResourceName

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 958 · function

```
GLuint FOpenGLTexture::GetRawResourceName() const
```

AST · строки 958–961

```
960 Возвращает Resource
```

<a id="sym-1508286"></a>

## FOpenGLTexture::GetRawResourceNameRef

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 965 · function

```
const GLuint & FOpenGLTexture::GetRawResourceNameRef() const
```

Границы Ctags · строки 965–968

```
967 Возвращает Resource
```

<a id="sym-1508287"></a>

## FOpenGLTexture::SetResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 970 · function

```
void FOpenGLTexture::SetResource(GLuint InResource)
```

AST · строки 970–974

```
972 Вызывает VERIFY_GL_SCOPE()
973 Записывает в Resource значение InResource
```

<a id="sym-1508288"></a>

## FOpenGLTexture::IsEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 976 · function

```
bool FOpenGLTexture::IsEvicted() const
```

AST · строки 976–976

```
976 Вызывает VERIFY_GL_SCOPE()
976 Возвращает EvictionParamsPtr.IsValid() && !EvictionParamsPtr->bHasRestored
```

<a id="sym-1508289"></a>

## FOpenGLTexture::GetTextureBaseRHI

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 978 · function

```
void * FOpenGLTexture::GetTextureBaseRHI()
```

Возвращает указатель на текущий экземпляр (this).

AST · строки 978–981

```
980 Возвращает this
```

<a id="sym-1508290"></a>

## FOpenGLTexture::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 987 · prototype

```
UE_API void * FOpenGLTexture::Lock(uint32 MipIndex,uint32 ArrayIndex,EResourceLockMode LockMode,uint32 & DestStride)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508618)

Комментарий исходника

```
Locks one of the texture's mip-maps.
@return A pointer to the specified texture data.
```

<a id="sym-1508291"></a>

## FOpenGLTexture::GetLockSize

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 992 · prototype

```
UE_API uint32 FOpenGLTexture::GetLockSize(uint32 MipIndex,EResourceLockMode LockMode,uint32 & DestStride)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508616)

Комментарий исходника

```
Returns the size of the memory block that is returned from Lock, threadsafe
```

<a id="sym-1508292"></a>

## FOpenGLTexture::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 995 · prototype

```
UE_API void FOpenGLTexture::Unlock(uint32 MipIndex,uint32 ArrayIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508621)

Комментарий исходника

```
Unlocks a previously locked mip-map.
```

<a id="sym-1508293"></a>

## FOpenGLTexture::GetNativeResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 998 · function

```
void * FOpenGLTexture::GetNativeResource() const
```

AST · строки 998–1002

```
1001 Возвращает const_cast<void*>(reinterpret_cast<const void*>(&const_cast<FOpenGLTexture*>(this)->GetResourceRef()))
```

<a id="sym-1508294"></a>

## FOpenGLTexture::GetAllocatedStorageForMip

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1008 · function

```
bool FOpenGLTexture::GetAllocatedStorageForMip(uint32 MipIndex,uint32 FaceIndex) const
```

AST · строки 1008–1011

```
1010 Возвращает bAllocatedStorage[MipIndex * (bCubemap ? 6 : 1) + FaceIndex]
```

<a id="sym-1508295"></a>

## FOpenGLTexture::SetAllocatedStorageForMip

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1012 · function

```
void FOpenGLTexture::SetAllocatedStorageForMip(uint32 MipIndex,uint32 FaceIndex)
```

AST · строки 1012–1015

```
1014 Записывает в bAllocatedStorage[MipIndex * (bCubemap ? 6 : 1) + FaceIndex] значение true
```

<a id="sym-1508296"></a>

## FOpenGLTexture::SetAllocatedStorage

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1018 · function

```
void FOpenGLTexture::SetAllocatedStorage(bool bInAllocatedStorage)
```

AST · строки 1018–1021

```
1020 Вызывает bAllocatedStorage.Init(bInAllocatedStorage, this->GetNumMips() * (bCubemap ? 6 : 1))
```

<a id="sym-1508297"></a>

## FOpenGLTexture::Resolve

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1026 · prototype

```
UE_API void FOpenGLTexture::Resolve(uint32 MipIndex,uint32 ArrayIndex)
```

Комментарий исходника

```
Resolved the specified face for a read Lock, for non-renderable, CPU readable surfaces this eliminates the readback inside Lock itself.
```

<a id="sym-1508298"></a>

## FOpenGLTexture::RestoreEvictedGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1029 · prototype

```
UE_API void FOpenGLTexture::RestoreEvictedGLResource(bool bAttemptToRetainMips)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508622)

Комментарий исходника

```
Texture eviction
```

<a id="sym-1508299"></a>

## FOpenGLTexture::CanBeEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1030 · prototype

```
UE_API bool FOpenGLTexture::CanBeEvicted()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508625)

<a id="sym-1508300"></a>

## FOpenGLTexture::TryEvictGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1031 · prototype

```
UE_API void FOpenGLTexture::TryEvictGLResource()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508623)

<a id="sym-1508301"></a>

## FOpenGLTexture::RemoveEvictionData

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1032 · prototype

```
UE_API void FOpenGLTexture::RemoveEvictionData()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508626)

<a id="sym-1508302"></a>

## FOpenGLTexture::UpdateTextureStats

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1035 · prototype

```
UE_API void FOpenGLTexture::UpdateTextureStats(FOpenGLTexture * Texture,bool bAllocating)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508593)

<a id="sym-1508303"></a>

## FOpenGLTexture::TryRestoreGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1037 · function

```
void FOpenGLTexture::TryRestoreGLResource()
```

AST · строки 1037–1054

```
1039 Если (EvictionParamsPtr.IsValid())
1041   Вызывает VERIFY_GL_SCOPE()
1042   Если (!EvictionParamsPtr->bHasRestored)
1044     Вызывает RestoreEvictedGLResource(true)
1046   Иначе
1048     Если (CanBeEvicted())
1050       Вызывает FTextureEvictionLRU::Get().Touch(this)
```

<a id="sym-1508304"></a>

## FOpenGLTexture::DeleteGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1056 · prototype

```
UE_API void FOpenGLTexture::DeleteGLResource()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508608)

<a id="sym-1508305"></a>

## FOpenGLTexture::FillGLTextureImage

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1058 · prototype

```
UE_API void FOpenGLTexture::FillGLTextureImage(const FOpenGLTextureFormat & GLFormat,bool bSRGB,uint32 MipIndex,uint32 ArrayIndex,const FUintVector3 & MipExtents,const void * BufferOrPBOOffset,size_t ImageSize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508617)

<a id="sym-1508306"></a>

## FOpenGLTexture::GetEffectiveSizeZ

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1061 · function

```
uint32 FOpenGLTexture::GetEffectiveSizeZ() const
```

AST · строки 1061–1068

```
1063 Объявляет — FRHITextureDesc const& Desc = GetDesc();
1065 Возвращает Desc.IsTexture3D() ? Desc.Depth : Desc.ArraySize
```

<a id="sym-1508307"></a>

## FOpenGLProfiler::FFrame::FFrame

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1141 · prototype

```
FOpenGLProfiler::FFrame::FFrame(FOpenGLProfiler & Profiler)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507605)

<a id="sym-1508308"></a>

## FOpenGLProfiler::GetQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1153 · prototype

```
FOpenGLRenderQuery * FOpenGLProfiler::GetQuery()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507603)

<a id="sym-1508309"></a>

## FOpenGLProfiler::InsertQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1154 · prototype

```
FOpenGLRenderQuery * FOpenGLProfiler::InsertQuery(uint64 * Target)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507604)

<a id="sym-1508310"></a>

## FOpenGLProfiler::ResolveQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1156 · prototype

```
uint64 FOpenGLProfiler::ResolveQuery(uint64 Value,uint64 * Target,bool bDisjoint)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507609)

<a id="sym-1508311"></a>

## FOpenGLProfiler::Setup

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1158 · prototype

```
void FOpenGLProfiler::Setup()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507606)

<a id="sym-1508312"></a>

## FOpenGLProfiler::Shutdown

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1159 · prototype

```
void FOpenGLProfiler::Shutdown()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507607)

<a id="sym-1508313"></a>

## FOpenGLProfiler::EndFrame

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1161 · prototype

```
void FOpenGLProfiler::EndFrame(FRHIEndFrameArgs const & Args)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507608)

<a id="sym-1508314"></a>

## FOpenGLProfiler::EmplaceEvent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1164 · function

```
TEventType & FOpenGLProfiler::EmplaceEvent(TArgs &&...Args)
```

Границы Ctags · строки 1164–1167

```
1166 Возвращает Current->EventStream.Emplace<TEventType>(Forward<TArgs>(Args)...)
```

<a id="sym-1508315"></a>

## FOpenGLRenderQuery::FQueryPool::operator []

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1193 · function

```
TArray<GLuint> & FOpenGLRenderQuery::FQueryPool::operator [](EType InType)
```

Границы Ctags · строки 1193–1193

```
1193 Возвращает TStaticArray::operator[]((uint32)InType)
```

<a id="sym-1508316"></a>

## FOpenGLRenderQuery::FOpenGLRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1216 · function

```
FOpenGLRenderQuery::FOpenGLRenderQuery(EType Type)
```

AST · строки 1216–1218

```
1217 Инициализирует — : Type(Type)
1218 Пустое тело функции.
```

<a id="sym-1508317"></a>

## FOpenGLRenderQuery::~FOpenGLRenderQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1220 · prototype

```
FOpenGLRenderQuery::~FOpenGLRenderQuery()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508118)

<a id="sym-1508318"></a>

## FOpenGLRenderQuery::AcquireGlQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1222 · prototype

```
void FOpenGLRenderQuery::AcquireGlQuery()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508121)

<a id="sym-1508319"></a>

## FOpenGLRenderQuery::ReleaseGlQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1223 · prototype

```
void FOpenGLRenderQuery::ReleaseGlQuery()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508122)

<a id="sym-1508320"></a>

## FOpenGLRenderQuery::IsLinked

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1225 · function

```
bool FOpenGLRenderQuery::IsLinked() const
```

Результат определяет оператор != для левого операнда Prev и правого операнда nullptr.

AST · строки 1225–1225

```
1225 Возвращает Prev != nullptr
```

<a id="sym-1508321"></a>

## FOpenGLRenderQuery::Begin

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1227 · prototype

```
void FOpenGLRenderQuery::Begin()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508123)

<a id="sym-1508322"></a>

## FOpenGLRenderQuery::End

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1228 · prototype

```
void FOpenGLRenderQuery::End(uint64 * InTarget=nullptr)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508124)

<a id="sym-1508323"></a>

## FOpenGLRenderQuery::GetResult

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1230 · function

```
uint64 FOpenGLRenderQuery::GetResult() const
```

AST · строки 1230–1233

```
1232 Возвращает Result
```

<a id="sym-1508324"></a>

## FOpenGLRenderQuery::CacheResult

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1235 · prototype

```
bool FOpenGLRenderQuery::CacheResult(bool bWait)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508126)

<a id="sym-1508325"></a>

## FOpenGLRenderQuery::PollQueryResults

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1237 · prototype

```
bool FOpenGLRenderQuery::PollQueryResults(FOpenGLRenderQuery * TargetQuery=nullptr)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508130)

<a id="sym-1508326"></a>

## FOpenGLRenderQuery::Cleanup

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1238 · prototype

```
void FOpenGLRenderQuery::Cleanup()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508131)

<a id="sym-1508327"></a>

## FOpenGLRenderQuery::Link

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1241 · prototype

```
void FOpenGLRenderQuery::Link()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508119)

<a id="sym-1508328"></a>

## FOpenGLRenderQuery::Unlink

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1242 · prototype

```
void FOpenGLRenderQuery::Unlink()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508120)

<a id="sym-1508329"></a>

## FOpenGLRenderQuery::SetResult

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1244 · prototype

```
void FOpenGLRenderQuery::SetResult(uint64 Value)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508127)

<a id="sym-1508330"></a>

## FOpenGLRenderQuery::IsCached

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1246 · prototype

```
bool FOpenGLRenderQuery::IsCached()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508125)

<a id="sym-1508331"></a>

## FOpenGLRenderQuery_RHI::FOpenGLRenderQuery_RHI

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1252 · function

```
FOpenGLRenderQuery_RHI::FOpenGLRenderQuery_RHI(ERenderQueryType QueryType)
```

AST · строки 1252–1254

```
1253 Инициализирует — : FOpenGLRenderQuery(QueryType == RQT_Occlusion ? EType::Occlusion : EType::Timestamp)
1254 Пустое тело функции.
```

<a id="sym-1508332"></a>

## FOpenGLRenderQuery_RHI::End_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1256 · function

```
void FOpenGLRenderQuery_RHI::End_TopOfPipe()
```

AST · строки 1256–1259

```
1258 Операция — TOPCounter++
```

<a id="sym-1508333"></a>

## FOpenGLRenderQuery_RHI::GetResult

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1261 · prototype

```
bool FOpenGLRenderQuery_RHI::GetResult(bool bWait,uint64 & OutResult)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508128)

<a id="sym-1508334"></a>

## FOpenGLView::UpdateView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1267 · prototype

```
void FOpenGLView::UpdateView()
```

Явное объявление · строки 1267–1267

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508335"></a>

## FOpenGLUnorderedAccessView::FOpenGLUnorderedAccessView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1273 · prototype

```
FOpenGLUnorderedAccessView::FOpenGLUnorderedAccessView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508676)

<a id="sym-1508336"></a>

## FOpenGLUnorderedAccessView::~FOpenGLUnorderedAccessView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1274 · prototype

```
FOpenGLUnorderedAccessView::~FOpenGLUnorderedAccessView()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508681)

<a id="sym-1508337"></a>

## FOpenGLUnorderedAccessView::GetBaseResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1276 · prototype

```
FOpenGLViewableResource * FOpenGLUnorderedAccessView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508678)

<a id="sym-1508338"></a>

## FOpenGLUnorderedAccessView::UpdateView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1278 · prototype

```
void FOpenGLUnorderedAccessView::UpdateView()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508679)

<a id="sym-1508339"></a>

## FOpenGLUnorderedAccessView::GetBufferSize

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1286 · function

```
uint32 FOpenGLUnorderedAccessView::GetBufferSize() const
```

AST · строки 1286–1289

```
1288 Возвращает IsBuffer() ? GetBuffer()->GetSize() : 0
```

<a id="sym-1508340"></a>

## FOpenGLUnorderedAccessView::IsLayered

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1291 · function

```
bool FOpenGLUnorderedAccessView::IsLayered() const
```

AST · строки 1291–1294

```
1293 Возвращает IsTexture() && (GetTexture()->GetDesc().Dimension == ETextureDimension::Texture3D || GetTexture()->GetDesc().Dimension == ETextureDimension::Texture2DArray)
```

<a id="sym-1508341"></a>

## FOpenGLUnorderedAccessView::GetLayer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1296 · function

```
GLint FOpenGLUnorderedAccessView::GetLayer() const
```

AST · строки 1296–1299

```
1298 Возвращает 0
```

<a id="sym-1508342"></a>

## FOpenGLUnorderedAccessView::Invalidate

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1302 · prototype

```
void FOpenGLUnorderedAccessView::Invalidate()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508680)

<a id="sym-1508343"></a>

## FOpenGLShaderResourceView::FOpenGLShaderResourceView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1309 · prototype

```
FOpenGLShaderResourceView::FOpenGLShaderResourceView(FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508670)

<a id="sym-1508344"></a>

## FOpenGLShaderResourceView::~FOpenGLShaderResourceView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1310 · prototype

```
FOpenGLShaderResourceView::~FOpenGLShaderResourceView()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508675)

<a id="sym-1508345"></a>

## FOpenGLShaderResourceView::GetBaseResource

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1312 · prototype

```
FOpenGLViewableResource * FOpenGLShaderResourceView::GetBaseResource() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508672)

<a id="sym-1508346"></a>

## FOpenGLShaderResourceView::UpdateView

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1314 · prototype

```
void FOpenGLShaderResourceView::UpdateView()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508673)

<a id="sym-1508347"></a>

## FOpenGLShaderResourceView::Invalidate

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1323 · prototype

```
void FOpenGLShaderResourceView::Invalidate()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508674)

<a id="sym-1508348"></a>

## ReleaseOpenGLFramebuffers

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1327 · prototype

```
void ReleaseOpenGLFramebuffers(FRHITexture * TextureRHI)
```

Реализация для этой записи пока не установлена.

<a id="sym-1508349"></a>

## FOpenGLEventQuery::FOpenGLEventQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1334 · prototype

```
FOpenGLEventQuery::FOpenGLEventQuery()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508140)

Комментарий исходника

```
Initialization constructor.
```

<a id="sym-1508350"></a>

## FOpenGLEventQuery::~FOpenGLEventQuery

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1335 · prototype

```
FOpenGLEventQuery::~FOpenGLEventQuery()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508141)

<a id="sym-1508351"></a>

## FOpenGLEventQuery::IssueEvent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1338 · prototype

```
void FOpenGLEventQuery::IssueEvent()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508138)

Комментарий исходника

```
Issues an event for the query to poll.
```

<a id="sym-1508352"></a>

## FOpenGLEventQuery::WaitForCompletion

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1341 · prototype

```
void FOpenGLEventQuery::WaitForCompletion()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508139)

Комментарий исходника

```
Waits for the event query to finish.
```

<a id="sym-1508353"></a>

## FOpenGLViewport::FOpenGLViewport

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1351 · prototype

```
FOpenGLViewport::FOpenGLViewport(class FOpenGLDynamicRHI * InOpenGLRHI,void * InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508781)

<a id="sym-1508354"></a>

## FOpenGLViewport::~FOpenGLViewport

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1352 · prototype

```
FOpenGLViewport::~FOpenGLViewport()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508784)

<a id="sym-1508355"></a>

## FOpenGLViewport::Resize

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1354 · prototype

```
void FOpenGLViewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508787)

<a id="sym-1508356"></a>

## FOpenGLViewport::GetSizeXY

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1357 · function

```
FIntPoint FOpenGLViewport::GetSizeXY() const
```

Возвращает результат FIntPoint с аргументами SizeX, SizeY. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1357–1357

```
1357 Возвращает FIntPoint(SizeX, SizeY)
```

<a id="sym-1508357"></a>

## FOpenGLViewport::GetBackBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1358 · function

```
FOpenGLTexture * FOpenGLViewport::GetBackBuffer() const
```

AST · строки 1358–1358

```
1358 Возвращает BackBuffer
```

<a id="sym-1508358"></a>

## FOpenGLViewport::IsFullscreen

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1359 · function

```
bool FOpenGLViewport::IsFullscreen(void) const
```

AST · строки 1359–1359

```
1359 Возвращает bIsFullscreen
```

<a id="sym-1508359"></a>

## FOpenGLViewport::WaitForFrameEventCompletion

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1361 · prototype

```
void FOpenGLViewport::WaitForFrameEventCompletion()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508785)

<a id="sym-1508360"></a>

## FOpenGLViewport::IssueFrameEvent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1362 · prototype

```
void FOpenGLViewport::IssueFrameEvent()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508786)

<a id="sym-1508361"></a>

## FOpenGLViewport::GetNativeWindow

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1364 · prototype

```
void * FOpenGLViewport::GetNativeWindow(void ** AddParam) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508790)

<a id="sym-1508362"></a>

## FOpenGLViewport::GetGLContext

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1366 · function

```
struct:FPlatformOpenGLContext * FOpenGLViewport::GetGLContext() const
```

AST · строки 1366–1366

```
1366 Возвращает OpenGLContext
```

<a id="sym-1508363"></a>

## FOpenGLViewport::GetOpenGLRHI

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1367 · function

```
FOpenGLDynamicRHI * FOpenGLViewport::GetOpenGLRHI() const
```

AST · строки 1367–1367

```
1367 Возвращает OpenGLRHI
```

<a id="sym-1508364"></a>

## FOpenGLViewport::GetGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1369 · function

```
struct:FPlatformOpenGLSurfaceContext * FOpenGLViewport::GetGLSurfaceContext() const
```

AST · строки 1369–1369

```
1369 Возвращает OpenGLSurfaceContext
```

<a id="sym-1508365"></a>

## FOpenGLViewport::SetCustomPresent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1371 · function

```
void FOpenGLViewport::SetCustomPresent(FRHICustomPresent * InCustomPresent)
```

Выполняет присваивание CustomPresent из InCustomPresent. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1371–1374

```
1373 Записывает в CustomPresent значение InCustomPresent
```

<a id="sym-1508366"></a>

## FOpenGLViewport::GetCustomPresent

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1375 · function

```
FRHICustomPresent * FOpenGLViewport::GetCustomPresent() const
```

Возвращает результат CustomPresent.GetReference без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1375–1375

```
1375 Возвращает CustomPresent.GetReference()
```

<a id="sym-1508367"></a>

## FOpenGLViewport::GetWindowHandle

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1377 · function

```
void * FOpenGLViewport::GetWindowHandle()
```

AST · строки 1377–1377

```
1377 Возвращает WindowHandle
```

<a id="sym-1508368"></a>

## FOpenGLGPUFence::FGLSync::FGLSync

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1408 · prototype

```
FOpenGLGPUFence::FGLSync::FGLSync()
```

Явное объявление · строки 1408–1408

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1508369"></a>

## FOpenGLGPUFence::FGLSync::FGLSync

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1409 · function

```
FOpenGLGPUFence::FGLSync::FGLSync(FGraphEventRef Event,UGLsync GLSync)
```

AST · строки 1409–1412

```
1410 Инициализирует — : Event(MoveTemp(Event)) , GLSync(GLSync)
1412 Пустое тело функции.
```

<a id="sym-1508370"></a>

## FOpenGLGPUFence::PollFencesUntil

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1416 · prototype

```
void FOpenGLGPUFence::PollFencesUntil(FGraphEvent * Target)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508147)

<a id="sym-1508371"></a>

## FOpenGLGPUFence::FOpenGLGPUFence

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1421 · prototype

```
FOpenGLGPUFence::FOpenGLGPUFence(FName InName)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508142)

<a id="sym-1508372"></a>

## FOpenGLGPUFence::Clear

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1423 · prototype

```
void FOpenGLGPUFence::Clear()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508143)

<a id="sym-1508373"></a>

## FOpenGLGPUFence::Poll

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1424 · prototype

```
bool FOpenGLGPUFence::Poll() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508144)

<a id="sym-1508374"></a>

## FOpenGLGPUFence::Wait

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1425 · prototype

```
void FOpenGLGPUFence::Wait(FRHICommandListImmediate & RHICmdList,FRHIGPUMask GPUMask) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508145)

<a id="sym-1508375"></a>

## FOpenGLGPUFence::WriteGPUFence_TopOfPipe

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1427 · prototype

```
void FOpenGLGPUFence::WriteGPUFence_TopOfPipe(FRHICommandListBase & RHICmdList)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508148)

<a id="sym-1508376"></a>

## FOpenGLGPUFence::PollFences

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1429 · function

```
void FOpenGLGPUFence::PollFences()
```

Передаёт управление PollFencesUntil с аргументами nullptr. Сам вызов записан как отдельная инструкция.

AST · строки 1429–1432

```
1431 Вызывает PollFencesUntil(nullptr)
```

<a id="sym-1508377"></a>

## FOpenGLStagingBuffer::FOpenGLStagingBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1439 · function

```
FOpenGLStagingBuffer::FOpenGLStagingBuffer()
```

AST · строки 1439–1442

```
1439 Инициализирует — : FRHIStagingBuffer()
1441 Вызывает Initialize()
```

<a id="sym-1508378"></a>

## FOpenGLStagingBuffer::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1447 · prototype

```
void * FOpenGLStagingBuffer::Lock(uint32 Offset,uint32 NumBytes)
```

[Разбор связанной реализации](symbols-1508.md#sym-1507473)

Комментарий исходника

```
Locks the shadow of VertexBuffer for read. This will stall the RHI thread.
```

<a id="sym-1508379"></a>

## FOpenGLStagingBuffer::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1450 · prototype

```
void FOpenGLStagingBuffer::Unlock()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507475)

Комментарий исходника

```
Unlocks the shadow. This is an error if it was not locked previously.
```

<a id="sym-1508380"></a>

## FOpenGLStagingBuffer::GetGPUSizeBytes

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1452 · function

```
uint64 FOpenGLStagingBuffer::GetGPUSizeBytes() const
```

AST · строки 1452–1452

```
1452 Возвращает ShadowSize
```

<a id="sym-1508381"></a>

## FOpenGLStagingBuffer::Initialize

Source/Runtime/OpenGLDrv/Private/OpenGLResources.h, строка 1454 · prototype

```
void FOpenGLStagingBuffer::Initialize()
```

[Разбор связанной реализации](symbols-1508.md#sym-1507470)

<a id="sym-1508382"></a>

## ReportShaderCompileFailures

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 132 · function

```
bool ReportShaderCompileFailures()
```

AST · строки 132–145

```
134 Объявляет — bool bReportCompileFailures = true;
135 Ветка препроцессора — #if PLATFORM_ANDROID
136   Объявляет — const FString * ConfigRulesReportGLShaderCompileFailures = FAndroidMisc::GetConfigRulesVariable(TEXT("ReportGLShaderCompileFailures"));
137   Записывает в bReportCompileFailures значение ConfigRulesReportGLShaderCompileFailures == nullptr || ConfigRulesReportGLShaderCompileFailures->Equals("true", ESearchCase::IgnoreCase)
140 Ветка препроцессора — #if VERIFY_GL_SHADER_COMPILE
141   Возвращает bReportCompileFailures
142   Ветка препроцессора — #else
143     Возвращает false
```

<a id="sym-1508383"></a>

## ReportProgramLinkFailures

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 147 · function

```
bool ReportProgramLinkFailures()
```

AST · строки 147–160

```
149 Объявляет — bool bReportLinkFailures = true;
150 Ветка препроцессора — #if PLATFORM_ANDROID
151   Объявляет — const FString* ConfigRulesReportGLProgramLinkFailures = FAndroidMisc::GetConfigRulesVariable(TEXT("ReportGLProgramLinkFailures"));
152   Записывает в bReportLinkFailures значение ConfigRulesReportGLProgramLinkFailures == nullptr || ConfigRulesReportGLProgramLinkFailures->Equals("true", ESearchCase::IgnoreCase)
155 Ветка препроцессора — #if VERIFY_GL_SHADER_LINK
156   Возвращает bReportLinkFailures
157   Ветка препроцессора — #else
158     Возвращает false
```

<a id="sym-1508384"></a>

## FOpenGLBinaryCacheStats::IsEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 176 · function

```
bool FOpenGLBinaryCacheStats::IsEnabled()
```

AST · строки 176–180

```
178 Объявляет — static bool bEnabled = FParse::Param(FCommandLine::Get(), TEXT("openglprecachestats"));
179 Возвращает bEnabled
```

<a id="sym-1508385"></a>

## FOpenGLBinaryCacheStats::Get

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 182 · function

```
FOpenGLBinaryCacheStats & FOpenGLBinaryCacheStats::Get()
```

Границы Ctags · строки 182–182

```
182 Объявляет — static FOpenGLBinaryCacheStats CacheStats;
182 Возвращает CacheStats
```

<a id="sym-1508386"></a>

## FOpenGLBinaryCacheStats::MarkStartTime

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 184 · function

```
void FOpenGLBinaryCacheStats::MarkStartTime(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 184–188

```
186 Объявляет — FScopeLock Lock(&CacheStatsCS);
187 Записывает в KeyToTimes.FindOrAdd(ProgramKey).StartTime значение FPlatformTime::Seconds()
```

<a id="sym-1508387"></a>

## FOpenGLBinaryCacheStats::MarkCompileFinishTime

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 190 · function

```
void FOpenGLBinaryCacheStats::MarkCompileFinishTime(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 190–207

```
192 Объявляет — FScopeLock Lock(&CacheStatsCS);
193 Объявляет — FProgramUseTimes& ProgramTime = KeyToTimes.FindOrAdd(ProgramKey);
194 Если (!ProgramTime.UsedTime && !ProgramTime.CompileTime)
196   Объявляет — double CurrentTime = FPlatformTime::Seconds();
197   Если (!ProgramTime.StartTime)
199     Записывает в ProgramTime.StartTime значение CurrentTime
200     Операция — PreloadedBinaries++
203   Записывает в ProgramTime.CompileTime значение CurrentTime
205   Обновляет CombinedCompileTime операцией += с ProgramTime.CompileTime - ProgramTime.StartTime
```

<a id="sym-1508388"></a>

## FOpenGLBinaryCacheStats::MarkCacheMissedTime

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 209 · function

```
void FOpenGLBinaryCacheStats::MarkCacheMissedTime(const FOpenGLProgramKey & ProgramKey,bool bLogOnFirstUse)
```

AST · строки 209–232

```
211 Объявляет — FScopeLock Lock(&CacheStatsCS);
212 Объявляет — FProgramUseTimes& ProgramTimes = KeyToTimes.FindOrAdd(ProgramKey);
213 Объявляет — double CurrentTime = FPlatformTime::Seconds();
214 Если (!ProgramTimes.UsedTime)
216   Записывает в bLogMe значение true
217   Записывает в ProgramTimes.UsedTime значение CurrentTime
219   Если (!ProgramTimes.StartTime)
221     Операция — TotalMisses++
222     Вызывает UE_CLOGF(bLogOnFirstUse, LogRHI, Log, "BinaryCacheUsage: Program %ls was not in the binary cache when first used.", *ProgramKey.ToString())
224   Иначе
224     Если (!ProgramTimes.CompileTime)
226       Операция — TotalEarlyUses++
227       Объявляет — double TimeToUse = CurrentTime - ProgramTimes.StartTime;
228       Обновляет CombinedEarlyTimeToUse операцией += с TimeToUse
229       Вызывает UE_CLOGF(bLogOnFirstUse, LogRHI, Log, "BinaryCacheUsage: Program %ls was used too early, binary compile was not ready when first used. Span between compile and use: %f", *ProgramKey.ToString(), (float)TimeToUse)
```

<a id="sym-1508389"></a>

## FOpenGLBinaryCacheStats::MarkCacheUse

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 234 · function

```
void FOpenGLBinaryCacheStats::MarkCacheUse(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 234–248

```
236 Объявляет — FScopeLock Lock(&CacheStatsCS);
238 Объявляет — FProgramUseTimes& ProgramTime = KeyToTimes.FindChecked(ProgramKey);
240 Если (!ProgramTime.UsedTime)
242   Вызывает check(ProgramTime.StartTime && ProgramTime.CompileTime)
244   Объявляет — double CurrentTime = FPlatformTime::Seconds();
245   Записывает в ProgramTime.UsedTime значение CurrentTime
246   Операция — TotalHits++
```

<a id="sym-1508390"></a>

## FOpenGLBinaryCacheStats::LogStats

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 250 · function

```
void FOpenGLBinaryCacheStats::LogStats()
```

AST · строки 250–267

```
252 Объявляет — FScopeLock Lock(&CacheStatsCS);
253 Объявляет — const float AvgEarlyTimeToUse = TotalEarlyUses ? (float)(CombinedEarlyTimeToUse / (double)TotalEarlyUses) : 0.0f;
254 Объявляет — const uint32 CompiledBinaries = KeyToTimes.Num() - (TotalEarlyUses + TotalMisses + PreloadedBinaries);
255 Объявляет — const float AvgCompileTime = CompiledBinaries ? (float)(CombinedCompileTime / (double)(CompiledBinaries)) : 0.0f;
257 Вызывает UE_CLOGF(bLogMe, LogRHI, Log, "BinaryCacheUsage: %d programs seen, %d preloaded, %d used in time, %d used before compile finished (avg early miss time span %f), %d programs used were not in the cache. %f avg compile time", KeyToTimes.Num(), PreloadedBinaries, TotalHits, TotalEarlyUses, AvgEarlyTimeToUse, TotalMisses, AvgCompileTime )
266 Записывает в bLogMe значение false
```

<a id="sym-1508391"></a>

## IsPrecachingEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 297 · function

```
bool IsPrecachingEnabled()
```

AST · строки 297–301

```
299 Объявляет — static const auto CVarPSOPrecaching = IConsoleManager::Get().FindConsoleVariable(TEXT("r.PSOPrecaching"));
300 Возвращает CVarPSOPrecaching && (CVarPSOPrecaching->GetInt() != 0)
```

<a id="sym-1508392"></a>

## ShouldCacheAllProgramBinaries

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 303 · function

```
bool ShouldCacheAllProgramBinaries()
```

AST · строки 303–306

```
305 Возвращает IsPrecachingEnabled() && GCacheAllProgramBinaries
```

<a id="sym-1508393"></a>

## PrintProgramStats

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 311 · function

```
void PrintProgramStats()
```

AST · строки 311–314

```
313 Вызывает FPlatformMisc::LowLevelOutputDebugStringf(TEXT(" --- Programs Num: %d, Size: %d \n"), GNumPrograms, GCurrentDriverProgramBinaryAllocation)
```

<a id="sym-1508394"></a>

## SetNewProgramStats

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 322 · function

```
void SetNewProgramStats(GLuint Program)
```

AST · строки 322–340

```
324 Вызывает VERIFY_GL_SCOPE()
326 Ветка препроцессора — #if STATS | VERIFY_GL_SHADER_LINK
327   Объявляет — GLint BinaryLength = 0;
328   Вызывает glGetProgramiv(Program, GL_PROGRAM_BINARY_LENGTH, &BinaryLength)
331 Ветка препроцессора — #if STATS
332   Вызывает INC_MEMORY_STAT_BY(STAT_OpenGLProgramBinaryMemory, BinaryLength)
333   Вызывает INC_DWORD_STAT(STAT_OpenGLProgramCount)
336 Операция — GNumPrograms++
337 Ветка препроцессора — #if VERIFY_GL_SHADER_LINK
338   Обновляет GCurrentDriverProgramBinaryAllocation операцией += с BinaryLength
```

<a id="sym-1508395"></a>

## SetDeletedProgramStats

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 342 · function

```
void SetDeletedProgramStats(GLuint Program)
```

AST · строки 342–359

```
344 Вызывает VERIFY_GL_SCOPE()
345 Ветка препроцессора — #if STATS | VERIFY_GL_SHADER_LINK
346   Объявляет — GLint BinaryLength = 0;
347   Вызывает glGetProgramiv(Program, GL_PROGRAM_BINARY_LENGTH, &BinaryLength)
350 Ветка препроцессора — #if STATS
351   Вызывает DEC_MEMORY_STAT_BY(STAT_OpenGLProgramBinaryMemory, BinaryLength)
352   Вызывает DEC_DWORD_STAT(STAT_OpenGLProgramCount)
355 Ветка препроцессора — #if VERIFY_GL_SHADER_LINK
356   Обновляет GCurrentDriverProgramBinaryAllocation операцией -= с BinaryLength
358 Операция — GNumPrograms--
```

<a id="sym-1508396"></a>

## FOpenGLShaderParameterCache::FRange::MarkDirtyRange

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 364 · function

```
void FOpenGLShaderParameterCache::FRange::MarkDirtyRange(uint32 NewStartVector,uint32 NewNumVectors)
```

Границы Ctags · строки 364–382

```
366 Если (NumVectors > 0)
368   Объявляет — uint32 High = StartVector + NumVectors;
369   Объявляет — uint32 NewHigh = NewStartVector + NewNumVectors;
371   Объявляет — uint32 MaxVector = FMath::Max(High, NewHigh);
372   Объявляет — uint32 MinVector = FMath::Min(StartVector, NewStartVector);
374   Записывает в StartVector значение MinVector
375   Записывает в NumVectors значение (MaxVector - MinVector) + 1
377 Иначе
379   Записывает в StartVector значение NewStartVector
380   Записывает в NumVectors значение NewNumVectors
```

<a id="sym-1508397"></a>

## VerifyLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 387 · function

```
bool VerifyLinkedProgram(GLuint Program)
```

AST · строки 387–427

```
389 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderLinkVerifyTime)
390 Вызывает VERIFY_GL_SCOPE()
392 Объявляет — GLint LinkStatus = 0;
393 Вызывает glGetProgramiv(Program, GL_LINK_STATUS, &LinkStatus)
394 Если (LinkStatus != GL_TRUE)
396   Если (ReportProgramLinkFailures())
398     Объявляет — GLenum LastGLError = glGetError();
399     Объявляет — GLint LogLength;
400     Объявляет — ANSICHAR DefaultLog[] = "No log";
401     Объявляет — ANSICHAR *CompileLog = DefaultLog;
402     Вызывает glGetProgramiv(Program, GL_INFO_LOG_LENGTH, &LogLength)
403     Если (LogLength > 1)
405       Записывает в CompileLog значение (ANSICHAR *)FMemory::Malloc(LogLength)
406       Вызывает glGetProgramInfoLog(Program, LogLength, NULL, CompileLog)
408     Вызывает UE_LOGF(LogRHI, Error, "Failed to link program. Current total programs: %d program binary bytes, last gl error 0x%X, drvalloc %d\n  log:\n%ls", GNumPrograms, LastGLError, GCurrentDriverProgramBinaryAllocation, ANSI_TO_TCHAR(CompileLog))
414     Если (LogLength > 1)
416       Вызывает FMemory::Free(CompileLog)
419   Иначе
421     Вызывает UE_LOGF(LogRHI, Error, "Failed to link program. Current total programs:%d", GNumPrograms)
424   Возвращает CVarIgnoreLinkFailure.GetValueOnAnyThread() == 1
426 Возвращает true
```

<a id="sym-1508398"></a>

## FOpenGLCompiledShaderValue::FOpenGLCompiledShaderValue

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 436 · function

```
FOpenGLCompiledShaderValue::FOpenGLCompiledShaderValue()
```

AST · строки 436–438

```
437 Пустое тело функции.
```

<a id="sym-1508399"></a>

## FOpenGLCompiledShaderValue::~FOpenGLCompiledShaderValue

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 439 · function

```
FOpenGLCompiledShaderValue::~FOpenGLCompiledShaderValue()
```

AST · строки 439–443

```
441 Обновляет StatTotalStoredSize операцией -= с GlslCode.Num()
442 Обновляет StatTotalUncompressedSize операцией -= с UncompressedSize == -1 ? GlslCode.Num() : UncompressedSize
```

<a id="sym-1508400"></a>

## FOpenGLCompiledShaderValue::GetUncompressedShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 447 · function

```
TArray<ANSICHAR> FOpenGLCompiledShaderValue::GetUncompressedShader() const
```

AST · строки 447–472

```
449 Объявляет — TArray<ANSICHAR> OutGlslCode;
451 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_glUncompressShader)
453 Если (UncompressedSize != -1)
455   Вызывает OutGlslCode.Empty(UncompressedSize)
456   Вызывает OutGlslCode.SetNum(UncompressedSize)
458   Объявляет — bool bResult = FCompression::UncompressMemory( CompressionMethod, (void*)OutGlslCode.GetData(), UncompressedSize, (void*)GlslCode.GetData(), GlslCode.Num());
465   Вызывает check(bResult)
467 Иначе
469   Записывает в OutGlslCode значение GlslCode
471 Возвращает OutGlslCode
```

<a id="sym-1508401"></a>

## FOpenGLCompiledShaderValue::HasCode

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 477 · function

```
bool FOpenGLCompiledShaderValue::HasCode() const
```

AST · строки 477–477

```
477 Возвращает !GlslCode.IsEmpty()
```

<a id="sym-1508402"></a>

## FOpenGLCompiledShaderValue::CompressShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 479 · function

```
void FOpenGLCompiledShaderValue::CompressShader(const TArray<ANSICHAR> & InGlslCode)
```

AST · строки 479–513

```
481 Операция — static_assert(sizeof(InGlslCode[0]) == sizeof(uint8), "expecting shader code type to be byte.");
482 Вызывает check(GlslCode.IsEmpty())
484 Записывает в UncompressedSize значение InGlslCode.Num()
485 Объявляет — int32 CompressedSize = FCompression::CompressMemoryBound(CompressionMethod, UncompressedSize);
487 Вызывает GlslCode.Empty(CompressedSize)
488 Вызывает GlslCode.SetNumUninitialized(CompressedSize)
490 Объявляет — bool bCompressed = FCompression::CompressMemory( CompressionMethod, (void*)GlslCode.GetData(), CompressedSize, (void*)InGlslCode.GetData(), UncompressedSize, COMPRESS_BiasSpeed);
498 Если (bCompressed)
501   Вызывает GlslCode.SetNum(CompressedSize, EAllowShrinking::Yes)
503 Иначе
505   Записывает в GlslCode значение InGlslCode
506   Записывает в UncompressedSize значение -1
509 Обновляет StatTotalStoredSize операцией += с GlslCode.Num()
510 Обновляет StatTotalUncompressedSize операцией += с UncompressedSize == -1 ? GlslCode.Num() : UncompressedSize
```

<a id="sym-1508403"></a>

## GetOpenGLCompiledShaderCache

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 527 · function

```
FOpenGLCompiledShaderCache & GetOpenGLCompiledShaderCache()
```

Границы Ctags · строки 527–531

```
529 Объявляет — static FOpenGLCompiledShaderCache CompiledShaderCache;
530 Возвращает CompiledShaderCache
```

<a id="sym-1508404"></a>

## ShaderNameFromShaderType

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 536 · function

```
const TCHAR * ShaderNameFromShaderType(GLenum ShaderType)
```

AST · строки 536–546

```
538 Выбор ветви — switch(ShaderType)
540   Ветка GL_VERTEX_SHADER
540     Возвращает TEXT("vertex")
541   Ветка GL_FRAGMENT_SHADER
541     Возвращает TEXT("fragment")
542   Ветка GL_GEOMETRY_SHADER
542     Возвращает TEXT("geometry")
543   Ветка GL_COMPUTE_SHADER
543     Возвращает TEXT("compute")
544   Ветка default
544     Возвращает NULL
```

<a id="sym-1508405"></a>

## __anon311314420111::AppendCString

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 552 · function

```
void __anon311314420111::AppendCString(TArray<ANSICHAR> & Dest,const ANSICHAR * Source)
```

AST · строки 552–562

```
554 Если (Dest.Num() > 0)
556   Вызывает Dest.Insert(Source, FCStringAnsi::Strlen(Source), Dest.Num() - 1)
558 Иначе
560   Вызывает Dest.Append(Source, FCStringAnsi::Strlen(Source) + 1)
```

<a id="sym-1508406"></a>

## __anon311314420111::ReplaceCString

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 564 · function

```
void __anon311314420111::ReplaceCString(TArray<ANSICHAR> & Dest,const ANSICHAR * Source,const ANSICHAR * Replacement)
```

AST · строки 564–577

```
566 Объявляет — int32 SourceLen = FCStringAnsi::Strlen(Source);
567 Объявляет — int32 ReplacementLen = FCStringAnsi::Strlen(Replacement);
568 Объявляет — int32 FoundIndex = 0;
569 Цикл — for (const ANSICHAR * FoundPointer = FCStringAnsi::Strstr(Dest.GetData(), Source); nullptr != FoundPointer; FoundPointer = FCStringAnsi::Strstr(Dest.GetData()+FoundIndex+ReplacementLen, Source))
573   Записывает в FoundIndex значение FoundPointer - Dest.GetData()
574   Вызывает Dest.RemoveAt(FoundIndex, SourceLen)
575   Вызывает Dest.Insert(Replacement, ReplacementLen, FoundIndex)
```

<a id="sym-1508407"></a>

## __anon311314420111::CStringEndOfLine

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 579 · function

```
const ANSICHAR * __anon311314420111::CStringEndOfLine(const ANSICHAR * Text)
```

AST · строки 579–587

```
581 Объявляет — const ANSICHAR * LineEnd = FCStringAnsi::Strchr(Text, '\n');
582 Если (nullptr == LineEnd)
584   Записывает в LineEnd значение Text + FCStringAnsi::Strlen(Text)
586 Возвращает LineEnd
```

<a id="sym-1508408"></a>

## __anon311314420111::CStringIsBlankLine

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 589 · function

```
bool __anon311314420111::CStringIsBlankLine(const ANSICHAR * Text)
```

AST · строки 589–600

```
591 Цикл с условием — while (!FCharAnsi::IsLinebreak(*Text))
593   Если (!FCharAnsi::IsWhitespace(*Text))
595     Возвращает false
597   Операция — ++Text
599 Возвращает true
```

<a id="sym-1508409"></a>

## __anon311314420111::CStringCountOccurances

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 602 · function

```
int __anon311314420111::CStringCountOccurances(TArray<ANSICHAR> & Source,const ANSICHAR * TargetString)
```

AST · строки 602–616

```
604 Объявляет — int32 TargetLen = FCStringAnsi::Strlen(TargetString);
605 Объявляет — int Count = 0;
606 Объявляет — int32 FoundIndex = 0;
607 Цикл — for (const ANSICHAR * FoundPointer = FCStringAnsi::Strstr(Source.GetData(), TargetString); nullptr != FoundPointer; FoundPointer = FCStringAnsi::Strstr(Source.GetData() + FoundIndex, TargetString))
611   Записывает в FoundIndex значение FoundPointer - Source.GetData()
612   Обновляет FoundIndex операцией += с TargetLen
613   Операция — Count++
615 Возвращает Count
```

<a id="sym-1508410"></a>

## __anon311314420111::MoveHashLines

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 618 · function

```
bool __anon311314420111::MoveHashLines(TArray<ANSICHAR> & Dest,TArray<ANSICHAR> & Source)
```

AST · строки 618–660

```
621 Объявляет — const ANSICHAR * LineStart = Source.GetData();
622 Цикл — for (bool FoundNonHashLine = false; !FoundNonHashLine;)
624   Объявляет — const ANSICHAR * LineEnd = CStringEndOfLine(LineStart);
625   Если (LineStart[0] != '#' && !CStringIsBlankLine(LineStart))
627     Записывает в FoundNonHashLine значение true
629   Иначе
629     Если (LineEnd[0] == '\n')
631       Записывает в LineStart значение LineEnd + 1
633     Иначе
635       Записывает в LineStart значение LineEnd
640 Если (LineStart > Source.GetData())
642   Объявляет — int32 LineLength = LineStart - Source.GetData();
643   Если (Dest.Num() > 0)
645     Вызывает Dest.Insert(Source.GetData(), LineLength, Dest.Num() - 1)
647   Иначе
649     Вызывает Dest.Append(Source.GetData(), LineLength)
650     Вызывает Dest.Append("", 1)
652   Если (Dest.Last(1) != '\n')
654     Вызывает Dest.Insert("\n", 1, Dest.Num() - 1)
656   Вызывает Source.RemoveAt(0, LineStart - Source.GetData())
657   Возвращает true
659 Возвращает false
```

<a id="sym-1508411"></a>

## PE_AppendCString

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 664 · function

```
void PE_AppendCString(TArray<ANSICHAR> & Dest,const ANSICHAR * Source)
```

Передаёт управление AppendCString с аргументами Dest, Source. Сам вызов записан как отдельная инструкция.

AST · строки 664–667

```
666 Вызывает AppendCString(Dest, Source)
```

<a id="sym-1508412"></a>

## PE_ReplaceCString

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 669 · function

```
void PE_ReplaceCString(TArray<ANSICHAR> & Dest,const ANSICHAR * Source,const ANSICHAR * Replacement)
```

Передаёт управление ReplaceCString с аргументами Dest, Source, Replacement. Сам вызов записан как отдельная инструкция.

AST · строки 669–672

```
671 Вызывает ReplaceCString(Dest, Source, Replacement)
```

<a id="sym-1508413"></a>

## GetTypeHash

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 674 · function

```
uint32 GetTypeHash(FAnsiCharArray const & CharArray)
```

AST · строки 674–677

```
676 Возвращает FCrc::MemCrc32(CharArray.GetData(), CharArray.Num() * sizeof(ANSICHAR))
```

<a id="sym-1508414"></a>

## VerifyShaderCompilation

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 681 · function

```
bool VerifyShaderCompilation(GLuint Resource,const ANSICHAR * GlslCodeString)
```

AST · строки 681–728

```
683 Вызывает VERIFY_GL_SCOPE()
685 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderCompileVerifyTime)
687 Объявляет — GLint CompileStatus;
688 Вызывает glGetShaderiv(Resource, GL_COMPILE_STATUS, &CompileStatus)
689 Если (CompileStatus != GL_TRUE)
691   Если (ReportShaderCompileFailures())
693     Объявляет — GLint LogLength;
694     Объявляет — ANSICHAR DefaultLog[] = "No log";
695     Объявляет — ANSICHAR *CompileLog = DefaultLog;
696     Вызывает glGetShaderiv(Resource, GL_INFO_LOG_LENGTH, &LogLength)
697     Ветка препроцессора — #if PLATFORM_ANDROID
698       Если ( LogLength == 0 )
703         Записывает в LogLength значение 4096
706     Если (LogLength > 1)
708       Записывает в CompileLog значение (ANSICHAR *)FMemory::Malloc(LogLength)
709       Вызывает glGetShaderInfoLog(Resource, LogLength, NULL, CompileLog)
712     Если (GlslCodeString)
714       Вызывает UE_LOGF(LogRHI,Error,"Shader:\n%ls", ANSI_TO_TCHAR(GlslCodeString))
717     Вызывает UE_LOGF(LogRHI,Error,"Failed to compile shader. Compile log:\n%ls", ANSI_TO_TCHAR(CompileLog))
718     Если (LogLength > 1)
720       Вызывает FMemory::Free(CompileLog)
724   Возвращает CVarIgnoreShaderCompileFailure.GetValueOnAnyThread() == 1
727 Возвращает true
```

<a id="sym-1508415"></a>

## GetOpenGLShaderDeviceCapabilities

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 730 · function

```
const FOpenGLShaderDeviceCapabilities & GetOpenGLShaderDeviceCapabilities()
```

Границы Ctags · строки 730–741

```
732 Объявляет — static bool bInitialized = false;
734 Объявляет — static FOpenGLShaderDeviceCapabilities Capabilities;
735 Если ( !bInitialized )
737   Вызывает GetCurrentOpenGLShaderDeviceCapabilities(Capabilities)
738   Записывает в bInitialized значение true
740 Возвращает Capabilities
```

<a id="sym-1508416"></a>

## GLSLToPlatform

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 743 · function

```
void GLSLToPlatform(const FOpenGLCodeHeader & Header,GLenum TypeEnum,FAnsiCharArray & GlslCodeOriginal,FAnsiCharArray & GlslPlatformCodeOUT)
```

AST · строки 743–749

```
745 Объявляет — const FOpenGLShaderDeviceCapabilities& Capabilities = GetOpenGLShaderDeviceCapabilities();
748 Вызывает GLSLToDeviceCompatibleGLSL(GlslCodeOriginal, Header.ShaderName, TypeEnum, Capabilities, GlslPlatformCodeOUT)
```

<a id="sym-1508417"></a>

## FOpenGLShader::Compile

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 754 · function

```
void FOpenGLShader::Compile(GLenum TypeEnum)
```

AST · строки 754–778

```
756 Вызывает VERIFY_GL_SCOPE()
757 Объявляет — FScopeLock Lock(&GCompiledShaderCacheCS);
759 Объявляет — FOpenGLCompiledShaderValue& FoundShader = GetOpenGLCompiledShaderCache().FindOrAdd(ShaderCodeKey);
760 Записывает в Resource значение FoundShader.Resource
762 Если (Resource == 0)
764   Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderCompileTime)
765   Записывает в Resource значение FOpenGL::CreateShader(TypeEnum)
767   Объявляет — TArray<ANSICHAR> UncompressedShaderCode = FoundShader.GetUncompressedShader();
768   Объявляет — int32 GlslCodeLength = UncompressedShaderCode.Num() - 1;
769   Объявляет — const ANSICHAR* UncompressedGlslCodeString = UncompressedShaderCode.GetData();
770   Вызывает glShaderSource(Resource, 1, (const GLchar**)&UncompressedGlslCodeString, &GlslCodeLength)
771   Вызывает glCompileShader(Resource)
773   Объявляет — const bool bSuccessfullyCompiled = VerifyShaderCompilation(Resource, UncompressedGlslCodeString);
774   Вызывает ensure(bSuccessfullyCompiled)
776   Записывает в FoundShader.Resource значение Resource
```

<a id="sym-1508418"></a>

## GetCurrentOpenGLShaderDeviceCapabilities

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 780 · function

```
void GetCurrentOpenGLShaderDeviceCapabilities(FOpenGLShaderDeviceCapabilities & Capabilities)
```

AST · строки 780–809

```
782 Вызывает FMemory::Memzero(Capabilities)
784 Ветка препроцессора — #if PLATFORM_DESKTOP
785   Записывает в Capabilities.TargetPlatform значение EOpenGLShaderTargetPlatform::OGLSTP_Desktop
786   Если (FOpenGL::IsAndroidGLESCompatibilityModeEnabled())
788     Записывает в Capabilities.TargetPlatform значение EOpenGLShaderTargetPlatform::OGLSTP_Android
789     Записывает в Capabilities.bRequiresARMShaderFramebufferFetchDepthStencilUndef значение false
790     Записывает в Capabilities.bRequiresReadOnlyBuffersWorkaround значение false
791     Записывает в Capabilities.MaxVaryingVectors значение FOpenGL::GetMaxVaryingVectors()
792     Записывает в Capabilities.bRequiresPreciseQualifierWorkaround значение false
795   Ветка препроцессора — #elif PLATFORM_ANDROID
796     Записывает в Capabilities.TargetPlatform значение EOpenGLShaderTargetPlatform::OGLSTP_Android
797     Записывает в Capabilities.bRequiresReadOnlyBuffersWorkaround значение FOpenGL::RequiresReadOnlyBuffersWorkaround()
798     Записывает в Capabilities.bRequiresARMShaderFramebufferFetchDepthStencilUndef значение FOpenGL::RequiresARMShaderFramebufferFetchDepthStencilUndef()
799     Записывает в Capabilities.MaxVaryingVectors значение FOpenGL::GetMaxVaryingVectors()
800     Записывает в Capabilities.bRequiresDisabledEarlyFragmentTests значение FOpenGL::RequiresDisabledEarlyFragmentTests()
801     Записывает в Capabilities.bRequiresPreciseQualifierWorkaround значение FOpenGL::RequiresPreciseQualifierWorkaround()
802     Записывает в Capabilities.bRequiresControlFlowOptimizerWorkaround значение GbInjectFragmentControlFlowHint
803     Ветка препроцессора — #elif PLATFORM_IOS
804       Записывает в Capabilities.TargetPlatform значение EOpenGLShaderTargetPlatform::OGLSTP_iOS
805       Ветка препроцессора — #else
806         Вызывает FOpenGL::PE_GetCurrentOpenGLShaderDeviceCapabilities(Capabilities)
808 Записывает в Capabilities.MaxRHIShaderPlatform значение GMaxRHIShaderPlatform
```

<a id="sym-1508419"></a>

## GLSLToDeviceCompatibleGLSL

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 811 · function

```
void GLSLToDeviceCompatibleGLSL(FAnsiCharArray & GlslCodeOriginal,const FString & ShaderName,GLenum TypeEnum,const FOpenGLShaderDeviceCapabilities & Capabilities,FAnsiCharArray & GlslCode)
```

AST · строки 811–982

```
813 Если (FOpenGL::PE_GLSLToDeviceCompatibleGLSL(GlslCodeOriginal, ShaderName, TypeEnum, Capabilities, GlslCode))
815   Завершает вызов без значения
818 Вызывает GlslCode.Reserve(GlslCodeOriginal.Num())
821 Объявляет — const bool bEmitMobileMultiView = (FCStringAnsi::Strstr(GlslCodeOriginal.GetData(), "gl_ViewID_OVR") != nullptr);
824 Объявляет — const bool bEmitTextureExternal = (FCStringAnsi::Strstr(GlslCodeOriginal.GetData(), "samplerExternalOES") != nullptr);
826 Объявляет — FAnsiCharArray GlslCodeAfterExtensions;
827 Объявляет — const ANSICHAR* GlslPlaceHolderAfterExtensions = "// end extensions";
828 Объявляет — bool bGlslCodeHasExtensions = CStringCountOccurances(GlslCodeOriginal, GlslPlaceHolderAfterExtensions) == 1;
830 Если (Capabilities.TargetPlatform == EOpenGLShaderTargetPlatform::OGLSTP_Android)
832   Объявляет — const ANSICHAR* ESVersion = "#version 320 es";
834   Объявляет — bool FoundVersion = (FCStringAnsi::Strstr(GlslCodeOriginal.GetData(), ESVersion)) != nullptr;
836   Если (!FoundVersion)
838     Записывает в ESVersion значение "#version 310 es"
841   Вызывает AppendCString(GlslCode, ESVersion)
842   Вызывает AppendCString(GlslCode, "\n")
843   Вызывает ReplaceCString(GlslCodeOriginal, ESVersion, "")
845   Вызывает AppendCString(GlslCode, "#define fma(A, B, C) ((A) * (B) + (C))\n")
848 Если (Capabilities.bRequiresPreciseQualifierWorkaround)
851   Вызывает AppendCString(GlslCode, "#define precise\n")
854 Если (Capabilities.bRequiresReadOnlyBuffersWorkaround)
856   Вызывает ReplaceCString(GlslCodeOriginal, "readonly buffer", "buffer")
859 Если (TypeEnum == GL_FRAGMENT_SHADER && Capabilities.bRequiresDisabledEarlyFragmentTests)
861   Вызывает ReplaceCString(GlslCodeOriginal, "layout(early_fragment_tests) in;", "")
866 Если (TypeEnum == GL_FRAGMENT_SHADER)
868   Если (FOpenGL::SupportsPixelLocalStorage() && FOpenGL::SupportsShaderDepthStencilFetch())
870     Вызывает AppendCString(GlslCode, "#define UE_MRT_PLS 1\n")
872   Иначе
872     Если (FOpenGL::SupportsShaderMRTFramebufferFetch())
874       Вызывает AppendCString(GlslCode, "#define UE_MRT_FRAMEBUFFER_FETCH 1\n")
877   Если (Capabilities.bRequiresControlFlowOptimizerWorkaround)
879     Вызывает ReplaceCString(GlslCodeOriginal, "void main()\n{\n", "void main()\n{\nif (gl_FragCoord.x < 0.0) return;\n")
883 Если (bEmitTextureExternal)
886   Вызывает ReplaceCString(GlslCodeOriginal, "// Uses samplerExternalOES", "")
888   Вызывает MoveHashLines(GlslCode, GlslCodeOriginal)
890   Если (GSupportsImageExternal)
892     Вызывает AppendCString(GlslCode, "\n\n")
894     Ветка препроцессора — #if PLATFORM_ANDROID
895       Объявляет — FOpenGL::EImageExternalType ImageExternalType = FOpenGL::GetImageExternalType();
896       Выбор ветви — switch (ImageExternalType)
898         Ветка FOpenGL::EImageExternalType::ImageExternal100
899           Вызывает AppendCString(GlslCode, "#extension GL_OES_EGL_image_external : require\n")
900           Выходит из ближайшего цикла или switch — break;
902         Ветка FOpenGL::EImageExternalType::ImageExternal300
903           Вызывает AppendCString(GlslCode, "#extension GL_OES_EGL_image_external : require\n")
904           Выходит из ближайшего цикла или switch — break;
906         Ветка FOpenGL::EImageExternalType::ImageExternalESSL300
908           Вызывает AppendCString(GlslCode, "#extension GL_OES_EGL_image_external_essl3 : require\n")
909           Выходит из ближайшего цикла или switch — break;
911       Ветка препроцессора — #else
912         Вызывает AppendCString(GlslCode, "#extension GL_OES_EGL_image_external : require\n")
914     Вызывает AppendCString(GlslCode, "\n\n")
916   Иначе
919     Вызывает AppendCString(GlslCode, "#define samplerExternalOES sampler2D\n")
923 Если (bEmitMobileMultiView)
925   Вызывает MoveHashLines(GlslCode, GlslCodeOriginal)
927   Если (GSupportsMobileMultiView)
929     Вызывает AppendCString(GlslCode, "\n\n")
930     Вызывает AppendCString(GlslCode, "#extension GL_OVR_multiview2 : enable\n")
931     Вызывает AppendCString(GlslCode, "\n\n")
933   Иначе
936     Вызывает AppendCString(GlslCode, "#define gl_ViewID_OVR 0\n")
941 Вызывает MoveHashLines(GlslCode, GlslCodeOriginal)
943 Ветка препроцессора — #if DEBUG_GL_SHADERS
944   Если (ShaderName.IsEmpty() == false)
946     Вызывает AppendCString(GlslCode, "// ")
947     Вызывает AppendCString(GlslCode, TCHAR_TO_ANSI(ShaderName.GetCharArray().GetData()))
948     Вызывает AppendCString(GlslCode, "\n")
952 Если (bEmitMobileMultiView && GSupportsMobileMultiView && TypeEnum == GL_VERTEX_SHADER)
954   Вызывает AppendCString(GlslCode, "\n\n")
955   Вызывает AppendCString(GlslCode, "layout(num_views = 2) in;\n")
956   Вызывает AppendCString(GlslCode, "\n\n")
959 Если (TypeEnum != GL_COMPUTE_SHADER)
961   Если (FOpenGL::SupportsClipControl())
963     Вызывает AppendCString(GlslCode, "#define HLSLCC_DX11ClipSpace 0 \n")
965   Иначе
967     Вызывает AppendCString(GlslCode, "#define HLSLCC_DX11ClipSpace 1 \n")
974 Вызывает AppendCString(GlslCode, "\n\n")
975 Вызывает AppendCString(GlslCode, GlslCodeOriginal.GetData())
977 Если (bGlslCodeHasExtensions && GlslCodeAfterExtensions.Num() > 0)
980   Вызывает ReplaceCString(GlslCode, GlslPlaceHolderAfterExtensions, GlslCodeAfterExtensions.GetData())
```

<a id="sym-1508420"></a>

## FOpenGLShader::FOpenGLShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 984 · function

```
FOpenGLShader::FOpenGLShader(TArrayView<const uint8> Code,GLenum TypeEnum,FShaderResourceTable & SRT,FRHIShader * RHIShader)
```

AST с фрагментами · строки 984–1080

```
986 Вызывает FMemory::Memzero(&Bindings, sizeof(Bindings))
988 Объявляет — FShaderCodeReader ShaderCode(Code);
990 Объявляет — FMemoryReaderView Ar(Code, true);
992 Вызывает Ar.SetLimitSize(ShaderCode.GetActualShaderCodeSize())
994 Объявляет — FOpenGLCodeHeader Header = { 0 };
995 Вызывает Header.Serialize(Ar, SRT)
997 Если (Header.GlslMarker != 0x474c534c || (TypeEnum == GL_VERTEX_SHADER && Header.FrequencyMarker != 0x5653) || (TypeEnum == GL_FRAGMENT_SHADER && Header.FrequencyMarker != 0x5053) || (TypeEnum == GL_GEOMETRY_SHADER && Header.FrequencyMarker != 0x4753) || (TypeEnum == GL_COMPUTE_SHADER && Header.FrequencyMarker != 0x4353) )
1004   Вызывает UE_LOGF(LogRHI, Fatal, "Corrupt shader bytecode. GlslMarker=0x%08x FrequencyMarker=0x%04x", Header.GlslMarker, Header.FrequencyMarker )
1009   Завершает вызов без значения
1012 Записывает в Bindings значение Header.Bindings
1013 Записывает в UniformBuffersCopyInfo значение Header.UniformBuffersCopyInfo
1014 Вызывает UE::RHICore::InitStaticUniformBufferSlots(RHIShader)
1016 Объявляет — int32 CodeOffset = Ar.Tell();
1023 Объявляет — FAnsiCharArray GlslCodeOriginal;
1024 Вызывает AppendCString(GlslCodeOriginal, (ANSICHAR*)Code.GetData() + CodeOffset)
1025 Объявляет — uint32 CodeCRC = FCrc::MemCrc32(GlslCodeOriginal.GetData(), GlslCodeOriginal.Num());
1026 Записывает в ShaderCodeKey значение FOpenGLCompiledShaderKey(TypeEnum, GlslCodeOriginal.Num(), CodeCRC)
1028 Если (TypeEnum == GL_FRAGMENT_SHADER && GSupportsShaderFramebufferFetch)
1031   Если (FCStringAnsi::Strstr(GlslCodeOriginal.GetData(), "_Globals_gl_LastFragColor") != nullptr)
1033     Записывает в bUsesProgrammableBlending значение true
1037 Объявляет — FAnsiCharArray GlslCodeFinal;
1039 Объявляет — FScopeLock Lock(&GCompiledShaderCacheCS);
1040 Объявляет — FOpenGLCompiledShaderValue& FoundShader = GetOpenGLCompiledShaderCache().FindOrAdd(ShaderCodeKey);
1041 Записывает в Resource значение FoundShader.Resource
1043 Если (FoundShader.Resource == 0 && !FoundShader.HasCode())
1045   Вызывает GLSLToPlatform(Header, TypeEnum, GlslCodeOriginal, GlslCodeFinal)
1046   Вызывает FoundShader.CompressShader(GlslCodeFinal)
1049 Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT) && !DEBUG_GL_SHADERS
1050   Операция — else { QUICK_SCOPE_CYCLE_COUNTER(STAT_GLCheckShaderCodeCRC)
1053   Вызывает GLSLToPlatform(Header, TypeEnum, GlslCodeOriginal, GlslCodeFinal)
1054   Объявляет — TArray<ANSICHAR> FoundShaderCode = FoundShader.GetUncompressedShader();
1055   Если (FoundShaderCode.Num() != GlslCodeFinal.Num() || FMemory::Memcmp(FoundShaderCode.GetData(), GlslCodeFinal.GetData(), FoundShaderCode.Num()) )
1059     Вызывает UE_LOGF(LogRHI, Fatal, "SHADER CRC CLASH!")
1061   Фрагмент с неоднозначным синтаксисом — }
1065 Ветка препроцессора — #if DEBUG_GL_SHADERS
1066   Если (GlslCodeFinal.Num() == 0)
1068     Вызывает GLSLToPlatform(Header, TypeEnum, GlslCodeOriginal, GlslCodeFinal)
1069     Вызывает check(GlslCodeFinal.Num())
1071   Записывает в GlslCode значение MoveTemp(GlslCodeFinal)
1072   Записывает в GlslCodeString значение GlslCode.GetData()
1075 Ветка препроцессора — #if RHI_INCLUDE_SHADER_DEBUG_DATA
1076   Записывает в RHIShader->Debug.ShaderName значение ShaderCode.FindOptionalData(FShaderCodeName::Key)
```

<a id="sym-1508421"></a>

## FOpenGLVertexShader::FOpenGLVertexShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1082 · function

```
FOpenGLVertexShader::FOpenGLVertexShader(TArrayView<const uint8> Code)
```

AST · строки 1082–1084

```
1083 Инициализирует — : FOpenGLShader(Code, GL_VERTEX_SHADER, ShaderResourceTable, this)
1084 Пустое тело функции.
```

<a id="sym-1508422"></a>

## FOpenGLVertexShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1086 · function

```
void FOpenGLVertexShader::ConditionalyCompile()
```

AST · строки 1086–1092

```
1088 Если (Resource == 0)
1090   Вызывает Compile(GL_VERTEX_SHADER)
```

<a id="sym-1508423"></a>

## FOpenGLPixelShader::FOpenGLPixelShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1094 · function

```
FOpenGLPixelShader::FOpenGLPixelShader(TArrayView<const uint8> Code)
```

AST · строки 1094–1096

```
1095 Инициализирует — : FOpenGLShader(Code, GL_FRAGMENT_SHADER, ShaderResourceTable, this)
1096 Пустое тело функции.
```

<a id="sym-1508424"></a>

## FOpenGLPixelShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1098 · function

```
void FOpenGLPixelShader::ConditionalyCompile()
```

AST · строки 1098–1104

```
1100 Если (Resource == 0)
1102   Вызывает Compile(GL_FRAGMENT_SHADER)
```

<a id="sym-1508425"></a>

## FOpenGLGeometryShader::FOpenGLGeometryShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1106 · function

```
FOpenGLGeometryShader::FOpenGLGeometryShader(TArrayView<const uint8> Code)
```

AST · строки 1106–1108

```
1107 Инициализирует — : FOpenGLShader(Code, GL_GEOMETRY_SHADER, ShaderResourceTable, this)
1108 Пустое тело функции.
```

<a id="sym-1508426"></a>

## FOpenGLGeometryShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1110 · function

```
void FOpenGLGeometryShader::ConditionalyCompile()
```

AST · строки 1110–1116

```
1112 Если (Resource == 0)
1114   Вызывает Compile(GL_GEOMETRY_SHADER)
```

<a id="sym-1508427"></a>

## FOpenGLComputeShader::FOpenGLComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1118 · function

```
FOpenGLComputeShader::FOpenGLComputeShader(TArrayView<const uint8> Code)
```

AST · строки 1118–1120

```
1119 Инициализирует — : FOpenGLShader(Code, GL_COMPUTE_SHADER, ShaderResourceTable, this)
1120 Пустое тело функции.
```

<a id="sym-1508428"></a>

## FOpenGLComputeShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1122 · function

```
void FOpenGLComputeShader::ConditionalyCompile()
```

AST · строки 1122–1128

```
1124 Если (Resource == 0)
1126   Вызывает Compile(GL_COMPUTE_SHADER)
```

<a id="sym-1508429"></a>

## FOpenGLDynamicRHI::RHICreateVertexShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1130 · function

```
FVertexShaderRHIRef FOpenGLDynamicRHI::RHICreateVertexShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1130–1133

```
1132 Возвращает new FOpenGLVertexShader(CreateShaderDesc.Code)
```

<a id="sym-1508430"></a>

## FOpenGLDynamicRHI::RHICreatePixelShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1135 · function

```
FPixelShaderRHIRef FOpenGLDynamicRHI::RHICreatePixelShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1135–1138

```
1137 Возвращает new FOpenGLPixelShader(CreateShaderDesc.Code)
```

<a id="sym-1508431"></a>

## FOpenGLDynamicRHI::RHICreateGeometryShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1140 · function

```
FGeometryShaderRHIRef FOpenGLDynamicRHI::RHICreateGeometryShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 1140–1143

```
1142 Возвращает new FOpenGLGeometryShader(CreateShaderDesc.Code)
```

<a id="sym-1508432"></a>

## MarkShaderParameterCachesDirty

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1145 · function

```
void MarkShaderParameterCachesDirty(FOpenGLShaderParameterCache * ShaderParameters,bool UpdateCompute)
```

AST · строки 1145–1154

```
1147 Вызывает VERIFY_GL_SCOPE()
1148 Объявляет — const int32 StageStart = UpdateCompute ? CrossCompiler::SHADER_STAGE_COMPUTE : CrossCompiler::SHADER_STAGE_VERTEX;
1149 Объявляет — const int32 StageEnd = UpdateCompute ? CrossCompiler::NUM_SHADER_STAGES : CrossCompiler::NUM_NON_COMPUTE_SHADER_STAGES;
1150 Цикл — for (int32 Stage = StageStart; Stage < StageEnd; ++Stage)
1152   Вызывает ShaderParameters[Stage].MarkAllDirty()
```

<a id="sym-1508433"></a>

## FOpenGLDynamicRHI::BindUniformBufferBase

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1156 · function

```
void FOpenGLDynamicRHI::BindUniformBufferBase(int32 NumUniformBuffers,FRHIUniformBuffer ** BoundUniformBuffers,uint32 * DynamicOffsets,uint32 FirstUniformBuffer,bool ForceUpdate)
```

AST · строки 1156–1211

```
1158 Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLUniformBindTime)
1159 Вызывает VERIFY_GL_SCOPE()
1160 Вызывает checkSlow(IsInRenderingThread() || IsInRHIThread())
1162 Цикл — for (int32 BufferIndex = 0; BufferIndex < NumUniformBuffers; ++BufferIndex)
1164   Объявляет — GLuint Buffer = 0;
1165   Объявляет — uint32 Offset = 0;
1166   Объявляет — uint32 Size = ZERO_FILLED_DUMMY_UNIFORM_BUFFER_SIZE;
1167   Объявляет — int32 BindIndex = FirstUniformBuffer + BufferIndex;
1169   Если (BoundUniformBuffers[BufferIndex])
1171     Объявляет — FRHIUniformBuffer* UB = BoundUniformBuffers[BufferIndex];
1172     Объявляет — FOpenGLUniformBuffer* GLUB = ((FOpenGLUniformBuffer*)UB);
1173     Записывает в Buffer значение GLUB->Resource
1175     Если (GLUB->bIsEmulatedUniformBuffer)
1177       Переходит к следующей итерации — continue;
1180     Записывает в Size значение GLUB->RangeSize
1181     Записывает в Offset значение GLUB->Offset + DynamicOffsets[BufferIndex]
1183     Вызывает ensure(GLUB->AllocatedSize >= (Offset + Size))
1185   Иначе
1187     Если (PendingState.ZeroFilledDummyUniformBuffer == 0)
1189       Объявляет — void* ZeroBuffer = FMemory::Malloc(ZERO_FILLED_DUMMY_UNIFORM_BUFFER_SIZE);
1190       Вызывает FMemory::Memzero(ZeroBuffer,ZERO_FILLED_DUMMY_UNIFORM_BUFFER_SIZE)
1191       Вызывает FOpenGL::GenBuffers(1, &PendingState.ZeroFilledDummyUniformBuffer)
1192       Вызывает check(PendingState.ZeroFilledDummyUniformBuffer != 0)
1193       Вызывает CachedBindUniformBuffer(PendingState.ZeroFilledDummyUniformBuffer)
1194       Вызывает glBufferData(GL_UNIFORM_BUFFER, ZERO_FILLED_DUMMY_UNIFORM_BUFFER_SIZE, ZeroBuffer, GL_STATIC_DRAW)
1195       Вызывает FMemory::Free(ZeroBuffer)
1197       Вызывает OpenGLBufferStats::UpdateUniformBufferStats(ZERO_FILLED_DUMMY_UNIFORM_BUFFER_SIZE, true)
1200     Записывает в Buffer значение PendingState.ZeroFilledDummyUniformBuffer
1203   Если (ForceUpdate || (Buffer != 0 && ContextState.UniformBuffers[BindIndex] != Buffer) || ContextState.UniformBufferOffsets[BindIndex] != Offset)
1205     Вызывает FOpenGL::BindBufferRange(GL_UNIFORM_BUFFER, BindIndex, Buffer, Offset, Size)
1206     Записывает в ContextState.UniformBuffers[BindIndex] значение Buffer
1207     Записывает в ContextState.UniformBufferOffsets[BindIndex] значение Offset
1208     Записывает в ContextState.UniformBufferBound значение Buffer
```

<a id="sym-1508434"></a>

## FOpenGLUniformName::SetIndex

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1225 · function

```
ANSICHAR * FOpenGLUniformName::SetIndex(int32 Offset,int32 Index)
```

AST · строки 1225–1239

```
1227 Объявляет — ANSICHAR* Str = Buffer;
1229 Вызывает check(Index >= 0 && Index < 100)
1231 Обновляет Str операцией += с Offset
1232 Если (Index >= 10)
1234   Записывает в *Str++ значение '0' + (ANSICHAR)(Index / 10)
1236 Записывает в *Str++ значение '0' + (ANSICHAR)(Index % 10)
1237 Записывает в *Str значение '\0'
1238 Возвращает Str
```

<a id="sym-1508435"></a>

## FOpenGLLinkedProgramBase::GetProgramBinarySize

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1258 · function

```
int32 FOpenGLLinkedProgramBase::GetProgramBinarySize() const
```

AST · строки 1258–1267

```
1260 Вызывает check(Program)
1262 Объявляет — GLint BinaryLength = -1;
1263 Вызывает glGetProgramiv(Program, GL_PROGRAM_BINARY_LENGTH, &BinaryLength)
1264 Вызывает check(BinaryLength > 0)
1266 Возвращает BinaryLength
```

<a id="sym-1508436"></a>

## FOpenGLLinkedProgramBase::FOpenGLLinkedProgramBase

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1270 · function

```
FOpenGLLinkedProgramBase::FOpenGLLinkedProgramBase(FOpenGLProgramKey const & ProgramKey,GLuint Program)
```

AST · строки 1270–1273

```
1271 Инициализирует — : ProgramKey(ProgramKey) , Program(Program)
1273 Пустое тело функции.
```

<a id="sym-1508437"></a>

## FOpenGLLinkedProgram::FShaderStage::FShaderStage

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1300 · prototype

```
FOpenGLLinkedProgram::FShaderStage::FShaderStage(FOpenGLLinkedProgramBase & ProgramBase,FOpenGLShader const & Shader,CrossCompiler::EShaderStage const Stage,uint32 const FirstUniformBuffer)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508493)

<a id="sym-1508438"></a>

## FOpenGLLinkedProgram::FGraphicsProgram::FGraphicsProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1310 · function

```
FOpenGLLinkedProgram::FGraphicsProgram::FGraphicsProgram(FOpenGLLinkedProgramBase & ProgramBase,FOpenGLVertexShader * VertexShader,FOpenGLPixelShader * PixelShader,FOpenGLGeometryShader * GeometryShader)
```

AST · строки 1310–1320

```
1311 Инициализирует — : Vertex(ProgramBase, *VertexShader, CrossCompiler::SHADER_STAGE_VERTEX, 0) , Pixel(ProgramBase, *PixelShader, CrossCompiler::SHADER_STAGE_PIXEL, Vertex.Bindings.NumUniformBuffers) , Geometry() , bUsesProgrammableBlending(PixelShader->bUsesProgrammableBlending)
1316 Если (GeometryShader)
1318   Вызывает Geometry.Emplace(ProgramBase , *GeometryShader, CrossCompiler::SHADER_STAGE_GEOMETRY, Vertex.Bindings.NumUniformBuffers + Pixel.Bindings.NumUniformBuffers)
```

<a id="sym-1508439"></a>

## FOpenGLLinkedProgram::FComputeProgram::FComputeProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1327 · function

```
FOpenGLLinkedProgram::FComputeProgram::FComputeProgram(FOpenGLLinkedProgramBase & ProgramBase,FOpenGLComputeShader * ComputeShader)
```

AST · строки 1327–1329

```
1328 Инициализирует — : Compute(ProgramBase, *ComputeShader, CrossCompiler::SHADER_STAGE_COMPUTE, 0)
1329 Пустое тело функции.
```

<a id="sym-1508440"></a>

## FOpenGLLinkedProgram::GetGraphicsProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1339 · function

```
FGraphicsProgram const & FOpenGLLinkedProgram::GetGraphicsProgram() const
```

Границы Ctags · строки 1339–1339

```
1339 Возвращает Config.Get<FGraphicsProgram>()
```

<a id="sym-1508441"></a>

## FOpenGLLinkedProgram::GetComputeProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1340 · function

```
FComputeProgram const & FOpenGLLinkedProgram::GetComputeProgram() const
```

Границы Ctags · строки 1340–1340

```
1340 Возвращает Config.Get<FComputeProgram >()
```

<a id="sym-1508442"></a>

## FOpenGLLinkedProgram::IsGraphics

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1342 · function

```
bool FOpenGLLinkedProgram::IsGraphics() const
```

AST · строки 1342–1342

```
1342 Возвращает Config.IsType<FGraphicsProgram>()
```

<a id="sym-1508443"></a>

## FOpenGLLinkedProgram::IsCompute

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1343 · function

```
bool FOpenGLLinkedProgram::IsCompute() const
```

AST · строки 1343–1343

```
1343 Возвращает Config.IsType<FComputeProgram >()
```

<a id="sym-1508444"></a>

## FOpenGLLinkedProgram::FLRUInfo::Touch

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1354 · function

```
void FOpenGLLinkedProgram::FLRUInfo::Touch()
```

Выполняет присваивание LastTouchedFrame из GFrameNumber. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 1354–1354

```
1354 Записывает в LastTouchedFrame значение GFrameNumber
```

<a id="sym-1508445"></a>

## FOpenGLLinkedProgram::FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1359 · prototype

```
FOpenGLLinkedProgram::FOpenGLLinkedProgram(const FOpenGLProgramKey & InProgramKey,GLuint InProgram)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508499)

Комментарий исходника

```
Add a program without a valid config. (partially initialized)
```

<a id="sym-1508446"></a>

## FOpenGLLinkedProgram::FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1361 · prototype

```
FOpenGLLinkedProgram::FOpenGLLinkedProgram(FOpenGLVertexShader * VertexShader,FOpenGLPixelShader * PixelShader,FOpenGLGeometryShader * GeometryShader)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508500)

<a id="sym-1508447"></a>

## FOpenGLLinkedProgram::FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1362 · prototype

```
FOpenGLLinkedProgram::FOpenGLLinkedProgram(FOpenGLComputeShader * ComputeShader)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508501)

<a id="sym-1508448"></a>

## FOpenGLLinkedProgram::~FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1364 · function

```
FOpenGLLinkedProgram::~FOpenGLLinkedProgram()
```

Передаёт управление DeleteGLResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 1364–1367

```
1366 Вызывает DeleteGLResources()
```

<a id="sym-1508449"></a>

## FOpenGLLinkedProgram::DeleteGLResources

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1369 · function

```
void FOpenGLLinkedProgram::DeleteGLResources()
```

AST · строки 1369–1381

```
1371 Вызывает VERIFY_GL_SCOPE()
1373 Вызывает Config.Emplace<FEmptyVariantState>()
1375 Если (Program != 0)
1377   Вызывает SetDeletedProgramStats(Program)
1378   Вызывает FOpenGL::DeleteProgramPipelines(1, &Program)
1379   Записывает в Program значение 0
```

<a id="sym-1508450"></a>

## FOpenGLLinkedProgram::UpdateShaders

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1384 · function

```
void FOpenGLLinkedProgram::UpdateShaders(TArgs &&...Args)
```

AST · строки 1384–1400

```
1386 Ветка препроцессора — #if DO_CHECK
1388   Объявляет — FOpenGLProgramKey const LocalKey = { Forward<TArgs>(Args)... };
1389   Вызывает check(ProgramKey == LocalKey)
1392 Если (Config.IsType<FEmptyVariantState>())
1395   Вызывает ensure(VerifyLinkedProgram(Program))
1396   Вызывает FOpenGL::BindProgramPipeline(Program)
1398   Вызывает Config.Emplace<TProgramType>(*this, Forward<TArgs>(Args)...)
```

<a id="sym-1508451"></a>

## FOpenGLLinkedProgram::GetStage

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1402 · function

```
FShaderStage const & FOpenGLLinkedProgram::GetStage(CrossCompiler::EShaderStage Stage) const
```

Границы Ctags · строки 1402–1412

```
1404 Выбор ветви — switch (Stage)
1406   Ветка default
1406     Вызывает checkNoEntry()
1406     Операция — [[fallthrough]];
1407   Ветка CrossCompiler::EShaderStage::SHADER_STAGE_VERTEX
1407     Возвращает GetGraphicsProgram().Vertex
1408   Ветка CrossCompiler::EShaderStage::SHADER_STAGE_PIXEL
1408     Возвращает GetGraphicsProgram().Pixel
1409   Ветка CrossCompiler::EShaderStage::SHADER_STAGE_GEOMETRY
1409     Возвращает *GetGraphicsProgram().Geometry
1410   Ветка CrossCompiler::EShaderStage::SHADER_STAGE_COMPUTE
1410     Возвращает GetComputeProgram ().Compute
```

<a id="sym-1508452"></a>

## UE::OpenGL::CreateGLProgramFromUncompressedBinary

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1419 · function

```
bool UE::OpenGL::CreateGLProgramFromUncompressedBinary(GLuint & ProgramOUT,const TArrayView<const uint8> & ProgramBinary)
```

AST · строки 1419–1436

```
1421 Вызывает VERIFY_GL_SCOPE()
1422 Объявляет — GLuint GLProgramName = 0;
1423 Вызывает FOpenGL::GenProgramPipelines(1, &GLProgramName)
1424 Объявляет — int32 BinarySize = ProgramBinary.Num();
1426 Вызывает check(BinarySize)
1428 Объявляет — const uint8* ProgramBinaryPtr = ProgramBinary.GetData();
1431 Вызывает FOpenGL::ProgramBinary(GLProgramName, ((GLenum*)ProgramBinaryPtr)[0], ProgramBinaryPtr + sizeof(GLenum), BinarySize - sizeof(GLenum))
1434 Записывает в ProgramOUT значение GLProgramName
1435 Возвращает VerifyLinkedProgram(GLProgramName)
```

<a id="sym-1508453"></a>

## UE::OpenGL::CreateGLProgramFromCompressedBinary

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1438 · function

```
bool UE::OpenGL::CreateGLProgramFromCompressedBinary(GLuint & ProgramOUT,const TArrayView<const uint8> & CompressedProgramBinary)
```

AST · строки 1438–1455

```
1440 Объявляет — TArray<uint8> UncompressedProgramBinary;
1442 Объявляет — bool bDecompressSuccess;
1445 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_DecompressProgramBinary)
1446 Записывает в bDecompressSuccess значение UE::OpenGL::UncompressCompressedBinaryProgram(CompressedProgramBinary, UncompressedProgramBinary)
1449 Если (bDecompressSuccess)
1451   Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_CreateProgramFromBinary)
1452   Возвращает CreateGLProgramFromUncompressedBinary(ProgramOUT, UncompressedProgramBinary)
1454 Возвращает false
```

<a id="sym-1508454"></a>

## UE::OpenGL::CreateGLProgramFromBinary

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1457 · function

```
bool UE::OpenGL::CreateGLProgramFromBinary(GLuint & ProgramOUT,const TArrayView<const uint8> & ProgramBinary)
```

AST с фрагментами · строки 1457–1476

```
1459 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLCreateProgramFromBinaryTime)
1460 Объявляет — bool bSuccess;
1461 Если (UE::OpenGL::IsStoringCompressedBinaryPrograms())
1463   Записывает в bSuccess значение CreateGLProgramFromCompressedBinary(ProgramOUT, ProgramBinary)
1465 Иначе
1467   Записывает в bSuccess значение CreateGLProgramFromUncompressedBinary(ProgramOUT, ProgramBinary)
1470 Если ( bSuccess )
1472   Вызывает SetNewProgramStats(ProgramOUT)
1475 Возвращает bSuccess
```

<a id="sym-1508455"></a>

## FGLProgramCacheLRU::FEvictedGLProgram::GetProgramBinaryView

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1489 · function

```
TArrayView<const uint8> FGLProgramCacheLRU::FEvictedGLProgram::GetProgramBinaryView() const
```

Возвращает результат CachedProgramBinary->GetDataView без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1489–1492

```
1491 Возвращает CachedProgramBinary->GetDataView()
```

<a id="sym-1508456"></a>

## FGLProgramCacheLRU::FEvictedGLProgram::FEvictedGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1495 · prototype

```
FGLProgramCacheLRU::FEvictedGLProgram::FEvictedGLProgram()
```

Явное объявление · строки 1495–1495

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1508457"></a>

## FGLProgramCacheLRU::FEvictedGLProgram::FEvictedGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1498 · function

```
FGLProgramCacheLRU::FEvictedGLProgram::FEvictedGLProgram(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinaryIn)
```

AST · строки 1498–1502

```
1500 Вызывает check(ProgramBinaryIn->IsValid())
1501 Записывает в CachedProgramBinary значение MoveTemp(ProgramBinaryIn)
```

<a id="sym-1508458"></a>

## FGLProgramCacheLRU::FEvictedGLProgram::FEvictedGLProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1504 · function

```
FGLProgramCacheLRU::FEvictedGLProgram::FEvictedGLProgram(FOpenGLLinkedProgram * InLinkedProgram)
```

AST · строки 1504–1523

```
1505 Инициализирует — : LinkedProgram(InLinkedProgram)
1508 Объявляет — bool bCreateProgramBinary = LinkedProgram->LRUInfo.CachedProgramBinary->GetDataView().Num() == 0;
1509 Если ( bCreateProgramBinary )
1512   Записывает в CachedProgramBinary значение TUniqueObj<FOpenGLProgramBinary>(UE::OpenGL::GetProgramBinaryFromGLProgram(LinkedProgram->Program))
1514 Иначе
1517   Записывает в CachedProgramBinary значение MoveTemp(LinkedProgram->LRUInfo.CachedProgramBinary)
1519   Вызывает check(CVarLRUKeepProgramBinaryResident.GetValueOnAnyThread() == 1 || !CachedProgramBinary->IsOwned())
1522 Вызывает LinkedProgram->DeleteGLResources()
```

<a id="sym-1508459"></a>

## FGLProgramCacheLRU::FEvictedGLProgram::RestoreGLProgramFromBinary

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1525 · function

```
void FGLProgramCacheLRU::FEvictedGLProgram::RestoreGLProgramFromBinary(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1525–1564

```
1527 Если (LinkedProgram == nullptr)
1529   Записывает в LinkedProgram значение new FOpenGLLinkedProgram(ProgramKey, 0)
1532 Вызывает check(LinkedProgram->Program == 0)
1533 Вызывает check(LinkedProgram->LRUInfo.CachedProgramBinary->GetDataView().Num() == 0)
1535 Объявляет — bool bSuccess = UE::OpenGL::CreateGLProgramFromBinary(LinkedProgram->Program, GetProgramBinaryView());
1537 Если (bSuccess)
1539   Вызывает OGL_BINARYCACHE_STATS_MARKBINARYCACHEUSE(ProgramKey)
1542   Если (CVarLRUKeepProgramBinaryResident.GetValueOnAnyThread() || !CachedProgramBinary->IsOwned())
1545     Записывает в LinkedProgram->LRUInfo.CachedProgramBinary значение MoveTemp(CachedProgramBinary)
1548 Иначе
1550   Объявляет — uint32 ProgramCRC = FCrc::MemCrc32(GetProgramBinaryView().GetData(), GetProgramBinaryView().Num());
1551   Вызывает UE_LOGF(LogRHI, Log, "[%ls, %d, %d, crc 0x%X]", *ProgramKey.ToString(), LinkedProgram->Program, GetProgramBinaryView().Num(), ProgramCRC )
1553   Если (GetProgramBinaryView().Num() >= 32)
1555     Объявляет — const uint32* MemPtr = (const uint32*)GetProgramBinaryView().GetData();
1556     Цикл — for (int32 Dump = 0; Dump < 8; Dump++)
1558       Вызывает UE_LOGF(LogRHI, Log, "[%d :  0x%08X]", Dump, *MemPtr++)
1561   Вызывает RHIGetPanicDelegate().ExecuteIfBound(FName("FailedBinaryProgramCreate"))
1562   Вызывает UE_LOGF(LogRHI, Fatal, "RestoreGLProgramFromBinary : Failed to restore GL program from binary data! [%ls]", *ProgramKey.ToString())
```

<a id="sym-1508460"></a>

## FGLProgramCacheLRU::FEvictedGLProgram::GetLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1566 · function

```
FOpenGLLinkedProgram * FGLProgramCacheLRU::FEvictedGLProgram::GetLinkedProgram() const
```

AST · строки 1566–1569

```
1568 Возвращает LinkedProgram
```

<a id="sym-1508461"></a>

## FGLProgramCacheLRU::FindEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1577 · function

```
FOpenGLLinkedProgram * FGLProgramCacheLRU::FindEvicted(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1577–1586

```
1579 Объявляет — FEvictedGLProgram* FoundEvicted = EvictedPrograms.Find(ProgramKey);
1580 Если (FoundEvicted)
1582   Объявляет — FOpenGLLinkedProgram* LinkedProgram = FoundEvicted->GetLinkedProgram();
1583   Возвращает LinkedProgram
1585 Возвращает nullptr
```

<a id="sym-1508462"></a>

## FGLProgramCacheLRU::FindEvictedAndUpdateLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1588 · function

```
FOpenGLLinkedProgram * FGLProgramCacheLRU::FindEvictedAndUpdateLRU(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1588–1614

```
1590 Объявляет — FOpenGLLinkedProgram* LinkedProgram;
1593 Объявляет — FEvictedGLProgram FoundEvicted;
1594 Если (!EvictedPrograms.RemoveAndCopyValue(ProgramKey, FoundEvicted))
1596   Возвращает nullptr
1599 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderLRUMissTime)
1600 Вызывает INC_DWORD_STAT(STAT_OpenGLShaderLRUMissCount)
1603 Вызывает FoundEvicted.RestoreGLProgramFromBinary(ProgramKey)
1604 Записывает в LinkedProgram значение FoundEvicted.GetLinkedProgram()
1608 Вызывает Add(ProgramKey, LinkedProgram)
1610 Вызывает DEC_DWORD_STAT(STAT_OpenGLShaderLRUEvictedProgramCount)
1612 Возвращает LinkedProgram
```

<a id="sym-1508463"></a>

## FGLProgramCacheLRU::EvictFromLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1616 · function

```
void FGLProgramCacheLRU::EvictFromLRU(FOpenGLLinkedProgram * LinkedProgram)
```

AST · строки 1616–1629

```
1618 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderLRUEvictTime)
1619 Записывает в LinkedProgram->LRUInfo.LRUNode значение FSetElementId()
1621 Вызывает DEC_DWORD_STAT(STAT_OpenGLShaderLRUProgramCount)
1623 Обновляет LRUBinaryMemoryUse операцией -= с LinkedProgram->GetProgramBinarySize()
1625 Вызывает checkf(!EvictedPrograms.Contains(LinkedProgram->ProgramKey), TEXT("Program is already in the evicted program list: %s"), *LinkedProgram->ProgramKey.ToString())
1627 Объявляет — FEvictedGLProgram& test = EvictedPrograms.Emplace(LinkedProgram->ProgramKey, LinkedProgram);
1628 Вызывает INC_DWORD_STAT(STAT_OpenGLShaderLRUEvictedProgramCount)
```

<a id="sym-1508464"></a>

## FGLProgramCacheLRU::IsEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1633 · function

```
bool FGLProgramCacheLRU::IsEvicted(const FOpenGLProgramKey & ProgramKey)
```

Возвращает результат EvictedPrograms.Contains с аргументами ProgramKey. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1633–1636

```
1635 Возвращает EvictedPrograms.Contains(ProgramKey)
```

<a id="sym-1508465"></a>

## FGLProgramCacheLRU::EvictLeastRecentFromLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1638 · function

```
void FGLProgramCacheLRU::EvictLeastRecentFromLRU()
```

AST · строки 1638–1641

```
1640 Вызывает EvictFromLRU(LRU.RemoveLeastRecent())
```

<a id="sym-1508466"></a>

## FGLProgramCacheLRU::EvictMostRecentFromLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1643 · function

```
void FGLProgramCacheLRU::EvictMostRecentFromLRU()
```

AST · строки 1643–1646

```
1645 Вызывает EvictFromLRU(LRU.RemoveMostRecent())
```

<a id="sym-1508467"></a>

## FGLProgramCacheLRU::EvictProgramFromLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1648 · function

```
void FGLProgramCacheLRU::EvictProgramFromLRU(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1648–1655

```
1650 Объявляет — FOpenGLLinkedProgram* RemovedLinkedProgram = nullptr;
1651 Если (LRU.Remove(ProgramKey, RemovedLinkedProgram))
1653   Вызывает EvictFromLRU(RemovedLinkedProgram)
```

<a id="sym-1508468"></a>

## FGLProgramCacheLRU::EvictLeastRecentByPredicate

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1657 · function

```
void FGLProgramCacheLRU::EvictLeastRecentByPredicate(TUniqueFunction<bool (FOpenGLLinkedProgram *)> Pred)
```

AST · строки 1657–1663

```
1659 Цикл с условием — while (Pred(LRU.GetLeastRecent()))
1661   Вызывает EvictLeastRecentFromLRU()
```

<a id="sym-1508469"></a>

## FGLProgramCacheLRU::FGLProgramCacheLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1665 · function

```
FGLProgramCacheLRU::FGLProgramCacheLRU()
```

AST · строки 1665–1670

```
1666 Инициализирует — : LRUBinaryMemoryUse(0) , LRU(LRUCapacity)
1669 Вызывает EvictedPrograms.Reserve(10000)
```

<a id="sym-1508470"></a>

## FGLProgramCacheLRU::IsLRUAtCapacity

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1672 · function

```
bool FGLProgramCacheLRU::IsLRUAtCapacity() const
```

AST · строки 1672–1675

```
1674 Возвращает LRU.Num() == CVarLRUMaxProgramCount.GetValueOnAnyThread() || LRU.Num() == LRU.Max() || LRUBinaryMemoryUse > CVarLRUMaxProgramBinarySize.GetValueOnAnyThread()
```

<a id="sym-1508471"></a>

## FGLProgramCacheLRU::GetLRUSize

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1678 · function

```
int32 FGLProgramCacheLRU::GetLRUSize() const
```

Возвращает результат LRU.Num без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 1678–1681

```
1680 Возвращает LRU.Num()
```

<a id="sym-1508472"></a>

## FGLProgramCacheLRU::Add

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1683 · function

```
void FGLProgramCacheLRU::Add(const FOpenGLProgramKey & ProgramKey,FOpenGLLinkedProgram * LinkedProgram)
```

AST · строки 1683–1702

```
1687 Вызывает checkf(!LRU.Contains(ProgramKey), TEXT("Program is already in the LRU program list: %s"), *ProgramKey.ToString())
1688 Вызывает checkf(!IsEvicted(ProgramKey), TEXT("Program is already in the evicted program list: %s"), *ProgramKey.ToString())
1692 Цикл с условием — while (IsLRUAtCapacity())
1694   Вызывает EvictLeastRecentFromLRU()
1697 Записывает в LinkedProgram->LRUInfo.LRUNode значение LRU.Add(ProgramKey, LinkedProgram)
1698 Вызывает LinkedProgram->LRUInfo.Touch()
1700 Обновляет LRUBinaryMemoryUse операцией += с LinkedProgram->GetProgramBinarySize()
1701 Вызывает INC_DWORD_STAT(STAT_OpenGLShaderLRUProgramCount)
```

<a id="sym-1508473"></a>

## FGLProgramCacheLRU::AddOrReplaceEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1704 · function

```
void FGLProgramCacheLRU::AddOrReplaceEvicted(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinaryData)
```

AST · строки 1704–1714

```
1706 Вызывает checkf(!LRU.Contains(ProgramKey), TEXT("Program is already in the LRU program list: %s"), *ProgramKey.ToString())
1709 Объявляет — FEvictedGLProgram& test = EvictedPrograms.Emplace(ProgramKey, FEvictedGLProgram(ProgramKey, MoveTemp(ProgramBinaryData)));
1713 Вызывает INC_DWORD_STAT(STAT_OpenGLShaderLRUEvictedProgramCount)
```

<a id="sym-1508474"></a>

## FGLProgramCacheLRU::Find

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1716 · function

```
FOpenGLLinkedProgram * FGLProgramCacheLRU::Find(const FOpenGLProgramKey & ProgramKey,bool bFindAndCreateEvictedProgram)
```

AST · строки 1716–1735

```
1719 Объявляет — FOpenGLLinkedProgram *const * Found = LRU.FindAndTouch(ProgramKey);
1720 Если (Found)
1722   Вызывает check((*Found)->LRUInfo.LRUNode.IsValidId())
1724   Возвращает *Found
1727 Если ( bFindAndCreateEvictedProgram )
1729   Возвращает FindEvictedAndUpdateLRU(ProgramKey)
1731 Иначе
1733   Возвращает FindEvicted(ProgramKey)
```

<a id="sym-1508475"></a>

## FGLProgramCacheLRU::Contains

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1737 · function

```
bool FGLProgramCacheLRU::Contains(const FOpenGLProgramKey & ProgramKey) const
```

AST · строки 1737–1740

```
1739 Возвращает LRU.Contains(ProgramKey) || EvictedPrograms.Contains(ProgramKey)
```

<a id="sym-1508476"></a>

## FGLProgramCacheLRU::Touch

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1742 · function

```
void FGLProgramCacheLRU::Touch(FOpenGLLinkedProgram * LinkedProgram)
```

AST · строки 1742–1754

```
1744 Если (LinkedProgram->LRUInfo.LRUNode.IsValidId())
1746   Вызывает LRU.MarkAsRecent(LinkedProgram->LRUInfo.LRUNode)
1748 Иначе
1751   Вызывает ensure(FindEvictedAndUpdateLRU(LinkedProgram->ProgramKey))
1753 Вызывает LinkedProgram->LRUInfo.Touch()
```

<a id="sym-1508477"></a>

## FGLProgramCacheLRU::Empty

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1756 · function

```
void FGLProgramCacheLRU::Empty()
```

AST · строки 1756–1772

```
1759 Перебор — for (auto const& Pair : EvictedPrograms)
1761   Объявляет — FOpenGLLinkedProgram* LinkedProgram = Pair.Value.GetLinkedProgram();
1762   Операция — delete LinkedProgram
1764 Вызывает EvictedPrograms.Empty()
1767 Перебор — for (FOpenGLLinkedProgram* Value : LRU)
1769   Операция — delete Value
1771 Вызывает LRU.Empty(LRUCapacity)
```

<a id="sym-1508478"></a>

## FGLProgramCache::IsUsingLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1789 · function

```
bool FGLProgramCache::IsUsingLRU()
```

AST · строки 1789–1803

```
1791 Если (UseLRUCacheStatus == -1)
1793   Если (CVarEnableLRU.GetValueOnAnyThread() && !FOpenGL::SupportsProgramBinary())
1795     Вызывает UE_LOGF(LogRHI, Warning, "Requesting OpenGL program LRU cache, but program binary is not supported by driver. Falling back to non-lru cache.")
1798   Записывает в UseLRUCacheStatus значение CVarEnableLRU.GetValueOnAnyThread() == 1 && FOpenGLProgramBinaryCache::IsEnabled()
1799   Вызывает UE_LOGF(LogRHI, Log, "OpenGL program LRU cache active = %d (%d, %d)", UseLRUCacheStatus, CVarEnableLRU.GetValueOnAnyThread(), FOpenGLProgramBinaryCache::IsEnabled())
1801 Вызывает check(UseLRUCacheStatus != -1)
1802 Возвращает UseLRUCacheStatus == 1
```

<a id="sym-1508479"></a>

## FGLProgramCache::Touch

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1805 · function

```
void FGLProgramCache::Touch(FOpenGLLinkedProgram * LinkedProgram)
```

AST · строки 1805–1811

```
1807 Если (IsUsingLRU())
1809   Вызывает ProgramCacheLRU.Touch(LinkedProgram)
```

<a id="sym-1508480"></a>

## FGLProgramCache::Find

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1813 · function

```
FOpenGLLinkedProgram * FGLProgramCache::Find(const FOpenGLProgramKey & ProgramKey,bool bFindAndCreateEvictedProgram)
```

AST · строки 1813–1824

```
1815 Если (IsUsingLRU())
1817   Возвращает ProgramCacheLRU.Find(ProgramKey, bFindAndCreateEvictedProgram)
1819 Иначе
1821   Объявляет — FOpenGLLinkedProgram** FoundProgram = ProgramCache.Find(ProgramKey);
1822   Возвращает FoundProgram ? *FoundProgram : nullptr
```

<a id="sym-1508481"></a>

## FGLProgramCache::Contains

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1826 · function

```
bool FGLProgramCache::Contains(const FOpenGLProgramKey & ProgramKey) const
```

AST · строки 1826–1836

```
1828 Если (IsUsingLRU())
1830   Возвращает ProgramCacheLRU.Contains(ProgramKey)
1832 Иначе
1834   Возвращает ProgramCache.Contains(ProgramKey)
```

<a id="sym-1508482"></a>

## FGLProgramCache::Add

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1839 · function

```
void FGLProgramCache::Add(const FOpenGLProgramKey & ProgramKey,FOpenGLLinkedProgram * LinkedProgram)
```

AST · строки 1839–1850

```
1841 Если (IsUsingLRU())
1843   Вызывает ProgramCacheLRU.Add(ProgramKey, LinkedProgram)
1845 Иначе
1847   Вызывает check(!ProgramCache.Contains(ProgramKey))
1848   Вызывает ProgramCache.Add(ProgramKey, LinkedProgram)
```

<a id="sym-1508483"></a>

## FGLProgramCache::Empty

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1852 · function

```
void FGLProgramCache::Empty()
```

AST · строки 1852–1867

```
1854 Если (IsUsingLRU())
1856   Вызывает ProgramCacheLRU.Empty()
1858 Иначе
1861   Перебор — for (auto& Pair : ProgramCache)
1863     Операция — delete Pair.Value
1865   Вызывает ProgramCache.Empty()
```

<a id="sym-1508484"></a>

## FGLProgramCache::IsLRUAtCapacity

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1869 · function

```
bool FGLProgramCache::IsLRUAtCapacity() const
```

AST · строки 1869–1877

```
1871 Если (IsUsingLRU())
1873   Вызывает ProgramCacheLRU.IsLRUAtCapacity()
1876 Возвращает false
```

<a id="sym-1508485"></a>

## FGLProgramCache::EvictMostRecent

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1879 · function

```
void FGLProgramCache::EvictMostRecent()
```

AST · строки 1879–1886

```
1881 Вызывает check(IsUsingLRU())
1882 Если ( ProgramCacheLRU.LRU.Num() )
1884   Вызывает ProgramCacheLRU.EvictMostRecentFromLRU()
```

<a id="sym-1508486"></a>

## FGLProgramCache::EvictLeastRecentByPredicate

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1888 · function

```
void FGLProgramCache::EvictLeastRecentByPredicate(TUniqueFunction<bool (FOpenGLLinkedProgram *)> Pred)
```

AST · строки 1888–1895

```
1890 Вызывает check(IsUsingLRU())
1891 Если (ProgramCacheLRU.LRU.Num())
1893   Вызывает ProgramCacheLRU.EvictLeastRecentByPredicate(MoveTemp(Pred))
```

<a id="sym-1508487"></a>

## FGLProgramCache::EvictProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1897 · function

```
void FGLProgramCache::EvictProgram(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1897–1901

```
1899 Вызывает check(IsUsingLRU())
1900 Вызывает ProgramCacheLRU.EvictProgramFromLRU(ProgramKey)
```

<a id="sym-1508488"></a>

## FGLProgramCache::AddEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1903 · function

```
void FGLProgramCache::AddEvicted(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinary)
```

AST · строки 1903–1908

```
1905 Вызывает check(IsUsingLRU())
1906 Вызывает check(!Contains(ProgramKey))
1907 Вызывает AddOrReplaceEvicted(ProgramKey, MoveTemp(ProgramBinary))
```

<a id="sym-1508489"></a>

## FGLProgramCache::AddOrReplaceEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1910 · function

```
void FGLProgramCache::AddOrReplaceEvicted(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinary)
```

AST · строки 1910–1914

```
1912 Вызывает check(IsUsingLRU())
1913 Вызывает ProgramCacheLRU.AddOrReplaceEvicted(ProgramKey, MoveTemp(ProgramBinary))
```

<a id="sym-1508490"></a>

## FGLProgramCache::IsEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1916 · function

```
bool FGLProgramCache::IsEvicted(const FOpenGLProgramKey & ProgramKey)
```

AST · строки 1916–1920

```
1918 Вызывает check(IsUsingLRU())
1919 Возвращает ProgramCacheLRU.IsEvicted(ProgramKey)
```

<a id="sym-1508491"></a>

## FGLProgramCache::GetLRUSize

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1922 · function

```
int32 FGLProgramCache::GetLRUSize() const
```

AST · строки 1922–1926

```
1924 Вызывает check(IsUsingLRU())
1925 Возвращает ProgramCacheLRU.GetLRUSize()
```

<a id="sym-1508492"></a>

## GetOpenGLProgramsCache

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1929 · function

```
FGLProgramCache & GetOpenGLProgramsCache()
```

Границы Ctags · строки 1929–1934

```
1931 Вызывает check(IsInRenderingThread() || IsInRHIThread())
1932 Объявляет — static FGLProgramCache ProgramsCache;
1933 Возвращает ProgramsCache
```

<a id="sym-1508493"></a>

## FOpenGLLinkedProgram::FShaderStage::FShaderStage

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 1947 · function

```
FOpenGLLinkedProgram::FShaderStage::FShaderStage(FOpenGLLinkedProgramBase & ProgramBase,FOpenGLShader const & Shader,CrossCompiler::EShaderStage const Stage,uint32 const FirstUniformBuffer)
```

Границы Ctags · строки 1947–2187

```
1950 Объявляет — static const GLint FirstTextureUnit[CrossCompiler::NUM_SHADER_STAGES] = { FOpenGL::GetFirstVertexTextureUnit(), FOpenGL::GetFirstPixelTextureUnit(), FOpenGL::GetFirstGeometryTextureUnit(), 0, 0, FOpenGL::GetFirstComputeTextureUnit() };
1960 Объявляет — static const GLint MaxTextureUnit[CrossCompiler::NUM_SHADER_STAGES] = { FOpenGL::GetMaxVertexTextureImageUnits(), FOpenGL::GetMaxTextureImageUnits(), FOpenGL::GetMaxGeometryTextureImageUnits(), 0, 0, FOpenGL::GetMaxComputeTextureImageUnits() };
1970 Объявляет — static const GLint FirstUAVUnit[CrossCompiler::NUM_SHADER_STAGES] = { FOpenGL::GetFirstVertexUAVUnit(), FOpenGL::GetFirstPixelUAVUnit(), OGL_UAV_NOT_SUPPORTED_FOR_GRAPHICS_UNIT, OGL_UAV_NOT_SUPPORTED_FOR_GRAPHICS_UNIT, OGL_UAV_NOT_SUPPORTED_FOR_GRAPHICS_UNIT, FOpenGL::GetFirstComputeUAVUnit() };
1980 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderBindParameterTime)
1981 Вызывает VERIFY_GL_SCOPE()
1983 Объявляет — FOpenGLUniformName Name;
1984 Записывает в Name.Buffer[0] значение CrossCompiler::ShaderStageIndexToTypeName(Stage)
1988 Записывает в Name.Buffer[1] значение 'u'
1989 Записывает в Name.Buffer[2] значение '_'
1990 Записывает в Name.Buffer[3] значение 0
1991 Записывает в Name.Buffer[4] значение 0
1993 Объявляет — TArray<FPackedUniformInfo, TInlineAllocator<CrossCompiler::PACKED_TYPEINDEX_MAX>> LocalPackedUniformInfos;
1994 Цикл — for (uint8 Index = 0; Index < CrossCompiler::PACKED_TYPEINDEX_MAX; ++Index)
1996   Объявляет — uint8 ArrayIndexType = CrossCompiler::PackedTypeIndexToTypeName(Index);
1997   Записывает в Name.Buffer[3] значение ArrayIndexType
1999   Объявляет — GLint Location = glGetUniformLocation(ProgramBase.Program, Name.Buffer);
2000   Если ((int32)Location != -1)
2002     Вызывает LocalPackedUniformInfos.Add({ Location, ArrayIndexType, Index })
2006 Вызывает PackedUniformInfos.Empty(Bindings.PackedGlobalArrays.Num())
2007 Перебор — for (auto const& PackedArray : Bindings.PackedGlobalArrays)
2009   Объявляет — FPackedUniformInfo OutInfo = { -1, PackedArray.TypeName, CrossCompiler::PACKED_TYPEINDEX_MAX };
2012   Перебор — for (auto const& ReflectedInfo : LocalPackedUniformInfos)
2014     Если (ReflectedInfo.ArrayType == PackedArray.TypeName)
2016       Записывает в OutInfo значение ReflectedInfo
2017       Выходит из ближайшего цикла или switch — break;
2021   Вызывает PackedUniformInfos.Add(OutInfo)
2027 Записывает в Name.Buffer[1] значение 'c'
2028 Записывает в Name.Buffer[2] значение 0
2029 Записывает в Name.Buffer[3] значение 0
2030 Записывает в Name.Buffer[4] значение 0
2031 Записывает в Name.Buffer[5] значение 0
2032 Записывает в Name.Buffer[6] значение 0
2034 Вызывает PackedUniformBufferInfos.SetNum(Bindings.NumUniformBuffers)
2036 Вызывает check(Bindings.PackedUniformBuffers.Num() <= Bindings.NumUniformBuffers)
2038 Цикл — for (int32 UB = 0; UB < Bindings.PackedUniformBuffers.Num(); ++UB)
2040   Объявляет — const TArray<CrossCompiler::FPackedArrayInfo>& PackedInfo = Bindings.PackedUniformBuffers[UB];
2041   Объявляет — TArray<FPackedUniformInfo>& PackedBuffers = PackedUniformBufferInfos[UB];
2043   Объявляет — ANSICHAR* Str = Name.SetIndex(2, UB);
2044   Записывает в *Str++ значение '_'
2045   Записывает в Str[1] значение 0
2047   Перебор — for (auto const& Info : PackedInfo)
2049     Записывает в Str[0] значение Info.TypeName
2051     Объявляет — GLint Location = glGetUniformLocation(ProgramBase.Program, Name.Buffer);
2052     Вызывает PackedBuffers.Add({ Location, Info.TypeName, Info.TypeIndex })
2058 Вызывает LastEmulatedUniformBufferSet.Empty(Bindings.NumUniformBuffers)
2059 Вызывает LastEmulatedUniformBufferSet.AddZeroed(Bindings.NumUniformBuffers)
2062 Записывает в Name.Buffer[1] значение 's'
2063 Записывает в Name.Buffer[2] значение 0
2064 Записывает в Name.Buffer[3] значение 0
2065 Записывает в Name.Buffer[4] значение 0
2067 Объявляет — int32 LastFoundIndex = -1;
2068 Цикл — for (int32 SamplerIndex = 0; SamplerIndex < Bindings.NumSamplers; ++SamplerIndex)
2070   Вызывает Name.SetIndex(2, SamplerIndex)
2072   Объявляет — GLint Location = glGetUniformLocation(ProgramBase.Program, Name.Buffer);
2073   Если (Location == -1)
2075     Если (LastFoundIndex != -1)
2078       Вызывает Name.SetIndex(2, LastFoundIndex)
2080       Объявляет — int32 OffsetOfArraySpecifier = (LastFoundIndex > 9) ? 4 : 3;
2081       Объявляет — int32 ArrayIndex = SamplerIndex - LastFoundIndex;
2083       Записывает в Name.Buffer[OffsetOfArraySpecifier] значение '['
2084       Объявляет — ANSICHAR* EndBracket = Name.SetIndex(OffsetOfArraySpecifier + 1, ArrayIndex);
2085       Записывает в *EndBracket++ значение ']'
2086       Записывает в *EndBracket значение 0
2088       Записывает в Location значение glGetUniformLocation(ProgramBase.Program, Name.Buffer)
2091   Иначе
2093     Записывает в LastFoundIndex значение SamplerIndex
2096   Если (Location != -1)
2098     Вызывает FOpenGL::ProgramUniform1i(ProgramBase.Program, Location, FirstTextureUnit[Stage] + SamplerIndex)
2100     Записывает в ProgramBase.TextureStageNeeds[ FirstTextureUnit[Stage] + SamplerIndex ] значение true
2101     Записывает в ProgramBase.MaxTextureStage значение FMath::Max(ProgramBase.MaxTextureStage, FirstTextureUnit[Stage] + SamplerIndex)
2103     Если (SamplerIndex >= MaxTextureUnit[Stage])
2105       Вызывает UE_LOGF(LogShaders, Error, "%ls has a shader using too many textures (idx %d, max allowed %d) at stage %d", *ProgramBase.ProgramKey.ToString(), SamplerIndex, MaxTextureUnit[Stage] - 1, Stage)
2106       Вызывает checkNoEntry()
2112 Записывает в Name.Buffer[1] значение 'i'
2113 Записывает в Name.Buffer[2] значение 0
2114 Записывает в Name.Buffer[3] значение 0
2115 Записывает в Name.Buffer[4] значение 0
2117 Объявляет — int32 LastFoundUAVIndex = -1;
2118 Цикл — for (int32 UAVIndex = 0; UAVIndex < Bindings.NumUAVs; ++UAVIndex)
2120   Объявляет — ANSICHAR* Str = Name.SetIndex(2, UAVIndex);
2121   Объявляет — GLint Location = glGetUniformLocation(ProgramBase.Program, Name.Buffer);
2122   Если (Location == -1)
2125     Записывает в Str[0] значение '_'
2126     Записывает в Str[1] значение 'V'
2127     Записывает в Str[2] значение 'A'
2128     Записывает в Str[3] значение 'R'
2129     Записывает в Str[4] значение '\0'
2130     Записывает в Location значение glGetProgramResourceIndex(ProgramBase.Program, GL_SHADER_STORAGE_BLOCK, Name.Buffer)
2133   Если (Location == -1)
2135     Если (LastFoundUAVIndex != -1)
2138       Вызывает Name.SetIndex(2, LastFoundUAVIndex)
2140       Объявляет — int32 OffsetOfArraySpecifier = (LastFoundUAVIndex > 9) ? 4 : 3;
2141       Объявляет — int32 ArrayIndex = UAVIndex-LastFoundUAVIndex;
2143       Записывает в Name.Buffer[OffsetOfArraySpecifier] значение '['
2144       Объявляет — ANSICHAR* EndBracket = Name.SetIndex(OffsetOfArraySpecifier + 1, ArrayIndex);
2145       Записывает в *EndBracket++ значение ']'
2146       Записывает в *EndBracket значение '\0'
2148       Записывает в Location значение glGetUniformLocation(ProgramBase.Program, Name.Buffer)
2151   Иначе
2153     Записывает в LastFoundUAVIndex значение UAVIndex
2156   Если (Location != -1)
2162     Вызывает checkf(Stage == CrossCompiler::SHADER_STAGE_COMPUTE || Stage == CrossCompiler::SHADER_STAGE_PIXEL, TEXT("%s uses UAV in vertex shader"), *ProgramBase.ProgramKey.ToString())
2164     Записывает в ProgramBase.UAVStageNeeds[ FirstUAVUnit[Stage] + UAVIndex ] значение true
2165     Записывает в ProgramBase.MaxUAVUnitUsed значение FMath::Max(ProgramBase.MaxUAVUnitUsed, FirstUAVUnit[Stage] + UAVIndex)
2170 Если (FOpenGL::SupportsUniformBuffers())
2172   Записывает в Name.Buffer[1] значение 'b'
2173   Записывает в Name.Buffer[2] значение 0
2174   Записывает в Name.Buffer[3] значение 0
2175   Записывает в Name.Buffer[4] значение 0
2176   Цикл — for (int32 BufferIndex = 0; BufferIndex < Bindings.NumUniformBuffers; ++BufferIndex)
2178     Вызывает Name.SetIndex(2, BufferIndex)
2180     Объявляет — GLint Location = FOpenGL::GetUniformBlockIndex(ProgramBase.Program, Name.Buffer);
2181     Если (Location >= 0)
2183       Вызывает FOpenGL::UniformBlockBinding(ProgramBase.Program, Location, FirstUniformBuffer + BufferIndex)
```

<a id="sym-1508494"></a>

## UniformData::UniformData

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2212 · function

```
UniformData::UniformData(uint32 InOffset,uint32 InArrayElements)
```

AST · строки 2212–2216

```
2213 Инициализирует — : Offset(InOffset) , ArrayElements(InArrayElements)
2215 Пустое тело функции.
```

<a id="sym-1508495"></a>

## UniformData::operator ==

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2220 · function

```
bool UniformData::operator ==(const UniformData & RHS) const
```

AST · строки 2220–2223

```
2222 Возвращает Offset == RHS.Offset && ArrayElements == RHS.ArrayElements
```

<a id="sym-1508496"></a>

## UniformData::operator !=

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2224 · function

```
bool UniformData::operator !=(const UniformData & RHS) const
```

AST · строки 2224–2227

```
2226 Возвращает !(*this == RHS)
```

<a id="sym-1508497"></a>

## VerifyUniformLayout

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2230 · function

```
void VerifyUniformLayout(const FString & BlockName,const TCHAR * UniformName,const UniformData & GLSLUniform)
```

AST · строки 2230–2317

```
2235 Объявляет — static TMap<FString, UniformData> Uniforms;
2237 Если (!Uniforms.Num())
2239   Цикл — for (TLinkedList<FShaderParametersMetadata*>::TIterator StructIt(FShaderParametersMetadata::GetStructList()); StructIt; StructIt.Next())
2241     Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_DUMP
2242       Вызывает UE_LOGF(LogRHI, Log, "UniformBufferStruct %ls %ls %d", StructIt->GetStructTypeName(), StructIt->GetShaderVariableName(), StructIt->GetSize() )
2248     Объявляет — const TArray<FShaderParametersMetadata::FMember>& StructMembers = StructIt->GetMembers();
2249     Цикл — for(int32 MemberIndex = 0;MemberIndex < StructMembers.Num();++MemberIndex)
2251       Объявляет — const FShaderParametersMetadata::FMember& Member = StructMembers[MemberIndex];
2253       Объявляет — FString BaseTypeName;
2254       Выбор ветви — switch(Member.GetBaseType())
2256         Ветка UBMT_NESTED_STRUCT
2256           Записывает в BaseTypeName значение TEXT("struct")
2256           Выходит из ближайшего цикла или switch — break;
2257         Ветка UBMT_INT32
2257           Записывает в BaseTypeName значение TEXT("int")
2257           Выходит из ближайшего цикла или switch — break;
2258         Ветка UBMT_UINT32
2258           Записывает в BaseTypeName значение TEXT("uint")
2258           Выходит из ближайшего цикла или switch — break;
2259         Ветка UBMT_FLOAT32
2259           Записывает в BaseTypeName значение TEXT("float")
2259           Выходит из ближайшего цикла или switch — break;
2260         Ветка UBMT_TEXTURE
2260           Записывает в BaseTypeName значение TEXT("texture")
2260           Выходит из ближайшего цикла или switch — break;
2261         Ветка UBMT_SAMPLER
2261           Записывает в BaseTypeName значение TEXT("sampler")
2261           Выходит из ближайшего цикла или switch — break;
2262         Ветка default
2262           Вызывает UE_LOGF(LogShaders, Fatal,"Unrecognized uniform buffer struct member base type.")
2263       Операция — ;
2264       Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_DUMP
2265         Вызывает UE_LOGF(LogRHI, Log, "  +%d %ls%dx%d %ls[%d]", Member.GetOffset(), *BaseTypeName, Member.GetNumRows(), Member.GetNumColumns(), Member.GetName(), Member.GetNumElements() )
2274       Объявляет — FString CompositeName = FString(StructIt->GetShaderVariableName()) + TEXT("_") + Member.GetName();
2277       Если (Member.GetNumElements())
2279         Обновляет CompositeName операцией += с TEXT("[0]")
2282       Вызывает check(!Uniforms.Contains(CompositeName))
2283       Вызывает Uniforms.Add(CompositeName, UniformData(Member.GetOffset(), Member.GetNumElements()))
2288 Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_NAME_MANGLING_CL1862097
2297   Объявляет — FString RequestedUniformName(UniformName);
2298   Записывает в RequestedUniformName значение RequestedUniformName.Replace(*BlockName, TEXT(""))
2299   Если (RequestedUniformName.StartsWith(TEXT("."), ESearchCase::CaseSensitive))
2301     Вызывает RequestedUniformName.RightChopInline(1, false)
2303   Ветка препроцессора — #else
2304     Объявляет — FString RequestedUniformName = UniformName;
2307 Объявляет — const UniformData* FoundUniform = Uniforms.Find(RequestedUniformName);
2310 Если (!(RequestedUniformName.StartsWith("Material_") || RequestedUniformName.StartsWith("MaterialCollection")))
2312   Если (!FoundUniform || (*FoundUniform != GLSLUniform))
2314     Вызывает UE_LOGF(LogRHI, Fatal, "uniform buffer member %ls in the GLSL source doesn't match it's declaration in it's FShaderParametersMetadata", *RequestedUniformName)
```

<a id="sym-1508498"></a>

## VerifyUniformBufferLayouts

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2319 · function

```
void VerifyUniformBufferLayouts(GLuint Program)
```

AST · строки 2319–2440

```
2321 Объявляет — GLint NumBlocks = 0;
2322 Вызывает glGetProgramiv(Program, GL_ACTIVE_UNIFORM_BLOCKS, &NumBlocks)
2324 Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_DUMP
2325   Вызывает UE_LOGF(LogRHI, Log, "program %d has %d uniform blocks", Program, NumBlocks)
2328 Цикл — for(GLint BlockIndex = 0; BlockIndex < NumBlocks; ++BlockIndex)
2330   Объявляет — const GLsizei BufferSize = 256;
2331   Объявляет — char Buffer[BufferSize] = {0};
2332   Объявляет — GLsizei Length = 0;
2334   Объявляет — GLint ActiveUniforms = 0;
2335   Объявляет — GLint BlockBytes = 0;
2337   Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_ACTIVE_UNIFORMS, &ActiveUniforms)
2338   Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_DATA_SIZE, &BlockBytes)
2339   Вызывает glGetActiveUniformBlockName(Program, BlockIndex, BufferSize, &Length, Buffer)
2341   Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_NAME_MANGLING_CL1862097
2342     Объявляет — FString BlockName(Buffer);
2345   Объявляет — FString ReferencedBy;
2347   Объявляет — GLint ReferencedByVS = 0;
2348   Объявляет — GLint ReferencedByPS = 0;
2349   Объявляет — GLint ReferencedByGS = 0;
2350   Объявляет — GLint ReferencedByHS = 0;
2351   Объявляет — GLint ReferencedByDS = 0;
2352   Объявляет — GLint ReferencedByCS = 0;
2354   Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_REFERENCED_BY_VERTEX_SHADER, &ReferencedByVS)
2355   Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_REFERENCED_BY_FRAGMENT_SHADER, &ReferencedByPS)
2356   Ветка препроцессора — #ifdef GL_UNIFORM_BLOCK_REFERENCED_BY_GEOMETRY_SHADER
2357     Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_REFERENCED_BY_GEOMETRY_SHADER, &ReferencedByGS)
2359   Если (GMaxRHIFeatureLevel >= ERHIFeatureLevel::SM5)
2361     Ветка препроцессора — #ifdef GL_UNIFORM_BLOCK_REFERENCED_BY_TESS_CONTROL_SHADER
2362       Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_REFERENCED_BY_TESS_CONTROL_SHADER, &ReferencedByHS)
2363       Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_REFERENCED_BY_TESS_EVALUATION_SHADER, &ReferencedByDS)
2367   Ветка препроцессора — #ifdef GL_UNIFORM_BLOCK_REFERENCED_BY_COMPUTE_SHADER
2368     Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_REFERENCED_BY_COMPUTE_SHADER, &ReferencedByCS)
2371   Если (ReferencedByVS)
2371     Обновляет ReferencedBy операцией += с TEXT("V")
2372   Если (ReferencedByHS)
2372     Обновляет ReferencedBy операцией += с TEXT("H")
2373   Если (ReferencedByDS)
2373     Обновляет ReferencedBy операцией += с TEXT("D")
2374   Если (ReferencedByGS)
2374     Обновляет ReferencedBy операцией += с TEXT("G")
2375   Если (ReferencedByPS)
2375     Обновляет ReferencedBy операцией += с TEXT("P")
2376   Если (ReferencedByCS)
2376     Обновляет ReferencedBy операцией += с TEXT("C")
2378   Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_DUMP
2379     Вызывает UE_LOGF(LogRHI, Log, "  [%d] uniform block (%ls) = %ls, %d active uniforms, %d bytes {", BlockIndex, *ReferencedBy, ANSI_TO_TCHAR(Buffer), ActiveUniforms, BlockBytes )
2387   Если (ActiveUniforms)
2390     Объявляет — TArray<GLint> ActiveUniformIndices;
2391     Вызывает ActiveUniformIndices.Init(ActiveUniforms)
2393     Вызывает glGetActiveUniformBlockiv(Program, BlockIndex, GL_UNIFORM_BLOCK_ACTIVE_UNIFORM_INDICES, ActiveUniformIndices.GetData())
2395     Объявляет — TArray<GLint> ActiveUniformOffsets(ActiveUniformIndices);
2396     Вызывает glGetActiveUniformsiv(Program, ActiveUniforms, reinterpret_cast<const GLuint*>(ActiveUniformIndices.GetData()), GL_UNIFORM_OFFSET, ActiveUniformOffsets.GetData())
2398     Объявляет — TArray<GLint> ActiveUniformSizes(ActiveUniformIndices);
2399     Вызывает glGetActiveUniformsiv(Program, ActiveUniforms, reinterpret_cast<const GLuint*>(ActiveUniformIndices.GetData()), GL_UNIFORM_SIZE, ActiveUniformSizes.GetData())
2401     Объявляет — TArray<GLint> ActiveUniformTypes(ActiveUniformIndices);
2402     Вызывает glGetActiveUniformsiv(Program, ActiveUniforms, reinterpret_cast<const GLuint*>(ActiveUniformIndices.GetData()), GL_UNIFORM_TYPE, ActiveUniformTypes.GetData())
2404     Объявляет — TArray<GLint> ActiveUniformArrayStrides(ActiveUniformIndices);
2405     Вызывает glGetActiveUniformsiv(Program, ActiveUniforms, reinterpret_cast<const GLuint*>(ActiveUniformIndices.GetData()), GL_UNIFORM_ARRAY_STRIDE, ActiveUniformArrayStrides.GetData())
2407     Объявляет — extern const TCHAR* GetGLUniformTypeString( GLint UniformType );
2409     Цикл — for(GLint i = 0; i < ActiveUniformIndices.Num(); ++i)
2411       Объявляет — const GLint UniformIndex = ActiveUniformIndices[i];
2412       Объявляет — GLsizei Size = 0;
2413       Объявляет — GLenum Type = 0;
2414       Вызывает glGetActiveUniform(Program, UniformIndex , BufferSize, &Length, &Size, &Type, Buffer)
2416       Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_DUMP
2417         Вызывает UE_LOGF(LogRHI, Log, "    [%d] +%d %ls %ls %d elements %d array stride", UniformIndex, ActiveUniformOffsets[i], GetGLUniformTypeString(ActiveUniformTypes[i]), ANSI_TO_TCHAR(Buffer), ActiveUniformSizes[i], ActiveUniformArrayStrides[i] )
2427       Объявляет — const UniformData GLSLUniform ( ActiveUniformOffsets[i], ActiveUniformArrayStrides[i] > 0 ? ActiveUniformSizes[i] : 0 // GLSL has 1 as array size for non-array uniforms, but FShaderParametersMetadata assumes 0 );
2432       Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_NAME_MANGLING_CL1862097
2433         Вызывает VerifyUniformLayout(BlockName, ANSI_TO_TCHAR(Buffer), GLSLUniform)
2434         Ветка препроцессора — #else
2435           Вызывает VerifyUniformLayout(ANSI_TO_TCHAR(Buffer), GLSLUniform)
```

<a id="sym-1508499"></a>

## FOpenGLLinkedProgram::FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2446 · function

```
FOpenGLLinkedProgram::FOpenGLLinkedProgram(const FOpenGLProgramKey & InProgramKey,GLuint InProgram)
```

AST · строки 2446–2448

```
2447 Инициализирует — : FOpenGLLinkedProgramBase(InProgramKey, InProgram)
2448 Пустое тело функции.
```

<a id="sym-1508500"></a>

## FOpenGLLinkedProgram::FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2450 · function

```
FOpenGLLinkedProgram::FOpenGLLinkedProgram(FOpenGLVertexShader * VertexShader,FOpenGLPixelShader * PixelShader,FOpenGLGeometryShader * GeometryShader)
```

AST · строки 2450–2528

```
2451 Инициализирует — : FOpenGLLinkedProgramBase(FOpenGLProgramKey(VertexShader, PixelShader, GeometryShader), 0)
2453 Вызывает VERIFY_GL_SCOPE()
2454 Вызывает OGL_BINARYCACHE_STATS_MARKBINARYCACHEMISS(ProgramKey, true)
2457 Вызывает VertexShader->ConditionalyCompile()
2458 Вызывает PixelShader->ConditionalyCompile()
2460 Если (GeometryShader)
2462   Вызывает GeometryShader->ConditionalyCompile()
2465 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderLinkTime)
2467 Вызывает FOpenGL::GenProgramPipelines(1, &Program)
2469 Вызывает check(VertexShader->Resource)
2470 Вызывает FOpenGL::UseProgramStages(Program, GL_VERTEX_SHADER_BIT, VertexShader->Resource)
2472 Вызывает check(PixelShader->Resource)
2473 Вызывает FOpenGL::UseProgramStages(Program, GL_FRAGMENT_SHADER_BIT, PixelShader->Resource)
2475 Если (GeometryShader)
2477   Вызывает check(GeometryShader->Resource)
2478   Вызывает FOpenGL::UseProgramStages(Program, GL_GEOMETRY_SHADER_BIT, GeometryShader->Resource)
2481 Если (FOpenGLProgramBinaryCache::IsEnabled() || FGLProgramCache::IsUsingLRU())
2483   Вызывает FOpenGL::ProgramParameter(Program, PROGRAM_BINARY_RETRIEVABLE_HINT, GL_TRUE)
2487 Вызывает glLinkProgram(Program)
2489 Если (!VerifyLinkedProgram(Program))
2491   Ветка препроцессора — #if DEBUG_GL_SHADERS
2494     Вызывает UE_LOGF(LogRHI, Error, "Vertex Shader:\n%ls", ANSI_TO_TCHAR(VertexShader->GlslCode.GetData()))
2498     Вызывает UE_LOGF(LogRHI, Error, "Pixel Shader:\n%ls", ANSI_TO_TCHAR(PixelShader->GlslCode.GetData()))
2500     Если (GeometryShader)
2502       Вызывает UE_LOGF(LogRHI, Error, "Geometry Shader:\n%ls", ANSI_TO_TCHAR(GeometryShader->GlslCode.GetData()))
2505   Вызывает RHIGetPanicDelegate().ExecuteIfBound(FName("FailedProgramLink"))
2506   Вызывает UE_LOGF(LogRHI, Fatal, "Failed to link graphics program [%ls]. Current total programs: %d", *ProgramKey.ToString(), GNumPrograms)
2509 Вызывает SetNewProgramStats(Program)
2511 Вызывает FOpenGL::BindProgramPipeline(Program)
2513 Вызывает Config.Emplace<FGraphicsProgram>(*this, VertexShader, PixelShader, GeometryShader)
2515 Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_VERIFICATION
2516   Вызывает VerifyUniformBufferLayouts(Program)
2520 Если (ShouldCacheAllProgramBinaries() && FOpenGLProgramBinaryCache::RequiresCaching(ProgramKey))
2523   Объявляет — FOpenGLProgramBinary CompiledProgram = UE::OpenGL::GetProgramBinaryFromGLProgram(Program);
2524   Вызывает FOpenGLProgramBinaryCache::CacheProgramBinary(ProgramKey, TUniqueObj<FOpenGLProgramBinary>(MoveTemp(CompiledProgram)))
2527 Вызывает GetOpenGLProgramsCache().Add(ProgramKey, this)
```

<a id="sym-1508501"></a>

## FOpenGLLinkedProgram::FOpenGLLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2530 · function

```
FOpenGLLinkedProgram::FOpenGLLinkedProgram(FOpenGLComputeShader * ComputeShader)
```

AST · строки 2530–2578

```
2531 Инициализирует — : FOpenGLLinkedProgramBase(FOpenGLProgramKey(ComputeShader), 0)
2533 Вызывает check(!ComputeShader->LinkedProgram)
2534 Записывает в ComputeShader->LinkedProgram значение this
2538 Вызывает ComputeShader->ConditionalyCompile()
2540 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLShaderLinkTime)
2542 Вызывает FOpenGL::GenProgramPipelines(1, &Program)
2544 Вызывает check(ComputeShader->Resource)
2545 Вызывает FOpenGL::UseProgramStages(Program, GL_COMPUTE_SHADER_BIT, ComputeShader->Resource)
2547 Если (FOpenGLProgramBinaryCache::IsEnabled() || FGLProgramCache::IsUsingLRU())
2549   Вызывает FOpenGL::ProgramParameter(Program, PROGRAM_BINARY_RETRIEVABLE_HINT, GL_TRUE)
2553 Вызывает glLinkProgram(Program)
2555 Если (!VerifyLinkedProgram(Program))
2557   Ветка препроцессора — #if DEBUG_GL_SHADERS
2558     Вызывает UE_LOGF(LogRHI, Error, "Compute Shader:\n%ls", ANSI_TO_TCHAR(ComputeShader->GlslCode.GetData()))
2560   Вызывает checkf(false, TEXT("Compute shader failed to compile & link."))
2562   Объявляет — FName LinkFailurePanic = FName("FailedComputeProgramLink");
2563   Вызывает RHIGetPanicDelegate().ExecuteIfBound(LinkFailurePanic)
2564   Вызывает UE_LOGF(LogRHI, Fatal, "Failed to link compute program [%ls]. Current total programs: %d", *ProgramKey.ToString(), GNumPrograms)
2567 Вызывает SetNewProgramStats(Program)
2569 Вызывает FOpenGL::BindProgramPipeline(Program)
2571 Вызывает Config.Emplace<FComputeProgram>(*this, ComputeShader)
2573 Ветка препроцессора — #if ENABLE_UNIFORM_BUFFER_LAYOUT_VERIFICATION
2574   Вызывает VerifyUniformBufferLayouts(Program)
2577 Вызывает GetOpenGLProgramsCache().Add(ProgramKey, this)
```

<a id="sym-1508502"></a>

## FOpenGLDynamicRHI::LinkComputeProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2580 · function

```
void FOpenGLDynamicRHI::LinkComputeProgram(FRHIComputeShader * ComputeShaderRHI)
```

AST · строки 2580–2616

```
2582 Объявляет — FOpenGLComputeShader* ComputeShader = ResourceCast(ComputeShaderRHI);
2583 Если (ComputeShader->LinkedProgram)
2585   Завершает вызов без значения
2588 Вызывает VERIFY_GL_SCOPE()
2589 Вызывает check(ComputeShaderRHI->GetHash() != FShaderHash())
2591 Объявляет — FOpenGLProgramKey const ProgramKey = ComputeShaderRHI;
2592 Записывает в ComputeShader->LinkedProgram значение GetOpenGLProgramsCache().Find(ProgramKey, true)
2593 Если (!ComputeShader->LinkedProgram)
2596   Если (FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest(ProgramKey))
2598     Записывает в ComputeShader->LinkedProgram значение GetOpenGLProgramsCache().Find(ProgramKey, true)
2602 Если (ComputeShader->LinkedProgram == nullptr)
2605   Записывает в ContextState.Program значение -1
2606   Вызывает MarkShaderParameterCachesDirty(PendingState.ShaderParameters, true)
2607   Записывает в PendingState.LinkedProgramAndDirtyFlag значение nullptr
2609   Записывает в ComputeShader->LinkedProgram значение new FOpenGLLinkedProgram(ComputeShader)
2611 Иначе
2614   Вызывает ComputeShader->LinkedProgram->UpdateShaders<FOpenGLLinkedProgram::FComputeProgram>(ComputeShader)
```

<a id="sym-1508503"></a>

## FOpenGLDynamicRHI::RHICreateComputeShader

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2618 · function

```
FComputeShaderRHIRef FOpenGLDynamicRHI::RHICreateComputeShader(const FRHICreateShaderDesc & CreateShaderDesc)
```

AST · строки 2618–2621

```
2620 Возвращает new FOpenGLComputeShader(CreateShaderDesc.Code)
```

<a id="sym-1508504"></a>

## GetShaderStageSource

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2624 · function

```
FString GetShaderStageSource(TOpenGLStage * Shader)
```

AST · строки 2624–2651

```
2626 Объявляет — FString Source;
2627 Ветка препроцессора — #if DEBUG_GL_SHADERS
2628   Записывает в Source значение Shader->GlslCodeString
2629   Ветка препроцессора — #else
2630     Объявляет — GLsizei NumShaders = 0;
2631     Вызывает glGetProgramiv(Shader->Resource, GL_ATTACHED_SHADERS, (GLint*)&NumShaders)
2632     Если (NumShaders > 0)
2634       Объявляет — GLuint* Shaders = (GLuint*)alloca(sizeof(GLuint)*NumShaders);
2635       Вызывает glGetAttachedShaders(Shader->Resource, NumShaders, &NumShaders, Shaders)
2636       Цикл — for(int32 i = 0; i < NumShaders; i++)
2638         Объявляет — GLint Len = 0;
2639         Вызывает glGetShaderiv(Shaders[i], GL_SHADER_SOURCE_LENGTH, &Len)
2640         Если (Len > 0)
2642           Объявляет — ANSICHAR* Code = new ANSICHAR[Len + 1];
2643           Вызывает glGetShaderSource(Shaders[i], Len + 1, &Len, Code)
2644           Обновляет Source операцией += с Code
2645           Операция — delete [] Code
2650 Возвращает Source
```

<a id="sym-1508505"></a>

## FOpenGLProgramKey::FOpenGLProgramKey

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2664 · function

```
FOpenGLProgramKey::FOpenGLProgramKey(FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

AST · строки 2664–2673

```
2666 Записывает в ShaderHashes[CrossCompiler::SHADER_STAGE_VERTEX ] значение FOpenGLDynamicRHI::ResourceCast(VertexShaderRHI )->GetHash()
2667 Записывает в ShaderHashes[CrossCompiler::SHADER_STAGE_PIXEL ] значение FOpenGLDynamicRHI::ResourceCast(PixelShaderRHI )->GetHash()
2669 Если (GeometryShaderRHI)
2671   Записывает в ShaderHashes[CrossCompiler::SHADER_STAGE_GEOMETRY] значение FOpenGLDynamicRHI::ResourceCast(GeometryShaderRHI)->GetHash()
```

<a id="sym-1508506"></a>

## FOpenGLProgramKey::FOpenGLProgramKey

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2675 · function

```
FOpenGLProgramKey::FOpenGLProgramKey(FRHIComputeShader * ComputeShaderRHI)
```

AST · строки 2675–2678

```
2677 Записывает в ShaderHashes[CrossCompiler::SHADER_STAGE_COMPUTE] значение FOpenGLDynamicRHI::ResourceCast(ComputeShaderRHI)->GetHash()
```

<a id="sym-1508507"></a>

## CanCreateExternally

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2680 · function

```
bool CanCreateExternally(bool bIsFromPSO)
```

AST · строки 2680–2689

```
2682 Ветка препроцессора — #if PLATFORM_ANDROID
2683   Если (bIsFromPSO && FOpenGLProgramBinaryCache::IsBuildingCache() && FAndroidOpenGL::AreRemoteCompileServicesActive())
2685     Возвращает true
2688 Возвращает false
```

<a id="sym-1508508"></a>

## ExternalProgramCompile

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2691 · function

```
FOpenGLProgramBinary ExternalProgramCompile(const FOpenGLProgramKey & ProgramKey,FGraphicsPipelineStateInitializer::EPSOPrecacheCompileType PSOCompileType,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI)
```

AST · строки 2691–2741

```
2693 Объявляет — FOpenGLProgramBinary CompiledProgram;
2694 Ветка препроцессора — #if PLATFORM_ANDROID
2696   Объявляет — const FOpenGLCompiledShaderKey& VSKey = FOpenGLDynamicRHI::ResourceCast(VertexShaderRHI)->ShaderCodeKey;
2697   Объявляет — const FOpenGLCompiledShaderKey& PSKey = FOpenGLDynamicRHI::ResourceCast(PixelShaderRHI)->ShaderCodeKey;
2699   Объявляет — TArray<ANSICHAR> VSCode;
2700   Объявляет — TArray<ANSICHAR> PSCode;
2701   Объявляет — TArray<ANSICHAR> ComputeGlslCode;
2703   Объявляет — FScopeLock Lock(&GCompiledShaderCacheCS);
2704   Записывает в VSCode значение GetOpenGLCompiledShaderCache().FindRef(VSKey).GetUncompressedShader()
2705   Записывает в PSCode значение GetOpenGLCompiledShaderCache().FindRef(PSKey).GetUncompressedShader()
2708   Объявляет — FString FailLog;
2709   Объявляет — TArray<uint8> CompiledProgramBytes = FAndroidOpenGL::DispatchAndWaitForRemoteGLProgramCompile(PSOCompileType, TArrayView<uint8>((uint8*)&ProgramKey, sizeof(ProgramKey)), VSCode, PSCode, ComputeGlslCode, FailLog);
2711   Если (FailLog.IsEmpty())
2713     Объявляет — GLenum glFormat = *(GLenum*)CompiledProgramBytes.GetData();
2714     Если (UE::OpenGL::IsStoringCompressedBinaryPrograms())
2716       Объявляет — TArray<uint8> CompressedCompiledProgramResult;
2717       Вызывает UE::OpenGL::CompressProgramBinary(CompiledProgramBytes, CompressedCompiledProgramResult)
2718       Записывает в CompiledProgramBytes значение MoveTemp(CompressedCompiledProgramResult)
2721     Записывает в CompiledProgram значение FOpenGLProgramBinary(MoveTemp(CompiledProgramBytes))
2723   Иначе
2725     Вызывает UE_LOGF(LogRHI, Error, "External compile of program %ls failed: %ls ", *ProgramKey.ToString(), *FailLog)
2726     Ветка препроцессора — #if DEBUG_GL_SHADERS
2727       Если (VSCode.Num())
2729         Вызывает UE_LOGF(LogRHI, Error, "Vertex Shader:\n%ls", ANSI_TO_TCHAR(VSCode.GetData()))
2731       Если (PSCode.Num())
2733         Вызывает UE_LOGF(LogRHI, Error, "Pixel Shader:\n%ls", ANSI_TO_TCHAR(PSCode.GetData()))
2737   Ветка препроцессора — #else
2738     Вызывает checkNoEntry()
2740 Возвращает CompiledProgram
```

<a id="sym-1508509"></a>

## FOpenGLDynamicRHI::PrepareGFXBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2743 · function

```
void FOpenGLDynamicRHI::PrepareGFXBoundShaderState(const FGraphicsPipelineStateInitializer & Initializer)
```

AST · строки 2743–2801

```
2745 Объявляет — const bool bIsPreCachePSO = Initializer.bPSOPrecache || Initializer.bFromPSOFileCache;
2748 Объявляет — const bool bCanCreateExternally = CanCreateExternally(bIsPreCachePSO);
2750 Если (!bIsPreCachePSO || !FOpenGLProgramBinaryCache::IsEnabled() || !bCanCreateExternally)
2752   Объявляет — static bool bOneTime = true;
2753   Если (bOneTime && bIsPreCachePSO && FOpenGLProgramBinaryCache::IsEnabled())
2755     Вызывает UE_LOGF(LogRHI, Warning, "Ignoring precache PSO, external compiler not active.")
2756     Записывает в bOneTime значение false
2758   Завершает вызов без значения
2761 Объявляет — FRHIVertexShader* VertexShaderRHI = Initializer.BoundShaderState.GetVertexShader();
2762 Объявляет — FRHIPixelShader* PixelShaderRHI = Initializer.BoundShaderState.GetPixelShader();
2763 Объявляет — FRHIGeometryShader* GeometryShaderRHI = Initializer.BoundShaderState.GetGeometryShader();
2765 Если (!PixelShaderRHI)
2768   Записывает в PixelShaderRHI значение TShaderMapRef<FNULLPS>(GetGlobalShaderMap(GMaxRHIFeatureLevel)).GetPixelShader()
2771 Объявляет — FOpenGLProgramKey ProgramKey;
2772 Записывает в ProgramKey.ShaderHashes[CrossCompiler::SHADER_STAGE_VERTEX] значение VertexShaderRHI->GetHash()
2773 Записывает в ProgramKey.ShaderHashes[CrossCompiler::SHADER_STAGE_PIXEL] значение PixelShaderRHI->GetHash()
2774 Объявляет — bool bCreateProgram = false;
2775 Объявляет — bool bCreateBinary = false;
2777 Если (FOpenGLProgramBinaryCache::RequiresCaching(ProgramKey))
2779   Если (FOpenGLProgramBinaryCache::IsBuildingCache())
2781     Вызывает OGL_BINARYCACHE_STATS_MARKBEGINCOMPILE(ProgramKey)
2782     Объявляет — FOpenGLProgramBinary CompiledProgram = ExternalProgramCompile(ProgramKey, Initializer.GetPSOPrecacheCompileType(), VertexShaderRHI, PixelShaderRHI);
2784     Если (CompiledProgram.IsValid())
2786       Вызывает FOpenGLProgramBinaryCache::CacheProgramBinary(ProgramKey, TUniqueObj<FOpenGLProgramBinary>(MoveTemp(CompiledProgram)))
2788     Иначе
2790       Вызывает UE_LOGF(LogRHI, Warning, "Program binary generation failed (%ls), omitted from binary cache.", *ProgramKey.ToString())
2793   Иначе
2798     Вызывает UE_LOGF(LogRHI, Warning, "New PSO encountered during precompile %ls", *ProgramKey.ToString())
```

<a id="sym-1508510"></a>

## FOpenGLDynamicRHI::RHICreateBoundShaderState_Internal

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2803 · function

```
FBoundShaderStateRHIRef FOpenGLDynamicRHI::RHICreateBoundShaderState_Internal(FRHIVertexDeclaration * VertexDeclarationRHI,FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI,bool bFromPSOFileCache)
```

AST · строки 2803–2862

```
2811 Вызывает VERIFY_GL_SCOPE()
2812 Вызывает check(!bFromPSOFileCache)
2814 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLCreateBoundShaderStateTime)
2816 Объявляет — FOpenGLVertexDeclaration* VertexDeclaration = FOpenGLDynamicRHI::ResourceCast(VertexDeclarationRHI);
2817 Объявляет — FOpenGLVertexShader* VertexShader = FOpenGLDynamicRHI::ResourceCast(VertexShaderRHI);
2818 Объявляет — FOpenGLPixelShader* PixelShader = FOpenGLDynamicRHI::ResourceCast(PixelShaderRHI);
2819 Объявляет — FOpenGLGeometryShader* GeometryShader = FOpenGLDynamicRHI::ResourceCast(GeometryShaderRHI);
2821 Если (!PixelShader)
2824   Объявляет — TShaderMapRef<FNULLPS> NullPS(GetGlobalShaderMap(GMaxRHIFeatureLevel));
2825   Записывает в PixelShader значение FOpenGLDynamicRHI::ResourceCast(NullPS.GetPixelShader())
2829 Объявляет — FCachedBoundShaderStateLink* CachedBoundShaderStateLink = GetCachedBoundShaderState( VertexDeclaration, VertexShader, PixelShader, GeometryShader );
2836 Если (CachedBoundShaderStateLink)
2839   Объявляет — FOpenGLBoundShaderState* BoundShaderState = ResourceCast(CachedBoundShaderStateLink->BoundShaderState);
2841   Вызывает GetOpenGLProgramsCache().Touch(BoundShaderState->LinkedProgram)
2844   Вызывает BoundShaderState->LinkedProgram->UpdateShaders<FOpenGLLinkedProgram::FGraphicsProgram>(VertexShader, PixelShader, GeometryShader)
2846   Возвращает BoundShaderState
2848 Иначе
2851   Записывает в ContextState.Program значение -1
2852   Вызывает MarkShaderParameterCachesDirty(PendingState.ShaderParameters, false)
2853   Записывает в PendingState.LinkedProgramAndDirtyFlag значение nullptr
2855   Возвращает new FOpenGLBoundShaderState( VertexDeclaration , VertexShader , PixelShader , GeometryShader )
```

<a id="sym-1508511"></a>

## DestroyShadersAndPrograms

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2864 · function

```
void DestroyShadersAndPrograms()
```

AST · строки 2864–2881

```
2866 Вызывает VERIFY_GL_SCOPE()
2868 Вызывает GetOpenGLProgramsCache().Empty()
2870 Записывает в StaticLastReleasedProgramsIndex значение 0
2873 Объявляет — FScopeLock Lock(&GCompiledShaderCacheCS);
2874 Объявляет — FOpenGLCompiledShaderCache& ShaderCache = GetOpenGLCompiledShaderCache();
2875 Цикл — for (FOpenGLCompiledShaderCache::TIterator It(ShaderCache); It; ++It)
2877   Вызывает FOpenGL::DeleteShader(It.Value().Resource)
2879 Вызывает ShaderCache.Empty()
```

<a id="sym-1508512"></a>

## FOpenGLDynamicRHI::BindPendingShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2883 · function

```
void FOpenGLDynamicRHI::BindPendingShaderState()
```

AST · строки 2883–2961

```
2885 Вызывает SCOPE_CYCLE_COUNTER_DETAILED(STAT_OpenGLShaderBindTime)
2886 Вызывает VERIFY_GL_SCOPE()
2888 Объявляет — bool ForceUniformBindingUpdate = false;
2890 Объявляет — FOpenGLLinkedProgram* const PendingLinkedProgram = PendingState.BoundShaderState->LinkedProgram;
2891 Объявляет — const GLuint PendingProgram = PendingLinkedProgram->Program;
2892 Если (ContextState.Program != PendingProgram)
2894   Вызывает FOpenGL::BindProgramPipeline(PendingProgram)
2895   Записывает в ContextState.Program значение PendingProgram
2896   Вызывает MarkShaderParameterCachesDirty(PendingState.ShaderParameters, false)
2897   Записывает в PendingState.LinkedProgramAndDirtyFlag значение nullptr
2899   Ветка препроцессора — #if PLATFORM_ANDROID
2901     Если (ContextState.bNonCoherentFramebufferFetchEnabled)
2903       Если (PendingLinkedProgram->GetGraphicsProgram().bUsesProgrammableBlending)
2905         Вызывает FAndroidOpenGL::DisableNonCoherentFramebufferFetch()
2911 Если (PendingState.bAnyDirtyRealUniformBuffers[SF_Vertex] || PendingState.bAnyDirtyRealUniformBuffers[SF_Pixel] || PendingState.bAnyDirtyRealUniformBuffers[SF_Geometry])
2915   Объявляет — int32 NextUniformBufferIndex = OGL_FIRST_UNIFORM_BUFFER;
2917   Операция — static_assert(SF_NumGraphicsFrequencies == 5 && SF_NumFrequencies == 12, "Unexpected SF_ ordering");
2918   Операция — static_assert(SF_RayGen > SF_NumGraphicsFrequencies, "SF_NumGraphicsFrequencies be the number of frequencies supported in OpenGL");
2920   Объявляет — int32 NumUniformBuffers[SF_NumGraphicsFrequencies];
2922   Вызывает PendingState.BoundShaderState->GetNumUniformBuffers(NumUniformBuffers)
2924   Если (PendingState.bAnyDirtyRealUniformBuffers[SF_Vertex])
2926     Вызывает BindUniformBufferBase( NumUniformBuffers[SF_Vertex], PendingState.BoundUniformBuffers[SF_Vertex], PendingState.BoundUniformBuffersDynamicOffset[SF_Vertex], NextUniformBufferIndex, ForceUniformBindingUpdate)
2933   Обновляет NextUniformBufferIndex операцией += с NumUniformBuffers[SF_Vertex]
2935   Если (PendingState.bAnyDirtyRealUniformBuffers[SF_Pixel])
2937     Вызывает BindUniformBufferBase( NumUniformBuffers[SF_Pixel], PendingState.BoundUniformBuffers[SF_Pixel], PendingState.BoundUniformBuffersDynamicOffset[SF_Pixel], NextUniformBufferIndex, ForceUniformBindingUpdate)
2944   Обновляет NextUniformBufferIndex операцией += с NumUniformBuffers[SF_Pixel]
2946   Если (NumUniformBuffers[SF_Geometry] >= 0 && PendingState.bAnyDirtyRealUniformBuffers[SF_Geometry])
2948     Вызывает BindUniformBufferBase( NumUniformBuffers[SF_Geometry], PendingState.BoundUniformBuffers[SF_Geometry], PendingState.BoundUniformBuffersDynamicOffset[SF_Geometry], NextUniformBufferIndex, ForceUniformBindingUpdate)
2954     Обновляет NextUniformBufferIndex операцией += с NumUniformBuffers[SF_Geometry]
2957   Записывает в PendingState.bAnyDirtyRealUniformBuffers[SF_Vertex] значение false
2958   Записывает в PendingState.bAnyDirtyRealUniformBuffers[SF_Pixel] значение false
2959   Записывает в PendingState.bAnyDirtyRealUniformBuffers[SF_Geometry] значение false
```

<a id="sym-1508513"></a>

## FOpenGLBoundShaderState::FindOrCreateLinkedProgram

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 2963 · function

```
FOpenGLLinkedProgram * FOpenGLBoundShaderState::FindOrCreateLinkedProgram(FOpenGLVertexShader * VertexShader,FOpenGLPixelShader * PixelShader,FOpenGLGeometryShader * GeometryShader)
```

AST · строки 2963–2999

```
2965 Объявляет — FOpenGLProgramKey const ProgramKey(VertexShader, PixelShader, GeometryShader);
2968 Цикл — for (int32 CacheIndex = 0, Index = StaticLastReleasedProgramsIndex; CacheIndex < LAST_RELEASED_PROGRAMS_CACHE_COUNT; ++CacheIndex, Index = ((Index + 1) % LAST_RELEASED_PROGRAMS_CACHE_COUNT))
2970   Объявляет — FOpenGLLinkedProgram* Prog = StaticLastReleasedPrograms[Index];
2971   Если (Prog && Prog->ProgramKey == ProgramKey)
2973     Записывает в StaticLastReleasedPrograms[Index] значение nullptr
2974     Вызывает GetOpenGLProgramsCache().Touch(Prog)
2975     Вызывает Prog->UpdateShaders<FOpenGLLinkedProgram::FGraphicsProgram>(VertexShader, PixelShader, GeometryShader)
2976     Возвращает Prog
2981 Объявляет — FOpenGLLinkedProgram* CachedProgram = GetOpenGLProgramsCache().Find(ProgramKey, true);
2982 Если (!CachedProgram)
2985   Если (FOpenGLProgramBinaryCache::CheckSinglePendingGLProgramCreateRequest(ProgramKey))
2987     Записывает в CachedProgram значение GetOpenGLProgramsCache().Find(ProgramKey, true)
2991 Если (CachedProgram)
2993   Вызывает CachedProgram->UpdateShaders<FOpenGLLinkedProgram::FGraphicsProgram>(VertexShader, PixelShader, GeometryShader)
2994   Возвращает CachedProgram
2998 Возвращает new FOpenGLLinkedProgram(VertexShader, PixelShader, GeometryShader)
```

<a id="sym-1508514"></a>

## FOpenGLBoundShaderState::FOpenGLBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3001 · function

```
FOpenGLBoundShaderState::FOpenGLBoundShaderState(FOpenGLVertexDeclaration * InVertexDeclaration,FOpenGLVertexShader * InVertexShader,FOpenGLPixelShader * InPixelShader,FOpenGLGeometryShader * InGeometryShader)
```

AST · строки 3001–3024

```
3007 Инициализирует — : CacheLink (InVertexDeclaration, InVertexShader, InPixelShader, InGeometryShader, this) , LinkedProgram (FindOrCreateLinkedProgram(InVertexShader, InPixelShader, InGeometryShader)) , VertexDeclaration(InVertexDeclaration) , VertexShader (InVertexShader) , PixelShader (InPixelShader) , GeometryShader (InGeometryShader)
3014 Вызывает check(VertexDeclaration)
3016 Если (VertexDeclaration)
3018   Вызывает FMemory::Memcpy(StreamStrides, VertexDeclaration->StreamStrides, sizeof(StreamStrides))
3020 Иначе
3022   Вызывает FMemory::Memzero(StreamStrides, sizeof(StreamStrides))
```

<a id="sym-1508515"></a>

## FOpenGLBoundShaderState::~FOpenGLBoundShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3026 · function

```
FOpenGLBoundShaderState::~FOpenGLBoundShaderState()
```

AST · строки 3026–3043

```
3028 Вызывает VERIFY_GL_SCOPE()
3030 Вызывает check(LinkedProgram)
3032 Объявляет — const bool bIsEvicted = FGLProgramCache::IsUsingLRU() && GetOpenGLProgramsCache().IsEvicted(LinkedProgram->ProgramKey);
3033 Если (!bIsEvicted)
3035   Записывает в StaticLastReleasedPrograms[StaticLastReleasedProgramsIndex++] значение LinkedProgram
3036   Если (StaticLastReleasedProgramsIndex == LAST_RELEASED_PROGRAMS_CACHE_COUNT)
3038     Записывает в StaticLastReleasedProgramsIndex значение 0
3041   Вызывает FOpenGLDynamicRHI::Get().OnProgramDeletion(LinkedProgram->Program)
```

<a id="sym-1508516"></a>

## FOpenGLBoundShaderState::NeedsTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3045 · function

```
bool FOpenGLBoundShaderState::NeedsTextureStage(int32 TextureStageIndex)
```

Возвращает результат индексирования LinkedProgram->TextureStageNeeds значением TextureStageIndex. Проверка допустимости индекса внутри оператора [] зависит от типа LinkedProgram->TextureStageNeeds.

AST · строки 3045–3048

```
3047 Возвращает LinkedProgram->TextureStageNeeds[TextureStageIndex]
```

<a id="sym-1508517"></a>

## FOpenGLBoundShaderState::MaxTextureStageUsed

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3050 · function

```
int32 FOpenGLBoundShaderState::MaxTextureStageUsed()
```

AST · строки 3050–3053

```
3052 Возвращает LinkedProgram->MaxTextureStage
```

<a id="sym-1508518"></a>

## FOpenGLBoundShaderState::GetTextureNeeds

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3055 · function

```
const TBitArray<> & FOpenGLBoundShaderState::GetTextureNeeds(int32 & OutMaxTextureStageUsed)
```

Границы Ctags · строки 3055–3059

```
3057 Записывает в OutMaxTextureStageUsed значение LinkedProgram->MaxTextureStage
3058 Возвращает LinkedProgram->TextureStageNeeds
```

<a id="sym-1508519"></a>

## FOpenGLBoundShaderState::GetUAVNeeds

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3061 · function

```
const TBitArray<> & FOpenGLBoundShaderState::GetUAVNeeds(int32 & OutMaxUAVUnitUsed) const
```

Границы Ctags · строки 3061–3065

```
3063 Записывает в OutMaxUAVUnitUsed значение LinkedProgram->MaxUAVUnitUsed
3064 Возвращает LinkedProgram->UAVStageNeeds
```

<a id="sym-1508520"></a>

## FOpenGLBoundShaderState::GetNumUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3067 · function

```
void FOpenGLBoundShaderState::GetNumUniformBuffers(int32 NumUniformBuffers[SF_NumGraphicsFrequencies])
```

AST · строки 3067–3074

```
3069 Вызывает check(IsValidRef(VertexShader) && IsValidRef(PixelShader))
3071 Записывает в NumUniformBuffers[SF_Vertex] значение VertexShader->Bindings.NumUniformBuffers
3072 Записывает в NumUniformBuffers[SF_Pixel] значение PixelShader->Bindings.NumUniformBuffers
3073 Записывает в NumUniformBuffers[SF_Geometry] значение GeometryShader ? GeometryShader->Bindings.NumUniformBuffers : -1
```

<a id="sym-1508521"></a>

## FOpenGLBoundShaderState::RequiresDriverInstantiation

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3077 · function

```
bool FOpenGLBoundShaderState::RequiresDriverInstantiation()
```

AST · строки 3077–3083

```
3079 Вызывает check(LinkedProgram)
3080 Объявляет — bool const bDrawn = LinkedProgram->bDrawn;
3081 Записывает в LinkedProgram->bDrawn значение true
3082 Возвращает !bDrawn
```

<a id="sym-1508522"></a>

## FOpenGLComputeShader::NeedsTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3085 · function

```
bool FOpenGLComputeShader::NeedsTextureStage(int32 TextureStageIndex)
```

Возвращает результат индексирования LinkedProgram->TextureStageNeeds значением TextureStageIndex. Проверка допустимости индекса внутри оператора [] зависит от типа LinkedProgram->TextureStageNeeds.

AST · строки 3085–3088

```
3087 Возвращает LinkedProgram->TextureStageNeeds[TextureStageIndex]
```

<a id="sym-1508523"></a>

## FOpenGLComputeShader::MaxTextureStageUsed

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3090 · function

```
int32 FOpenGLComputeShader::MaxTextureStageUsed()
```

AST · строки 3090–3093

```
3092 Возвращает LinkedProgram->MaxTextureStage
```

<a id="sym-1508524"></a>

## FOpenGLComputeShader::GetTextureNeeds

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3095 · function

```
const TBitArray<> & FOpenGLComputeShader::GetTextureNeeds(int32 & OutMaxTextureStageUsed)
```

Границы Ctags · строки 3095–3099

```
3097 Записывает в OutMaxTextureStageUsed значение LinkedProgram->MaxTextureStage
3098 Возвращает LinkedProgram->TextureStageNeeds
```

<a id="sym-1508525"></a>

## FOpenGLComputeShader::GetUAVNeeds

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3101 · function

```
const TBitArray<> & FOpenGLComputeShader::GetUAVNeeds(int32 & OutMaxUAVUnitUsed) const
```

Границы Ctags · строки 3101–3105

```
3103 Записывает в OutMaxUAVUnitUsed значение LinkedProgram->MaxUAVUnitUsed
3104 Возвращает LinkedProgram->UAVStageNeeds
```

<a id="sym-1508526"></a>

## FOpenGLComputeShader::NeedsUAVStage

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3107 · function

```
bool FOpenGLComputeShader::NeedsUAVStage(int32 UAVStageIndex) const
```

Возвращает результат индексирования LinkedProgram->UAVStageNeeds значением UAVStageIndex. Проверка допустимости индекса внутри оператора [] зависит от типа LinkedProgram->UAVStageNeeds.

AST · строки 3107–3110

```
3109 Возвращает LinkedProgram->UAVStageNeeds[UAVStageIndex]
```

<a id="sym-1508527"></a>

## FOpenGLDynamicRHI::BindPendingComputeShaderState

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3112 · function

```
void FOpenGLDynamicRHI::BindPendingComputeShaderState(FOpenGLComputeShader * ComputeShader)
```

AST · строки 3112–3141

```
3114 Вызывает VERIFY_GL_SCOPE()
3115 Объявляет — bool ForceUniformBindingUpdate = false;
3117 Вызывает GetOpenGLProgramsCache().Touch(ComputeShader->LinkedProgram)
3118 Вызывает ComputeShader->LinkedProgram->UpdateShaders<FOpenGLLinkedProgram::FComputeProgram>(ComputeShader)
3120 Объявляет — GLuint PendingProgram = ComputeShader->LinkedProgram->Program;
3121 Если (ContextState.Program != PendingProgram)
3123   Вызывает FOpenGL::BindProgramPipeline(PendingProgram)
3124   Записывает в ContextState.Program значение PendingProgram
3125   Вызывает MarkShaderParameterCachesDirty(PendingState.ShaderParameters, true)
3126   Записывает в PendingState.LinkedProgramAndDirtyFlag значение nullptr
3127   Записывает в ForceUniformBindingUpdate значение true
3130 Если (PendingState.bAnyDirtyRealUniformBuffers[SF_Compute])
3132   Вызывает BindUniformBufferBase( ComputeShader->Bindings.NumUniformBuffers, PendingState.BoundUniformBuffers[SF_Compute], PendingState.BoundUniformBuffersDynamicOffset[SF_Compute], OGL_FIRST_UNIFORM_BUFFER, ForceUniformBindingUpdate)
3139   Записывает в PendingState.bAnyDirtyRealUniformBuffers[SF_Compute] значение 0
```

<a id="sym-1508528"></a>

## FOpenGLShaderParameterCache::FOpenGLShaderParameterCache

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3144 · function

```
FOpenGLShaderParameterCache::FOpenGLShaderParameterCache()
```

AST · строки 3144–3152

```
3145 Инициализирует — : GlobalUniformArraySize(-1)
3147 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
3149   Записывает в PackedGlobalUniformDirty[ArrayIndex].StartVector значение 0
3150   Записывает в PackedGlobalUniformDirty[ArrayIndex].NumVectors значение 0
```

<a id="sym-1508529"></a>

## FOpenGLShaderParameterCache::InitializeResources

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3154 · function

```
void FOpenGLShaderParameterCache::InitializeResources(int32 UniformArraySize)
```

AST · строки 3154–3178

```
3156 Вызывает check(GlobalUniformArraySize == -1)
3159 Записывает в UniformArraySize значение Align(UniformArraySize,SizeOfFloat4)
3161 Записывает в PackedGlobalUniforms[0] значение (uint8*)FMemory::Malloc(UniformArraySize * CrossCompiler::PACKED_TYPEINDEX_MAX)
3162 Записывает в PackedUniformsScratch[0] значение (uint8*)FMemory::Malloc(UniformArraySize * CrossCompiler::PACKED_TYPEINDEX_MAX)
3164 Вызывает FMemory::Memzero(PackedGlobalUniforms[0], UniformArraySize * CrossCompiler::PACKED_TYPEINDEX_MAX)
3165 Вызывает FMemory::Memzero(PackedUniformsScratch[0], UniformArraySize * CrossCompiler::PACKED_TYPEINDEX_MAX)
3166 Цикл — for (int32 ArrayIndex = 1; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
3168   Записывает в PackedGlobalUniforms[ArrayIndex] значение PackedGlobalUniforms[ArrayIndex - 1] + UniformArraySize
3169   Записывает в PackedUniformsScratch[ArrayIndex] значение PackedUniformsScratch[ArrayIndex - 1] + UniformArraySize
3171 Записывает в GlobalUniformArraySize значение UniformArraySize
3173 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
3175   Записывает в PackedGlobalUniformDirty[ArrayIndex].StartVector значение 0
3176   Записывает в PackedGlobalUniformDirty[ArrayIndex].NumVectors значение UniformArraySize / SizeOfFloat4
```

<a id="sym-1508530"></a>

## FOpenGLShaderParameterCache::~FOpenGLShaderParameterCache

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3181 · function

```
FOpenGLShaderParameterCache::~FOpenGLShaderParameterCache()
```

AST · строки 3181–3193

```
3183 Если (GlobalUniformArraySize > 0)
3185   Вызывает FMemory::Free(PackedUniformsScratch[0])
3186   Вызывает FMemory::Free(PackedGlobalUniforms[0])
3189 Вызывает FMemory::Memzero(PackedUniformsScratch)
3190 Вызывает FMemory::Memzero(PackedGlobalUniforms)
3192 Записывает в GlobalUniformArraySize значение -1
```

<a id="sym-1508531"></a>

## FOpenGLShaderParameterCache::MarkAllDirty

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3198 · function

```
void FOpenGLShaderParameterCache::MarkAllDirty()
```

AST · строки 3198–3205

```
3200 Цикл — for (int32 ArrayIndex = 0; ArrayIndex < CrossCompiler::PACKED_TYPEINDEX_MAX; ++ArrayIndex)
3202   Записывает в PackedGlobalUniformDirty[ArrayIndex].StartVector значение 0
3203   Записывает в PackedGlobalUniformDirty[ArrayIndex].NumVectors значение GlobalUniformArraySize / SizeOfFloat4
```

<a id="sym-1508532"></a>

## FOpenGLShaderParameterCache::Set

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3210 · function

```
void FOpenGLShaderParameterCache::Set(uint32 BufferIndexName,uint32 ByteOffset,uint32 NumBytes,const void * NewValues)
```

AST · строки 3210–3218

```
3212 Объявляет — uint32 BufferIndex = CrossCompiler::PackedTypeNameToTypeIndex(BufferIndexName);
3213 Вызывает check(GlobalUniformArraySize != -1)
3214 Вызывает check(BufferIndex < CrossCompiler::PACKED_TYPEINDEX_MAX)
3215 Вызывает check(ByteOffset + NumBytes <= (uint32)GlobalUniformArraySize)
3216 Вызывает PackedGlobalUniformDirty[BufferIndex].MarkDirtyRange(ByteOffset / SizeOfFloat4, (NumBytes + SizeOfFloat4 - 1) / SizeOfFloat4)
3217 Вызывает FMemory::Memcpy(PackedGlobalUniforms[BufferIndex] + ByteOffset, NewValues, NumBytes)
```

<a id="sym-1508533"></a>

## FOpenGLShaderParameterCache::CommitPackedGlobals

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3226 · function

```
void FOpenGLShaderParameterCache::CommitPackedGlobals(const FOpenGLLinkedProgram * LinkedProgram,CrossCompiler::EShaderStage Stage)
```

AST · строки 3226–3287

```
3228 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLUniformCommitTime)
3229 Вызывает VERIFY_GL_SCOPE()
3230 Объявляет — const uint32 BytesPerRegister = 16;
3245 Объявляет — FOpenGLLinkedProgram::FShaderStage const& ShaderStage = LinkedProgram->GetStage(Stage);
3247 Цикл — for (int32 PackedUniform = 0; PackedUniform < ShaderStage.PackedUniformInfos.Num(); ++PackedUniform)
3249   Объявляет — auto const& UniformInfo = ShaderStage.PackedUniformInfos[PackedUniform];
3250   Объявляет — GLint Location = UniformInfo.Location;
3252   Если (Location >= 0 && // Probably this uniform array was optimized away in a linked program PackedGlobalUniformDirty[UniformInfo.Index].NumVectors > 0)
3255     Вызывает check(UniformInfo.Index < CrossCompiler::PACKED_TYPEINDEX_MAX)
3257     Объявляет — const uint32 NumVectors = ShaderStage.Bindings.PackedGlobalArrays[PackedUniform].Size / BytesPerRegister;
3258     Объявляет — const uint32 StartVector = PackedGlobalUniformDirty[UniformInfo.Index].StartVector;
3260     Объявляет — int32 NumDirtyVectors = FMath::Min(PackedGlobalUniformDirty[UniformInfo.Index].NumVectors, NumVectors - StartVector);
3261     Вызывает check(NumDirtyVectors)
3263     Объявляет — const void* UniformData = (uint8*)PackedGlobalUniforms[UniformInfo.Index] + StartVector * sizeof(float) * 4;
3264     Обновляет Location операцией += с StartVector
3266     Выбор ветви — switch (UniformInfo.Index)
3268       Ветка CrossCompiler::PACKED_TYPEINDEX_HIGHP
3269       Ветка CrossCompiler::PACKED_TYPEINDEX_MEDIUMP
3270       Ветка CrossCompiler::PACKED_TYPEINDEX_LOWP
3271         Вызывает FOpenGL::ProgramUniform4fv(LinkedProgram->Program, Location, NumDirtyVectors, static_cast<const GLfloat*>(UniformData))
3272         Выходит из ближайшего цикла или switch — break;
3274       Ветка CrossCompiler::PACKED_TYPEINDEX_INT
3275         Вызывает FOpenGL::ProgramUniform4iv(LinkedProgram->Program, Location, NumDirtyVectors, static_cast<const GLint*>(UniformData))
3276         Выходит из ближайшего цикла или switch — break;
3278       Ветка CrossCompiler::PACKED_TYPEINDEX_UINT
3279         Вызывает FOpenGL::ProgramUniform4uiv(LinkedProgram->Program, Location, NumDirtyVectors, static_cast<const GLuint*>(UniformData))
3280         Выходит из ближайшего цикла или switch — break;
3283     Записывает в PackedGlobalUniformDirty[UniformInfo.Index].StartVector значение 0
3284     Записывает в PackedGlobalUniformDirty[UniformInfo.Index].NumVectors значение 0
```

<a id="sym-1508534"></a>

## FOpenGLShaderParameterCache::CommitPackedUniformBuffers

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3289 · function

```
void FOpenGLShaderParameterCache::CommitPackedUniformBuffers(FOpenGLLinkedProgram * LinkedProgram,CrossCompiler::EShaderStage Stage,FRHIUniformBuffer ** RHIUniformBuffers,const TArray<CrossCompiler::FUniformBufferCopyInfo> & UniformBuffersCopyInfo)
```

AST с фрагментами · строки 3289–3412

```
3291 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLConstantBufferUpdateTime)
3292 Вызывает VERIFY_GL_SCOPE()
3296 Объявляет — const FOpenGLShaderBindings& Bindings = LinkedProgram->GetStage(Stage).Bindings;
3297 Вызывает check(Bindings.NumUniformBuffers <= FOpenGLRHIState::MAX_UNIFORM_BUFFERS_PER_SHADER_STAGE)
3299 Если (Bindings.bFlattenUB)
3301   Объявляет — int32 LastInfoIndex = 0;
3302   Цикл — for (int32 BufferIndex = 0; BufferIndex < Bindings.NumUniformBuffers; ++BufferIndex)
3304     Объявляет — const FOpenGLUniformBuffer* UniformBuffer = (FOpenGLUniformBuffer*)RHIUniformBuffers[BufferIndex];
3305     Вызывает check(UniformBuffer)
3307     Если (!UniformBuffer->bIsEmulatedUniformBuffer)
3309       Переходит к следующей итерации — continue;
3312     Объявляет — const uint32* RESTRICT SourceData = UniformBuffer->EmulatedBufferData->Data.GetData();
3313     Цикл — for (int32 InfoIndex = LastInfoIndex; InfoIndex < UniformBuffersCopyInfo.Num(); ++InfoIndex)
3315       Объявляет — const CrossCompiler::FUniformBufferCopyInfo& Info = UniformBuffersCopyInfo[InfoIndex];
3316       Если (Info.SourceUBIndex == BufferIndex)
3318         Вызывает check((Info.DestOffsetInFloats + Info.SizeInFloats) * sizeof(float) <= (uint32)GlobalUniformArraySize)
3319         Объявляет — float* RESTRICT ScratchMem = (float*)PackedGlobalUniforms[Info.DestUBTypeIndex];
3320         Обновляет ScratchMem операцией += с Info.DestOffsetInFloats
3321         Вызывает FMemory::Memcpy(ScratchMem, SourceData + Info.SourceOffsetInFloats, Info.SizeInFloats * sizeof(float))
3322         Вызывает PackedGlobalUniformDirty[Info.DestUBTypeIndex].MarkDirtyRange(Info.DestOffsetInFloats / NumFloatsInFloat4, (Info.SizeInFloats + NumFloatsInFloat4 - 1) / NumFloatsInFloat4)
3324       Иначе
3326         Записывает в LastInfoIndex значение InfoIndex
3327         Выходит из ближайшего цикла или switch — break;
3332 Иначе
3334   Объявляет — FOpenGLLinkedProgram::FShaderStage const& ShaderStage = LinkedProgram->GetStage(Stage);
3335   Объявляет — auto& EmulatedUniformBufferSet = ShaderStage.LastEmulatedUniformBufferSet;
3337   Объявляет — int32 LastCopyInfoIndex = 0;
3338   Цикл — for (int32 BufferIndex = 0; BufferIndex < Bindings.NumUniformBuffers; ++BufferIndex)
3340     Объявляет — const FOpenGLUniformBuffer* UniformBuffer = (FOpenGLUniformBuffer*)RHIUniformBuffers[BufferIndex];
3342     Если (UniformBuffer && !UniformBuffer->bIsEmulatedUniformBuffer)
3344       Переходит к следующей итерации — continue;
3348     Ветка препроцессора — #if !UE_BUILD_SHIPPING
3349       Вызывает UE_CLOGF(UniformBuffer == nullptr && EmulatedUniformBufferSet.IsValidIndex(BufferIndex), LogRHI, Fatal, "CommitPackedUniformBuffers null UB stage %d, idx %d (%d), %ls", Stage, BufferIndex, EmulatedUniformBufferSet.Num(), *LinkedProgram->ProgramKey.ToString())
3351     Если (UniformBuffer && EmulatedUniformBufferSet.IsValidIndex(BufferIndex) && EmulatedUniformBufferSet[BufferIndex] != UniformBuffer->UniqueID)
3353       Записывает в EmulatedUniformBufferSet[BufferIndex] значение UniformBuffer->UniqueID
3356       Цикл — for (int32 InfoIndex = LastCopyInfoIndex; InfoIndex < UniformBuffersCopyInfo.Num(); ++InfoIndex)
3358         Объявляет — const CrossCompiler::FUniformBufferCopyInfo& Info = UniformBuffersCopyInfo[InfoIndex];
3359         Если (Info.SourceUBIndex == BufferIndex)
3361           Объявляет — const uint32* RESTRICT SourceData = UniformBuffer->EmulatedBufferData->Data.GetData();
3362           Обновляет SourceData операцией += с Info.SourceOffsetInFloats
3363           Объявляет — float* RESTRICT ScratchMem = (float*)PackedUniformsScratch[Info.DestUBTypeIndex];
3364           Обновляет ScratchMem операцией += с Info.DestOffsetInFloats
3365           Вызывает FMemory::Memcpy(ScratchMem, SourceData, Info.SizeInFloats * sizeof(float))
3367         Иначе
3367           Если (Info.SourceUBIndex > BufferIndex)
3370             Записывает в LastCopyInfoIndex значение InfoIndex
3371             Выходит из ближайшего цикла или switch — break;
3378       Объявляет — const auto& UniformBufferUploadInfoList = ShaderStage.PackedUniformBufferInfos[BufferIndex];
3379       Цикл — for (int32 InfoIndex = 0; InfoIndex < UniformBufferUploadInfoList.Num(); ++InfoIndex)
3381         Объявляет — auto& UBInfo = Bindings.PackedUniformBuffers[BufferIndex];
3382         Объявляет — const auto& UniformInfo = UniformBufferUploadInfoList[InfoIndex];
3383         Если (UniformInfo.Location < 0)
3386           Переходит к следующей итерации — continue;
3389         Объявляет — const void* RESTRICT UniformData = PackedUniformsScratch[UniformInfo.Index];
3390         Объявляет — int32 NumVectors = UBInfo[InfoIndex].Size / SizeOfFloat4;
3391         Вызывает check(UniformInfo.ArrayType == UBInfo[InfoIndex].TypeName)
3392         Выбор ветви — switch (UniformInfo.Index)
3394           Ветка CrossCompiler::PACKED_TYPEINDEX_HIGHP
3395           Ветка CrossCompiler::PACKED_TYPEINDEX_MEDIUMP
3396           Ветка CrossCompiler::PACKED_TYPEINDEX_LOWP
3397             Вызывает FOpenGL::ProgramUniform4fv(LinkedProgram->Program, UniformInfo.Location, NumVectors, (GLfloat*)UniformData)
3398             Выходит из ближайшего цикла или switch — break;
3400           Ветка CrossCompiler::PACKED_TYPEINDEX_INT
3401             Вызывает FOpenGL::ProgramUniform4iv(LinkedProgram->Program, UniformInfo.Location, NumVectors, (GLint*)UniformData)
3402             Выходит из ближайшего цикла или switch — break;
3404           Ветка CrossCompiler::PACKED_TYPEINDEX_UINT
3405             Вызывает FOpenGL::ProgramUniform4uiv(LinkedProgram->Program, UniformInfo.Location, NumVectors, (GLuint*)UniformData)
3406             Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1508535"></a>

## UE::OpenGL::OnGLProgramLoadedFromBinaryCache

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3420 · function

```
void UE::OpenGL::OnGLProgramLoadedFromBinaryCache(const FOpenGLProgramKey & ProgramKey,TUniqueObj<FOpenGLProgramBinary> && ProgramBinaryData)
```

AST · строки 3420–3467

```
3422 Вызывает OGL_BINARYCACHE_STATS_MARKCOMPILED(ProgramKey)
3424 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLOnGLProgramLoadedFromBinaryCache)
3427 Объявляет — FOpenGLLinkedProgram* FoundProgram = GetOpenGLProgramsCache().Find(ProgramKey, false);
3428 Объявляет — const bool bProgramExists = FoundProgram != nullptr;
3429 Если (FGLProgramCache::IsUsingLRU())
3431   Объявляет — const bool bIsEvicted = bProgramExists && GetOpenGLProgramsCache().IsEvicted(ProgramKey);
3433   Если (!bProgramExists || bIsEvicted)
3435     Вызывает check(!bProgramExists || FoundProgram->LRUInfo.CachedProgramBinary->GetDataView().IsEmpty())
3441     Вызывает GetOpenGLProgramsCache().AddOrReplaceEvicted(ProgramKey, MoveTemp(ProgramBinaryData))
3443   Иначе
3447     Записывает в FoundProgram->LRUInfo.CachedProgramBinary значение MoveTemp(ProgramBinaryData)
3450 Иначе
3452   Если (!bProgramExists)
3454     Объявляет — GLuint GLProgramId = 0;
3455     Объявляет — bool bSuccess = UE::OpenGL::CreateGLProgramFromBinary(GLProgramId, ProgramBinaryData->GetDataView());
3456     Если (!bSuccess)
3458       Вызывает UE_LOGF(LogRHI, Log, "[%ls, %d, %d]", *ProgramKey.ToString(), GLProgramId, ProgramBinaryData->GetDataView().Num())
3459       Вызывает RHIGetPanicDelegate().ExecuteIfBound(FName("FailedBinaryProgramCreateLoadRequest"))
3460       Вызывает UE_LOGF(LogRHI, Fatal, "CompleteLoadedGLProgramRequest_internal : Failed to create GL program from binary data! [%ls]", *ProgramKey.ToString())
3463     Объявляет — FOpenGLLinkedProgram* NewLinkedProgram = new FOpenGLLinkedProgram(ProgramKey, GLProgramId);
3464     Вызывает GetOpenGLProgramsCache().Add(ProgramKey, NewLinkedProgram)
```

<a id="sym-1508536"></a>

## TickProgramLRU

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3471 · function

```
void TickProgramLRU()
```

AST · строки 3471–3492

```
3473 Если (FGLProgramCache::IsUsingLRU() && GUntouchedProgramEvictTimeSeconds > 0)
3476   Объявляет — int FramePace = FPlatformRHIFramePacer::GetFramePace();
3477   Объявляет — int MaxProgramsToEvictPerFrame = 10;
3478   Объявляет — int32 CurrentResidentCount = GetOpenGLProgramsCache().GetLRUSize();
3479   Записывает в MaxProgramsToEvictPerFrame значение FMath::Min(FMath::Max(0, CurrentResidentCount - GProgramLRUResidentCountBeforeEviction), MaxProgramsToEvictPerFrame)
3480   Если (MaxProgramsToEvictPerFrame > 0)
3482     Вызывает GetOpenGLProgramsCache().EvictLeastRecentByPredicate( [FramePace, &MaxProgramsToEvictPerFrame](FOpenGLLinkedProgram* LeastRecentProgram) { MaxProgramsToEvictPerFrame--; uint32 LastFrameAllowed = GFrameNumber - FMath::Min(GFrameNumber, (uint32)(FramePace * GUntouchedProgramEvictTimeSeconds)); return MaxProgramsToEvictPerFrame >= 0 && LeastRecentProgram->LRUInfo.LastTouchedFrame < LastFrameAllowed; } )
```

<a id="sym-1508537"></a>

## TickProgramLRU::__anon311314420202

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3484 · function

```
TickProgramLRU::__anon311314420202(FOpenGLLinkedProgram* LeastRecentProgram)
```

Лямбда AST · строки 3484–3488

```
3483 Захват лямбды — [FramePace, &MaxProgramsToEvictPerFrame]
3485 Операция — MaxProgramsToEvictPerFrame--
3486 Объявляет — uint32 LastFrameAllowed = GFrameNumber - FMath::Min(GFrameNumber, (uint32)(FramePace * GUntouchedProgramEvictTimeSeconds));
3487 Возвращает MaxProgramsToEvictPerFrame >= 0 && LeastRecentProgram->LRUInfo.LastTouchedFrame < LastFrameAllowed
```

<a id="sym-1508538"></a>

## FOpenGLDynamicRHI::EndFrameTick

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.cpp, строка 3494 · function

```
void FOpenGLDynamicRHI::EndFrameTick()
```

AST · строки 3494–3500

```
3496 Вызывает TickProgramLRU()
3497 Вызывает FOpenGLProgramBinaryCache::TickBinaryCache()
3498 Вызывает FTextureEvictionLRU::Get().TickEviction()
3499 Вызывает OGL_BINARYCACHE_STATS_LOG()
```

<a id="sym-1508539"></a>

## GetCurrentOpenGLShaderDeviceCapabilities

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.h, строка 40 · prototype

```
void GetCurrentOpenGLShaderDeviceCapabilities(FOpenGLShaderDeviceCapabilities & Capabilities)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508418)

Комментарий исходника

```
Gets the GL device capabilities for the current device.

@param Capabilities [out] The current platform's capabilities on device for shader compiling
```

<a id="sym-1508540"></a>

## GLSLToDeviceCompatibleGLSL

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.h, строка 54 · prototype

```
void GLSLToDeviceCompatibleGLSL(FAnsiCharArray & GlslCodeOriginal,const FString & ShaderName,GLenum TypeEnum,const FOpenGLShaderDeviceCapabilities & Capabilities,FAnsiCharArray & GlslCode)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508419)

Комментарий исходника

```
Processes the GLSL output of the shader cross compiler to get GLSL that can be compiled on a
platform with the specified capabilities. Works around inconsistencies between OpenGL
implementations, including lack of support for certain extensions and drivers with
non-conformant behavior.

@param GlslCodeOriginal - [in,out] GLSL output from shader cross compiler to be modified.  Process is destructive; pass in a copy if still need original!
@param ShaderName - [in] Shader name
@param TypeEnum - [in] Type of shader (GL_[VERTEX, FRAGMENT, GEOMETRY, TESS_CONTROL, TESS_EVALUATION]_SHADER)
@param Capabilities - [in] GL Device capabilities
@param GlslCode - [out] Compilable GLSL
```

<a id="sym-1508541"></a>

## PE_AppendCString

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.h, строка 58 · prototype

```
void PE_AppendCString(TArray<ANSICHAR> & Dest,const ANSICHAR * Source)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508411)

Комментарий исходника

```
make some anon ns functions available to platform extensions
```

<a id="sym-1508542"></a>

## PE_ReplaceCString

Source/Runtime/OpenGLDrv/Private/OpenGLShaders.h, строка 59 · prototype

```
void PE_ReplaceCString(TArray<ANSICHAR> & Dest,const ANSICHAR * Source,const ANSICHAR * Replacement)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508412)

<a id="sym-1508543"></a>

## EmptyGLSamplerStateCache

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 23 · function

```
void EmptyGLSamplerStateCache()
```

AST · строки 23–33

```
25 Цикл — for (auto Iter = GSamplerStateCache.CreateIterator(); Iter; ++Iter )
27   Объявляет — auto* State = Iter.Value();
29   Вызывает State->Release()
32 Вызывает GSamplerStateCache.Empty()
```

<a id="sym-1508544"></a>

## TranslateAddressMode

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 35 · function

```
GLenum TranslateAddressMode(ESamplerAddressMode AddressMode)
```

AST · строки 35–44

```
37 Выбор ветви — switch(AddressMode)
39   Ветка AM_Clamp
39     Возвращает GL_CLAMP_TO_EDGE
40   Ветка AM_Mirror
40     Возвращает GL_MIRRORED_REPEAT
41   Ветка AM_Border
41     Возвращает UGL_CLAMP_TO_BORDER
42   Ветка default
42     Возвращает GL_REPEAT
43 Операция — ;
```

<a id="sym-1508545"></a>

## TranslateCullMode

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 46 · function

```
GLenum TranslateCullMode(ERasterizerCullMode CullMode)
```

AST · строки 46–54

```
48 Выбор ветви — switch(CullMode)
50   Ветка CM_CW
50     Возвращает FOpenGL::SupportsClipControl() ? GL_BACK : GL_FRONT
51   Ветка CM_CCW
51     Возвращает FOpenGL::SupportsClipControl() ? GL_FRONT : GL_BACK
52   Ветка default
52     Возвращает GL_NONE
53 Операция — ;
```

<a id="sym-1508546"></a>

## TranslateFillMode

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 56 · function

```
GLenum TranslateFillMode(ERasterizerFillMode FillMode)
```

AST · строки 56–68

```
58 Если ( FOpenGL::SupportsPolygonMode() )
60   Выбор ветви — switch(FillMode)
62     Ветка FM_Point
62       Возвращает GL_POINT
63     Ветка FM_Wireframe
63       Возвращает GL_LINE
64     Ветка default
64       Выходит из ближайшего цикла или switch — break;
65   Операция — ;
67 Возвращает GL_FILL
```

<a id="sym-1508547"></a>

## TranslateCullMode

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 70 · function

```
ERasterizerCullMode TranslateCullMode(GLenum CullMode)
```

AST · строки 70–90

```
72 Если (FOpenGL::SupportsClipControl())
74   Выбор ветви — switch(CullMode)
76     Ветка GL_BACK
76       Возвращает CM_CW
77     Ветка GL_FRONT
77       Возвращает CM_CCW
78     Ветка default
78       Возвращает CM_None
81 Иначе
83   Выбор ветви — switch(CullMode)
85     Ветка GL_FRONT
85       Возвращает CM_CW
86     Ветка GL_BACK
86       Возвращает CM_CCW
87     Ветка default
87       Возвращает CM_None
```

<a id="sym-1508548"></a>

## TranslateFillMode

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 92 · function

```
ERasterizerFillMode TranslateFillMode(GLenum FillMode)
```

AST · строки 92–100

```
94 Выбор ветви — switch(FillMode)
96   Ветка GL_POINT
96     Возвращает FM_Point
97   Ветка GL_LINE
97     Возвращает FM_Wireframe
98   Ветка default
98     Возвращает FM_Solid
```

<a id="sym-1508549"></a>

## TranslateCompareFunction

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 102 · function

```
GLenum TranslateCompareFunction(ECompareFunction CompareFunction)
```

AST · строки 102–115

```
104 Выбор ветви — switch(CompareFunction)
106   Ветка CF_Less
106     Возвращает GL_LESS
107   Ветка CF_LessEqual
107     Возвращает GL_LEQUAL
108   Ветка CF_Greater
108     Возвращает GL_GREATER
109   Ветка CF_GreaterEqual
109     Возвращает GL_GEQUAL
110   Ветка CF_Equal
110     Возвращает GL_EQUAL
111   Ветка CF_NotEqual
111     Возвращает GL_NOTEQUAL
112   Ветка CF_Never
112     Возвращает GL_NEVER
113   Ветка default
113     Возвращает GL_ALWAYS
114 Операция — ;
```

<a id="sym-1508550"></a>

## TranslateStencilOp

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 117 · function

```
GLenum TranslateStencilOp(EStencilOp StencilOp)
```

AST · строки 117–130

```
119 Выбор ветви — switch(StencilOp)
121   Ветка SO_Zero
121     Возвращает GL_ZERO
122   Ветка SO_Replace
122     Возвращает GL_REPLACE
123   Ветка SO_SaturatedIncrement
123     Возвращает GL_INCR
124   Ветка SO_SaturatedDecrement
124     Возвращает GL_DECR
125   Ветка SO_Invert
125     Возвращает GL_INVERT
126   Ветка SO_Increment
126     Возвращает GL_INCR_WRAP
127   Ветка SO_Decrement
127     Возвращает GL_DECR_WRAP
128   Ветка default
128     Возвращает GL_KEEP
129 Операция — ;
```

<a id="sym-1508551"></a>

## TranslateCompareFunction

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 132 · function

```
ECompareFunction TranslateCompareFunction(GLenum CompareFunction)
```

AST · строки 132–145

```
134 Выбор ветви — switch(CompareFunction)
136   Ветка GL_LESS
136     Возвращает CF_Less
137   Ветка GL_LEQUAL
137     Возвращает CF_LessEqual
138   Ветка GL_GREATER
138     Возвращает CF_Greater
139   Ветка GL_GEQUAL
139     Возвращает CF_GreaterEqual
140   Ветка GL_EQUAL
140     Возвращает CF_Equal
141   Ветка GL_NOTEQUAL
141     Возвращает CF_NotEqual
142   Ветка GL_NEVER
142     Возвращает CF_Never
143   Ветка default
143     Возвращает CF_Always
144 Операция — ;
```

<a id="sym-1508552"></a>

## TranslateStencilOp

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 147 · function

```
EStencilOp TranslateStencilOp(GLenum StencilOp)
```

AST · строки 147–160

```
149 Выбор ветви — switch(StencilOp)
151   Ветка GL_ZERO
151     Возвращает SO_Zero
152   Ветка GL_REPLACE
152     Возвращает SO_Replace
153   Ветка GL_INCR
153     Возвращает SO_SaturatedIncrement
154   Ветка GL_DECR
154     Возвращает SO_SaturatedDecrement
155   Ветка GL_INVERT
155     Возвращает SO_Invert
156   Ветка GL_INCR_WRAP
156     Возвращает SO_Increment
157   Ветка GL_DECR_WRAP
157     Возвращает SO_Decrement
158   Ветка default
158     Возвращает SO_Keep
159 Операция — ;
```

<a id="sym-1508553"></a>

## TranslateBlendOp

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 162 · function

```
GLenum TranslateBlendOp(EBlendOperation BlendOp)
```

AST · строки 162–172

```
164 Выбор ветви — switch(BlendOp)
166   Ветка BO_Subtract
166     Возвращает GL_FUNC_SUBTRACT
167   Ветка BO_Min
167     Возвращает GL_MIN
168   Ветка BO_Max
168     Возвращает GL_MAX
169   Ветка BO_ReverseSubtract
169     Возвращает GL_FUNC_REVERSE_SUBTRACT
170   Ветка default
170     Возвращает GL_FUNC_ADD
171 Операция — ;
```

<a id="sym-1508554"></a>

## TranslateBlendFactor

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 174 · function

```
GLenum TranslateBlendFactor(EBlendFactor BlendFactor)
```

AST · строки 174–191

```
176 Выбор ветви — switch(BlendFactor)
178   Ветка BF_One
178     Возвращает GL_ONE
179   Ветка BF_SourceColor
179     Возвращает GL_SRC_COLOR
180   Ветка BF_InverseSourceColor
180     Возвращает GL_ONE_MINUS_SRC_COLOR
181   Ветка BF_SourceAlpha
181     Возвращает GL_SRC_ALPHA
182   Ветка BF_InverseSourceAlpha
182     Возвращает GL_ONE_MINUS_SRC_ALPHA
183   Ветка BF_DestAlpha
183     Возвращает GL_DST_ALPHA
184   Ветка BF_InverseDestAlpha
184     Возвращает GL_ONE_MINUS_DST_ALPHA
185   Ветка BF_DestColor
185     Возвращает GL_DST_COLOR
186   Ветка BF_InverseDestColor
186     Возвращает GL_ONE_MINUS_DST_COLOR
187   Ветка BF_ConstantBlendFactor
187     Возвращает GL_CONSTANT_COLOR
188   Ветка BF_InverseConstantBlendFactor
188     Возвращает GL_ONE_MINUS_CONSTANT_COLOR
189   Ветка default
189     Возвращает GL_ZERO
190 Операция — ;
```

<a id="sym-1508555"></a>

## TranslateBlendOp

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 193 · function

```
EBlendOperation TranslateBlendOp(GLenum BlendOp)
```

AST · строки 193–203

```
195 Выбор ветви — switch(BlendOp)
197   Ветка GL_FUNC_SUBTRACT
197     Возвращает BO_Subtract
198   Ветка GL_MIN
198     Возвращает BO_Min
199   Ветка GL_MAX
199     Возвращает BO_Max
200   Ветка GL_FUNC_REVERSE_SUBTRACT
200     Возвращает BO_ReverseSubtract
201   Ветка default
201     Возвращает BO_Add
202 Операция — ;
```

<a id="sym-1508556"></a>

## TranslateBlendFactor

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 205 · function

```
EBlendFactor TranslateBlendFactor(GLenum BlendFactor)
```

AST · строки 205–222

```
207 Выбор ветви — switch(BlendFactor)
209   Ветка GL_ONE
209     Возвращает BF_One
210   Ветка GL_SRC_COLOR
210     Возвращает BF_SourceColor
211   Ветка GL_ONE_MINUS_SRC_COLOR
211     Возвращает BF_InverseSourceColor
212   Ветка GL_SRC_ALPHA
212     Возвращает BF_SourceAlpha
213   Ветка GL_ONE_MINUS_SRC_ALPHA
213     Возвращает BF_InverseSourceAlpha
214   Ветка GL_DST_ALPHA
214     Возвращает BF_DestAlpha
215   Ветка GL_ONE_MINUS_DST_ALPHA
215     Возвращает BF_InverseDestAlpha
216   Ветка GL_DST_COLOR
216     Возвращает BF_DestColor
217   Ветка GL_ONE_MINUS_DST_COLOR
217     Возвращает BF_InverseDestColor
218   Ветка GL_CONSTANT_COLOR
218     Возвращает BF_ConstantBlendFactor
219   Ветка GL_ONE_MINUS_CONSTANT_COLOR
219     Возвращает BF_InverseConstantBlendFactor
220   Ветка default
220     Возвращает BF_Zero
221 Операция — ;
```

<a id="sym-1508557"></a>

## FOpenGLSamplerState::~FOpenGLSamplerState

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 224 · function

```
FOpenGLSamplerState::~FOpenGLSamplerState()
```

AST · строки 224–228

```
226 Вызывает VERIFY_GL_SCOPE()
227 Вызывает FOpenGL::DeleteSamplers(1,&Resource)
```

<a id="sym-1508558"></a>

## FOpenGLDynamicRHI::RHICreateSamplerState

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 230 · function

```
FSamplerStateRHIRef FOpenGLDynamicRHI::RHICreateSamplerState(const FSamplerStateInitializerRHI & Initializer)
```

AST · строки 230–337

```
233 Объявляет — FOpenGLSamplerState** Found = GSamplerStateCache.Find(Initializer);
234 Если (Found)
236   Возвращает *Found
239 Объявляет — FOpenGLSamplerState* SamplerState = new FOpenGLSamplerState;
241 Записывает в SamplerState->Data.WrapS значение TranslateAddressMode( Initializer.AddressU )
242 Записывает в SamplerState->Data.WrapT значение TranslateAddressMode( Initializer.AddressV )
243 Записывает в SamplerState->Data.WrapR значение TranslateAddressMode( Initializer.AddressW )
244 Записывает в SamplerState->Data.LODBias значение Initializer.MipBias
246 Записывает в SamplerState->Data.MaxAnisotropy значение 1
247 Объявляет — const bool bComparisonEnabled = (Initializer.SamplerComparisonFunction != SCF_Never);
249 Выбор ветви — switch(Initializer.Filter)
251   Ветка SF_AnisotropicPoint
264   Ветка SF_AnisotropicLinear
265     Записывает в SamplerState->Data.MagFilter значение GL_LINEAR
266     Записывает в SamplerState->Data.MinFilter значение bComparisonEnabled ? GL_LINEAR : GL_LINEAR_MIPMAP_LINEAR
267     Записывает в SamplerState->Data.MaxAnisotropy значение FMath::Min<uint32>(ComputeAnisotropyRT(Initializer.MaxAnisotropy), GMaxOpenGLTextureFilterAnisotropic)
268     Выходит из ближайшего цикла или switch — break;
269   Ветка SF_Trilinear
270     Записывает в SamplerState->Data.MagFilter значение GL_LINEAR
271     Записывает в SamplerState->Data.MinFilter значение bComparisonEnabled ? GL_LINEAR : GL_LINEAR_MIPMAP_LINEAR
272     Выходит из ближайшего цикла или switch — break;
273   Ветка SF_Bilinear
274     Записывает в SamplerState->Data.MagFilter значение GL_LINEAR
275     Записывает в SamplerState->Data.MinFilter значение GL_LINEAR_MIPMAP_NEAREST
276     Выходит из ближайшего цикла или switch — break;
277   Ветка default
278   Ветка SF_Point
279     Записывает в SamplerState->Data.MagFilter значение GL_NEAREST
280     Записывает в SamplerState->Data.MinFilter значение GL_NEAREST_MIPMAP_NEAREST
281     Выходит из ближайшего цикла или switch — break;
284 Если ( bComparisonEnabled )
286   Вызывает check(Initializer.SamplerComparisonFunction == SCF_Less)
287   Записывает в SamplerState->Data.CompareMode значение GL_COMPARE_REF_TO_TEXTURE
288   Записывает в SamplerState->Data.CompareFunc значение GL_LESS
290 Иначе
292   Записывает в SamplerState->Data.CompareMode значение GL_NONE
295 Если (OpenGLConsoleVariables::GOpenGLForceBilinear && (SamplerState->Data.MinFilter == GL_LINEAR_MIPMAP_LINEAR))
297   Записывает в SamplerState->Data.MinFilter значение GL_LINEAR_MIPMAP_NEAREST
300 Записывает в SamplerState->Resource значение 0
302 Вызывает FRHICommandListImmediate::Get().EnqueueLambda([SamplerState](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGL::GenSamplers( 1, &SamplerState->Resource); FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_WRAP_S, SamplerState->Data.WrapS); FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_WRAP_T, SamplerState->Data.WrapT); if (FOpenGL::SupportsTexture3D()) { FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_WRAP_R, SamplerState->Data.WrapR); } if (FOpenGL::SupportsTextureLODBias()) { FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_LOD_BIAS, SamplerState->Data.LODBias); } FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_MIN_FILTER, SamplerState->Data.MinFilter); FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_MAG_FILTER, SamplerState->Data.MagFilter); if (FOpenGL::SupportsTextureFilterAnisotropic()) { FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_MAX_ANISOTROPY_EXT, SamplerState->Data.MaxAnisotropy); } if (FOpenGL::SupportsTextureCompare()) { FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_COMPARE_MODE, SamplerState->Data.CompareMode); FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_COMPARE_FUNC, SamplerState->Data.CompareFunc); } })
333 Вызывает SamplerState->AddRef()
334 Вызывает GSamplerStateCache.Add(Initializer, SamplerState)
336 Возвращает SamplerState
```

<a id="sym-1508559"></a>

## FOpenGLDynamicRHI::RHICreateSamplerState::__anon94b144390102

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 303 · function

```
FOpenGLDynamicRHI::RHICreateSamplerState::__anon94b144390102(FRHICommandListImmediate&)
```

Лямбда AST · строки 303–330

```
302 Захват лямбды — [SamplerState]
304 Вызывает VERIFY_GL_SCOPE()
305 Вызывает FOpenGL::GenSamplers( 1, &SamplerState->Resource)
307 Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_WRAP_S, SamplerState->Data.WrapS)
308 Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_WRAP_T, SamplerState->Data.WrapT)
309 Если (FOpenGL::SupportsTexture3D())
311   Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_WRAP_R, SamplerState->Data.WrapR)
313 Если (FOpenGL::SupportsTextureLODBias())
315   Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_LOD_BIAS, SamplerState->Data.LODBias)
318 Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_MIN_FILTER, SamplerState->Data.MinFilter)
319 Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_MAG_FILTER, SamplerState->Data.MagFilter)
320 Если (FOpenGL::SupportsTextureFilterAnisotropic())
322   Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_MAX_ANISOTROPY_EXT, SamplerState->Data.MaxAnisotropy)
325 Если (FOpenGL::SupportsTextureCompare())
327   Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_COMPARE_MODE, SamplerState->Data.CompareMode)
328   Вызывает FOpenGL::SetSamplerParameter(SamplerState->Resource, GL_TEXTURE_COMPARE_FUNC, SamplerState->Data.CompareFunc)
```

<a id="sym-1508560"></a>

## FOpenGLDynamicRHI::RHICreateRasterizerState

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 339 · function

```
FRasterizerStateRHIRef FOpenGLDynamicRHI::RHICreateRasterizerState(const FRasterizerStateInitializerRHI & Initializer)
```

AST · строки 339–349

```
341 Объявляет — FOpenGLRasterizerState* RasterizerState = new FOpenGLRasterizerState;
342 Записывает в RasterizerState->Data.CullMode значение TranslateCullMode(Initializer.CullMode)
343 Записывает в RasterizerState->Data.FillMode значение TranslateFillMode(Initializer.FillMode)
344 Записывает в RasterizerState->Data.DepthBias значение Initializer.DepthBias
345 Записывает в RasterizerState->Data.SlopeScaleDepthBias значение Initializer.SlopeScaleDepthBias
346 Записывает в RasterizerState->Data.DepthClipMode значение Initializer.DepthClipMode
348 Возвращает RasterizerState
```

<a id="sym-1508561"></a>

## FOpenGLRasterizerState::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 351 · function

```
bool FOpenGLRasterizerState::GetInitializer(FRasterizerStateInitializerRHI & Init)
```

AST · строки 351–360

```
353 Вызывает FMemory::Memzero(Init)
354 Записывает в Init.CullMode значение TranslateCullMode(Data.CullMode)
355 Записывает в Init.FillMode значение TranslateFillMode(Data.FillMode)
356 Записывает в Init.DepthBias значение Data.DepthBias
357 Записывает в Init.SlopeScaleDepthBias значение Data.SlopeScaleDepthBias
358 Записывает в Init.DepthClipMode значение Data.DepthClipMode
359 Возвращает true
```

<a id="sym-1508562"></a>

## FOpenGLDynamicRHI::RHICreateDepthStencilState

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 362 · function

```
FDepthStencilStateRHIRef FOpenGLDynamicRHI::RHICreateDepthStencilState(const FDepthStencilStateInitializerRHI & Initializer)
```

AST · строки 362–382

```
364 Объявляет — FOpenGLDepthStencilState* DepthStencilState = new FOpenGLDepthStencilState;
365 Записывает в DepthStencilState->Data.bZEnable значение Initializer.DepthTest != CF_Always || Initializer.bEnableDepthWrite
366 Записывает в DepthStencilState->Data.bZWriteEnable значение Initializer.bEnableDepthWrite
367 Записывает в DepthStencilState->Data.ZFunc значение TranslateCompareFunction(Initializer.DepthTest)
368 Записывает в DepthStencilState->Data.bStencilEnable значение Initializer.bEnableFrontFaceStencil || Initializer.bEnableBackFaceStencil
369 Записывает в DepthStencilState->Data.bTwoSidedStencilMode значение Initializer.bEnableBackFaceStencil
370 Записывает в DepthStencilState->Data.StencilFunc значение TranslateCompareFunction(Initializer.FrontFaceStencilTest)
371 Записывает в DepthStencilState->Data.StencilFail значение TranslateStencilOp(Initializer.FrontFaceStencilFailStencilOp)
372 Записывает в DepthStencilState->Data.StencilZFail значение TranslateStencilOp(Initializer.FrontFaceDepthFailStencilOp)
373 Записывает в DepthStencilState->Data.StencilPass значение TranslateStencilOp(Initializer.FrontFacePassStencilOp)
374 Записывает в DepthStencilState->Data.CCWStencilFunc значение TranslateCompareFunction(Initializer.BackFaceStencilTest)
375 Записывает в DepthStencilState->Data.CCWStencilFail значение TranslateStencilOp(Initializer.BackFaceStencilFailStencilOp)
376 Записывает в DepthStencilState->Data.CCWStencilZFail значение TranslateStencilOp(Initializer.BackFaceDepthFailStencilOp)
377 Записывает в DepthStencilState->Data.CCWStencilPass значение TranslateStencilOp(Initializer.BackFacePassStencilOp)
378 Записывает в DepthStencilState->Data.StencilReadMask значение Initializer.StencilReadMask
379 Записывает в DepthStencilState->Data.StencilWriteMask значение Initializer.StencilWriteMask
381 Возвращает DepthStencilState
```

<a id="sym-1508563"></a>

## FOpenGLDepthStencilState::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 384 · function

```
bool FOpenGLDepthStencilState::GetInitializer(FDepthStencilStateInitializerRHI & Init)
```

AST · строки 384–401

```
386 Записывает в Init.bEnableBackFaceStencil значение Data.bTwoSidedStencilMode
387 Записывает в Init.bEnableFrontFaceStencil значение Data.bStencilEnable
388 Записывает в Init.bEnableDepthWrite значение Data.bZWriteEnable
389 Записывает в Init.StencilReadMask значение Data.StencilReadMask
390 Записывает в Init.StencilWriteMask значение Data.StencilWriteMask
391 Записывает в Init.DepthTest значение TranslateCompareFunction(Data.ZFunc)
392 Записывает в Init.FrontFaceStencilTest значение TranslateCompareFunction(Data.StencilFunc)
393 Записывает в Init.FrontFaceStencilFailStencilOp значение TranslateStencilOp(Data.StencilFail)
394 Записывает в Init.FrontFaceDepthFailStencilOp значение TranslateStencilOp(Data.StencilZFail)
395 Записывает в Init.FrontFacePassStencilOp значение TranslateStencilOp(Data.StencilPass)
396 Записывает в Init.BackFaceStencilTest значение TranslateCompareFunction(Data.CCWStencilFunc)
397 Записывает в Init.BackFaceStencilFailStencilOp значение TranslateStencilOp(Data.CCWStencilFail)
398 Записывает в Init.BackFaceDepthFailStencilOp значение TranslateStencilOp(Data.CCWStencilZFail)
399 Записывает в Init.BackFacePassStencilOp значение TranslateStencilOp(Data.CCWStencilPass)
400 Возвращает true
```

<a id="sym-1508564"></a>

## FOpenGLDynamicRHI::RHICreateBlendState

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 403 · function

```
FBlendStateRHIRef FOpenGLDynamicRHI::RHICreateBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 403–434

```
405 Объявляет — FOpenGLBlendState* BlendState = new FOpenGLBlendState(Initializer);
407 Записывает в BlendState->Data.bUseAlphaToCoverage значение Initializer.bUseAlphaToCoverage
408 Цикл — for(uint32 RenderTargetIndex = 0;RenderTargetIndex < MaxSimultaneousRenderTargets;++RenderTargetIndex)
410   Объявляет — const FBlendStateInitializerRHI::FRenderTarget& RenderTargetInitializer = Initializer.bUseIndependentRenderTargetBlendStates ? Initializer.RenderTargets[RenderTargetIndex] : Initializer.RenderTargets[0];
414   Объявляет — FOpenGLBlendStateData::FRenderTarget& RenderTarget = BlendState->Data.RenderTargets[RenderTargetIndex];
415   Записывает в RenderTarget.bAlphaBlendEnable значение RenderTargetInitializer.ColorBlendOp != BO_Add || RenderTargetInitializer.ColorDestBlend != BF_Zero || RenderTargetInitializer.ColorSrcBlend != BF_One || RenderTargetInitializer.AlphaBlendOp != BO_Add || RenderTargetInitializer.AlphaDestBlend != BF_Zero || RenderTargetInitializer.AlphaSrcBlend != BF_One
418   Записывает в RenderTarget.ColorBlendOperation значение TranslateBlendOp(RenderTargetInitializer.ColorBlendOp)
419   Записывает в RenderTarget.ColorSourceBlendFactor значение TranslateBlendFactor(RenderTargetInitializer.ColorSrcBlend)
420   Записывает в RenderTarget.ColorDestBlendFactor значение TranslateBlendFactor(RenderTargetInitializer.ColorDestBlend)
421   Записывает в RenderTarget.bSeparateAlphaBlendEnable значение RenderTargetInitializer.AlphaDestBlend != RenderTargetInitializer.ColorDestBlend || RenderTargetInitializer.AlphaSrcBlend != RenderTargetInitializer.ColorSrcBlend
424   Записывает в RenderTarget.AlphaBlendOperation значение TranslateBlendOp(RenderTargetInitializer.AlphaBlendOp)
425   Записывает в RenderTarget.AlphaSourceBlendFactor значение TranslateBlendFactor(RenderTargetInitializer.AlphaSrcBlend)
426   Записывает в RenderTarget.AlphaDestBlendFactor значение TranslateBlendFactor(RenderTargetInitializer.AlphaDestBlend)
427   Записывает в RenderTarget.ColorWriteMaskR значение (RenderTargetInitializer.ColorWriteMask & CW_RED) != 0
428   Записывает в RenderTarget.ColorWriteMaskG значение (RenderTargetInitializer.ColorWriteMask & CW_GREEN) != 0
429   Записывает в RenderTarget.ColorWriteMaskB значение (RenderTargetInitializer.ColorWriteMask & CW_BLUE) != 0
430   Записывает в RenderTarget.ColorWriteMaskA значение (RenderTargetInitializer.ColorWriteMask & CW_ALPHA) != 0
433 Возвращает BlendState
```

<a id="sym-1508565"></a>

## FOpenGLRHIState::InitializeResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.cpp, строка 437 · function

```
void FOpenGLRHIState::InitializeResources(int32 NumCombinedTextures,int32 NumComputeUAVUnits)
```

AST · строки 437–455

```
439 Вызывает check(!ShaderParameters)
440 Вызывает FOpenGLCommonState::InitializeResources(NumCombinedTextures, NumComputeUAVUnits)
441 Записывает в ShaderParameters значение new FOpenGLShaderParameterCache[CrossCompiler::NUM_SHADER_STAGES]
442 Вызывает ShaderParameters[CrossCompiler::SHADER_STAGE_VERTEX].InitializeResources(FOpenGL::GetMaxVertexUniformComponents() * 4 * sizeof(float))
443 Вызывает ShaderParameters[CrossCompiler::SHADER_STAGE_PIXEL].InitializeResources(FOpenGL::GetMaxPixelUniformComponents() * 4 * sizeof(float))
444 Вызывает ShaderParameters[CrossCompiler::SHADER_STAGE_GEOMETRY].InitializeResources(FOpenGL::GetMaxGeometryUniformComponents() * 4 * sizeof(float))
446 Записывает в LinkedProgramAndDirtyFlag значение nullptr
447 Вызывает ShaderParameters[CrossCompiler::SHADER_STAGE_COMPUTE].InitializeResources(FOpenGL::GetMaxComputeUniformComponents() * 4 * sizeof(float))
449 Цикл — for (int32 Frequency = 0; Frequency < SF_NumStandardFrequencies; ++Frequency)
451   Записывает в DirtyUniformBuffers[Frequency] значение MAX_uint16
452   Записывает в bAnyDirtyRealUniformBuffers[Frequency] значение true
454 Записывает в bAnyDirtyGraphicsUniformBuffers значение true
```

<a id="sym-1508566"></a>

## FOpenGLSamplerStateData::FOpenGLSamplerStateData

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 52 · function

```
FOpenGLSamplerStateData::FOpenGLSamplerStateData()
```

AST · строки 52–63

```
53 Инициализирует — : WrapS(GL_REPEAT) , WrapT(GL_REPEAT) , WrapR(GL_REPEAT) , LODBias(0) , MagFilter(GL_NEAREST) , MinFilter(GL_NEAREST) , MaxAnisotropy(1) , CompareMode(GL_NONE) , CompareFunc(GL_ALWAYS)
62 Пустое тело функции.
```

<a id="sym-1508567"></a>

## FOpenGLSamplerState::~FOpenGLSamplerState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 72 · prototype

```
FOpenGLSamplerState::~FOpenGLSamplerState()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508557)

<a id="sym-1508568"></a>

## FOpenGLRasterizerState::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 87 · prototype

```
bool FOpenGLRasterizerState::GetInitializer(FRasterizerStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508561)

<a id="sym-1508569"></a>

## FOpenGLDepthStencilStateData::FOpenGLDepthStencilStateData

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 112 · function

```
FOpenGLDepthStencilStateData::FOpenGLDepthStencilStateData()
```

AST · строки 112–129

```
113 Инициализирует — : bZEnable(false) , bZWriteEnable(true) , ZFunc(GL_LESS) , bStencilEnable(false) , bTwoSidedStencilMode(false) , StencilFunc(GL_ALWAYS) , StencilFail(GL_KEEP) , StencilZFail(GL_KEEP) , StencilPass(GL_KEEP) , CCWStencilFunc(GL_ALWAYS) , CCWStencilFail(GL_KEEP) , CCWStencilZFail(GL_KEEP) , CCWStencilPass(GL_KEEP) , StencilReadMask(0xFFFFFFFF) , StencilWriteMask(0xFFFFFFFF)
128 Пустое тело функции.
```

<a id="sym-1508570"></a>

## FOpenGLDepthStencilState::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 135 · prototype

```
bool FOpenGLDepthStencilState::GetInitializer(FDepthStencilStateInitializerRHI & Init)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508563)

<a id="sym-1508571"></a>

## FOpenGLBlendStateData::FOpenGLBlendStateData

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 162 · function

```
FOpenGLBlendStateData::FOpenGLBlendStateData()
```

AST · строки 162–181

```
164 Записывает в bUseAlphaToCoverage значение false
165 Цикл — for (int32 i = 0; i < MaxSimultaneousRenderTargets; ++i)
167   Объявляет — FRenderTarget& Target = RenderTargets[i];
168   Записывает в Target.bAlphaBlendEnable значение false
169   Записывает в Target.ColorBlendOperation значение GL_NONE
170   Записывает в Target.ColorSourceBlendFactor значение GL_NONE
171   Записывает в Target.ColorDestBlendFactor значение GL_NONE
172   Записывает в Target.bSeparateAlphaBlendEnable значение false
173   Записывает в Target.AlphaBlendOperation значение GL_NONE
174   Записывает в Target.AlphaSourceBlendFactor значение GL_NONE
175   Записывает в Target.AlphaDestBlendFactor значение GL_NONE
176   Записывает в Target.ColorWriteMaskR значение false
177   Записывает в Target.ColorWriteMaskG значение false
178   Записывает в Target.ColorWriteMaskB значение false
179   Записывает в Target.ColorWriteMaskA значение false
```

<a id="sym-1508572"></a>

## FOpenGLBlendState::FOpenGLBlendState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 188 · function

```
FOpenGLBlendState::FOpenGLBlendState(const FBlendStateInitializerRHI & Initializer)
```

AST · строки 188–188

```
188 Инициализирует — : RHIInitializer(Initializer)
188 Пустое тело функции.
```

<a id="sym-1508573"></a>

## FOpenGLBlendState::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 189 · function

```
bool FOpenGLBlendState::GetInitializer(FBlendStateInitializerRHI & Init)
```

AST · строки 189–193

```
191 Записывает в Init значение RHIInitializer
192 Возвращает true
```

<a id="sym-1508574"></a>

## FTextureStage::FTextureStage

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 208 · function

```
FTextureStage::FTextureStage()
```

AST · строки 208–217

```
209 Инициализирует — : Texture(NULL) , SRV(NULL) , Target(GL_NONE) , Resource(0) , LimitMip(-1) , bHasMips(false) , NumMips(0)
216 Пустое тело функции.
```

<a id="sym-1508575"></a>

## FUAVStage::FUAVStage

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 229 · function

```
FUAVStage::FUAVStage()
```

AST · строки 229–237

```
230 Инициализирует — : Format(GL_NONE) , Resource(0) , Access(GL_READ_WRITE) , Layer(0) , bLayered(false) , Level(0)
236 Пустое тело функции.
```

<a id="sym-1508576"></a>

## FOpenGLCachedAttr::FOpenGLCachedAttr

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 251 · function

```
FOpenGLCachedAttr::FOpenGLCachedAttr()
```

AST · строки 251–259

```
251 Инициализирует — : Size(), Type(0), StreamOffset(), StreamIndex(0xFFFFFFFF), bNormalized(), bShouldConvertToFloat()
258 Пустое тело функции.
```

<a id="sym-1508577"></a>

## FOpenGLStream::FOpenGLStream

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 269 · function

```
FOpenGLStream::FOpenGLStream()
```

AST · строки 269–274

```
270 Инициализирует — : VertexBufferResource(0) , Stride(0) , Offset(0) , Divisor(0)
274 Пустое тело функции.
```

<a id="sym-1508578"></a>

## FOpenGLCommonState::FOpenGLCommonState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 285 · function

```
FOpenGLCommonState::FOpenGLCommonState()
```

AST · строки 285–286

```
286 Пустое тело функции.
```

<a id="sym-1508579"></a>

## FOpenGLCommonState::~FOpenGLCommonState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 288 · function

```
FOpenGLCommonState::~FOpenGLCommonState()
```

Передаёт управление FOpenGLCommonState::CleanupResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 288–291

```
290 Вызывает FOpenGLCommonState::CleanupResources()
```

<a id="sym-1508580"></a>

## FOpenGLCommonState::InitializeResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 295 · function

```
void FOpenGLCommonState::InitializeResources(int32 NumCombinedTextures,int32 NumCombinedUAVUnits)
```

AST · строки 295–305

```
297 Вызывает check(NumCombinedTextures >= FOpenGL::GetMaxCombinedTextureImageUnits())
298 Вызывает check(NumCombinedUAVUnits >= FOpenGL::GetMaxCombinedUAVUnits())
299 Вызывает check(Textures.IsEmpty() && SamplerStates.IsEmpty() && UAVs.Num() == 0)
300 Вызывает Textures.SetNum(NumCombinedTextures)
301 Вызывает SamplerStates.SetNumZeroed(NumCombinedTextures)
303 Вызывает UAVs.Reserve(NumCombinedUAVUnits)
304 Вызывает UAVs.AddDefaulted(NumCombinedUAVUnits)
```

<a id="sym-1508581"></a>

## FOpenGLCommonState::CleanupResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 307 · function

```
void FOpenGLCommonState::CleanupResources()
```

AST · строки 307–312

```
309 Вызывает SamplerStates.Empty()
310 Вызывает Textures.Empty()
311 Вызывает UAVs.Empty()
```

<a id="sym-1508582"></a>

## FOpenGLContextState::GetVertexAttrEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 353 · function

```
bool FOpenGLContextState::GetVertexAttrEnabled(int32 Index) const
```

AST · строки 353–357

```
355 Операция — static_assert(NUM_OPENGL_VERTEX_STREAMS <= sizeof(VertexAttrs_EnabledBits) * 8, "Not enough bits in VertexAttrs_EnabledBits to store NUM_OPENGL_VERTEX_STREAMS");
356 Возвращает !!(VertexAttrs_EnabledBits & (1 << Index))
```

<a id="sym-1508583"></a>

## FOpenGLContextState::SetVertexAttrEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 358 · function

```
void FOpenGLContextState::SetVertexAttrEnabled(int32 Index,bool bEnable)
```

AST · строки 358–368

```
360 Если (bEnable)
362   Обновляет VertexAttrs_EnabledBits операцией |= с (1 << Index)
364 Иначе
366   Обновляет VertexAttrs_EnabledBits операцией &= с ~(1 << Index)
```

<a id="sym-1508584"></a>

## FOpenGLContextState::FOpenGLContextState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 372 · function

```
FOpenGLContextState::FOpenGLContextState()
```

AST · строки 372–402

```
373 Инициализирует — : StencilRef(0) , Framebuffer(0) , Program(0) , ActiveTexture(GL_TEXTURE0) , bScissorEnabled(false) , DepthMinZ(0.0f) , DepthMaxZ(1.0f) , ArrayBufferBound(0) , ElementArrayBufferBound(0) , StorageBufferBound(0) , PixelUnpackBufferBound(0) , UniformBufferBound(0) , ClearColor(-1, -1, -1, -1) , ClearStencil(0xFFFF) , ClearDepth(-1.0f) , FirstNonzeroRenderTarget(0) , bAlphaToCoverageEnabled(false) , bNonCoherentFramebufferFetchEnabled(false) , VertexDecl(0) , VertexAttrs() , VertexStreams() , ActiveStreamMask(0) , VertexAttrs_EnabledBits(0) , ActiveUAVMask(0)
398 Записывает в Scissor.Min.X значение Scissor.Min.Y = Scissor.Max.X = Scissor.Max.Y = 0
399 Записывает в Viewport.Min.X значение Viewport.Min.Y = Viewport.Max.X = Viewport.Max.Y = 0
400 Вызывает FMemory::Memzero(UniformBuffers, sizeof(UniformBuffers))
401 Вызывает FMemory::Memzero(UniformBufferOffsets, sizeof(UniformBufferOffsets))
```

<a id="sym-1508585"></a>

## FOpenGLContextState::InitializeResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 404 · function

```
void FOpenGLContextState::InitializeResources(int32 NumCombinedTextures,int32 NumCombinedUAVUnits)
```

AST · строки 404–411

```
406 Вызывает FOpenGLCommonState::InitializeResources(NumCombinedTextures, NumCombinedUAVUnits)
407 Вызывает CachedSamplerStates.Empty(NumCombinedTextures)
408 Вызывает CachedSamplerStates.AddZeroed(NumCombinedTextures)
410 Вызывает checkf(NumCombinedUAVUnits <= sizeof(ActiveUAVMask) * 8, TEXT("Not enough bits in ActiveUAVMask to store %d UAV units"), NumCombinedUAVUnits)
```

<a id="sym-1508586"></a>

## FOpenGLContextState::CleanupResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 413 · function

```
void FOpenGLContextState::CleanupResources()
```

AST · строки 413–417

```
415 Вызывает CachedSamplerStates.Empty()
416 Вызывает FOpenGLCommonState::CleanupResources()
```

<a id="sym-1508587"></a>

## FOpenGLRHIState::FOpenGLRHIState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 486 · function

```
FOpenGLRHIState::FOpenGLRHIState()
```

AST · строки 486–524

```
487 Инициализирует — : StencilRef(0) , Framebuffer(0) , bScissorEnabled(false) , DepthMinZ(0.0f) , DepthMaxZ(1.0f) , ZeroFilledDummyUniformBuffer(0) , RenderTargetWidth(0) , RenderTargetHeight(0) , bAlphaToCoverageEnabled(false) , NumRenderingSamples(1) , FirstNonzeroRenderTarget(-1) , DepthStencil(0) , StencilStoreAction(ERenderTargetStoreAction::ENoAction) , DepthTargetWidth(0) , DepthTargetHeight(0) , bFramebufferSetupInvalid(true) , NumVertices(0) , PrimitiveType(0) , NumPrimitives(0) , MinVertexIndex(0) , IndexDataStride(0) , LinkedProgramAndDirtyFlag(nullptr) , ShaderParameters(NULL) , BoundShaderState(NULL) , CurrentComputeShader(NULL) , UpVertexBufferBytes(0) , UpIndexBufferBytes(0) , UpVertexBuffer(0) , UpIndexBuffer(0)
517 Записывает в Scissor.Min.X значение Scissor.Min.Y = Scissor.Max.X = Scissor.Max.Y = 0
518 Записывает в Viewport.Min.X значение Viewport.Min.Y = Viewport.Max.X = Viewport.Max.Y = 0
519 Вызывает FMemory::Memset( RenderTargets, 0, sizeof(RenderTargets) )
520 Вызывает FMemory::Memset( RenderTargetMipmapLevels, 0, sizeof(RenderTargetMipmapLevels) )
521 Вызывает FMemory::Memset( RenderTargetArrayIndex, 0, sizeof(RenderTargetArrayIndex) )
522 Вызывает FMemory::Memset(BoundUniformBuffers, 0, sizeof(BoundUniformBuffers))
523 Вызывает FMemory::Memset(BoundUniformBuffersDynamicOffset, 0u, sizeof(BoundUniformBuffersDynamicOffset))
```

<a id="sym-1508588"></a>

## FOpenGLRHIState::~FOpenGLRHIState

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 526 · function

```
FOpenGLRHIState::~FOpenGLRHIState()
```

Передаёт управление CleanupResources без аргументов. Сам вызов записан как отдельная инструкция.

AST · строки 526–529

```
528 Вызывает CleanupResources()
```

<a id="sym-1508589"></a>

## FOpenGLRHIState::InitializeResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 531 · prototype

```
void FOpenGLRHIState::InitializeResources(int32 NumCombinedTextures,int32 NumComputeUAVUnits)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508565)

<a id="sym-1508590"></a>

## FOpenGLRHIState::CleanupResources

Source/Runtime/OpenGLDrv/Private/OpenGLState.h, строка 533 · function

```
void FOpenGLRHIState::CleanupResources()
```

AST · строки 533–540

```
535 Операция — delete [] ShaderParameters
536 Записывает в ShaderParameters значение NULL
537 Вызывает FMemory::Memset(BoundUniformBuffers, 0, sizeof(BoundUniformBuffers))
538 Вызывает FMemory::Memset(BoundUniformBuffersDynamicOffset, 0u, sizeof(BoundUniformBuffersDynamicOffset))
539 Вызывает FOpenGLCommonState::CleanupResources()
```

<a id="sym-1508591"></a>

## FScopedPackAlignment::FScopedPackAlignment

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 90 · function

```
FScopedPackAlignment::FScopedPackAlignment()
```

Передаёт управление glPixelStorei с аргументами GL_UNPACK_ALIGNMENT, 1. Сам вызов записан как отдельная инструкция.

AST · строки 90–93

```
92 Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 1)
```

<a id="sym-1508592"></a>

## FScopedPackAlignment::~FScopedPackAlignment

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 94 · function

```
FScopedPackAlignment::~FScopedPackAlignment()
```

Передаёт управление glPixelStorei с аргументами GL_UNPACK_ALIGNMENT, 4. Сам вызов записан как отдельная инструкция.

AST · строки 94–97

```
96 Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 4)
```

<a id="sym-1508593"></a>

## FOpenGLTexture::UpdateTextureStats

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 114 · function

```
void FOpenGLTexture::UpdateTextureStats(FOpenGLTexture * Texture,bool bAllocating)
```

AST · строки 114–133

```
116 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
118 Объявляет — const uint64 TextureSize = Texture->MemorySize;
120 Объявляет — const bool bOnlyStreamableTexturesInTexturePool = false;
121 Вызывает UE::RHICore::UpdateGlobalTextureStats(Desc, TextureSize, bOnlyStreamableTexturesInTexturePool, bAllocating)
123 Объявляет — const int64 TextureSizeDelta = bAllocating ? int64(TextureSize) : -int64(TextureSize);
125 Ветка препроцессора — #if ENABLE_LOW_LEVEL_MEM_TRACKER
126   Объявляет — const ELLMTag TextureTag = EnumHasAnyFlags(Desc.Flags, ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ResolveTargetable | ETextureCreateFlags::DepthStencilTargetable) ? ELLMTag::RenderTargets : ELLMTag::Textures;
130   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT(ELLMTag::GraphicsPlatform, TextureSizeDelta, ELLMTracker::Platform, ELLMAllocType::None)
131   Вызывает LLM_SCOPED_PAUSE_TRACKING_WITH_ENUM_AND_AMOUNT(TextureTag , TextureSizeDelta, ELLMTracker::Default , ELLMAllocType::None)
```

<a id="sym-1508594"></a>

## FOpenGLDynamicRHI::RHICalcTexturePlatformSize

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 135 · function

```
FDynamicRHI::FRHICalcTextureSizeResult FOpenGLDynamicRHI::RHICalcTexturePlatformSize(FRHITextureDesc const & Desc,uint32 FirstMipIndex)
```

AST · строки 135–141

```
137 Объявляет — FDynamicRHI::FRHICalcTextureSizeResult Result;
138 Записывает в Result.Size значение Desc.CalcMemorySizeEstimate(FirstMipIndex)
139 Записывает в Result.Align значение 1
140 Возвращает Result
```

<a id="sym-1508595"></a>

## FOpenGLDynamicRHI::RHIGetTextureMemoryStats

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 148 · function

```
void FOpenGLDynamicRHI::RHIGetTextureMemoryStats(FTextureMemoryStats & OutStats)
```

AST · строки 148–156

```
150 Вызывает UE::RHICore::FillBaselineTextureMemoryStats(OutStats)
152 Записывает в OutStats.DedicatedVideoMemory значение GOpenGLDedicatedVideoMemory
153 Записывает в OutStats.TotalGraphicsMemory значение GOpenGLTotalGraphicsMemory ? GOpenGLTotalGraphicsMemory : -1
155 Записывает в OutStats.LargestContiguousAllocation значение OutStats.StreamingMemorySize
```

<a id="sym-1508596"></a>

## FOpenGLDynamicRHI::RHIGetTextureMemoryVisualizeData

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 170 · function

```
bool FOpenGLDynamicRHI::RHIGetTextureMemoryVisualizeData(FColor *,int32,int32,int32,int32)
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 170–173

```
172 Возвращает false
```

<a id="sym-1508597"></a>

## FOpenGLTextureDesc::FOpenGLTextureDesc

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 175 · function

```
FOpenGLTextureDesc::FOpenGLTextureDesc(FRHITextureDesc const & InDesc)
```

AST · строки 175–293

```
176 Инициализирует — : bCubemap (InDesc.IsTextureCube()) , bArrayTexture (InDesc.IsTextureArray()) , bStreamable (EnumHasAnyFlags(InDesc.Flags, TexCreate_Streamable)) , bDepthStencil (EnumHasAnyFlags(InDesc.Flags, TexCreate_DepthStencilTargetable)) , bCanCreateAsEvicted(false) , bIsPowerOfTwo (false) , bMultisampleRenderbuffer(EnumHasAnyFlags(InDesc.Flags, TexCreate_Memoryless) && InDesc.NumSamples > 1)
184 Вызывает checkf(!bCubemap || InDesc.NumSamples == 1, TEXT("Texture cubes cannot be multisampled."))
185 Вызывает checkf(FOpenGL::SupportsTexture3D() || (!InDesc.IsTexture3D() && !InDesc.IsTextureArray()), TEXT("Texture3D / Texture2DArray support requires FOpenGL::SupportsTexture3D()."))
186 Вызывает checkf(!bMultisampleRenderbuffer || EnumHasAnyFlags(InDesc.Flags, TexCreate_RenderTargetable | TexCreate_DepthStencilTargetable), TEXT("Only render targets can be memoryless"))
189 Объявляет — const bool bMultiviewMSAADepthTarget = (bDepthStencil && InDesc.NumSamples > 1 && InDesc.Dimension == ETextureDimension::Texture2DArray);
190 Если (bMultiviewMSAADepthTarget || FOpenGL::GetMaxMSAASamplesTileMem() == 1)
192   Записывает в bMultisampleRenderbuffer значение false
196 Если (bMultisampleRenderbuffer)
199   Записывает в Target значение GL_RENDERBUFFER
201 Иначе
203   Если (bMultiviewMSAADepthTarget)
205     Записывает в Target значение GL_TEXTURE_2D_ARRAY
207   Иначе
207     Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_External))
209       Вызывает check(InDesc.IsTexture2D())
210       Вызывает check(!InDesc.IsTextureArray())
212       Записывает в Target значение FOpenGL::SupportsImageExternal() ? GL_TEXTURE_EXTERNAL_OES // Fall back to a regular 2d texture if we don't have support. // Texture samplers in the shader will also fall back to a regular sampler2D. : GL_TEXTURE_2D
218     Иначе
218       Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_Presentable))
220         Вызывает check(InDesc.Dimension == ETextureDimension::Texture2D)
221         Записывает в Target значение GL_RENDERBUFFER
223       Иначе
225         Выбор ветви — switch (InDesc.Dimension)
227           Ветка default
227             Вызывает checkNoEntry()
228           Ветка ETextureDimension::Texture2D
228             Записывает в Target значение (InDesc.NumSamples > 1) ? GL_TEXTURE_2D_MULTISAMPLE : GL_TEXTURE_2D
228             Выходит из ближайшего цикла или switch — break;
229           Ветка ETextureDimension::Texture2DArray
229             Записывает в Target значение (InDesc.NumSamples > 1) ? GL_TEXTURE_2D_MULTISAMPLE_ARRAY : GL_TEXTURE_2D_ARRAY
229             Выходит из ближайшего цикла или switch — break;
230           Ветка ETextureDimension::TextureCubeArray
230             Записывает в Target значение GL_TEXTURE_CUBE_MAP_ARRAY
230             Выходит из ближайшего цикла или switch — break;
231           Ветка ETextureDimension::TextureCube
231             Записывает в Target значение GL_TEXTURE_CUBE_MAP
231             Выходит из ближайшего цикла или switch — break;
232           Ветка ETextureDimension::Texture3D
232             Записывает в Target значение GL_TEXTURE_3D
232             Выходит из ближайшего цикла или switch — break;
236 Вызывает check(Target != GL_NONE)
239 Записывает в bCanCreateAsEvicted значение CanDeferTextureCreation() && InDesc.Flags != TexCreate_None // ignore TexCreate_None && !EnumHasAnyFlags((ETextureCreateFlags)CVarDeferTextureCreationExcludeMask.GetValueOnAnyThread(), InDesc.Flags) // Anything outside of these flags cannot be evicted. && Target == GL_TEXTURE_2D && InDesc.IsTexture2D()
246 Если (GOGLTextureEvictLogging)
248   Вызывает UE_CLOGF(!bCanCreateAsEvicted, LogRHI, Warning, "CanDeferTextureCreation:%d, Flags:%x Mask:%x, Target:%x", bCanCreateAsEvicted, int(InDesc.Flags), CVarDeferTextureCreationExcludeMask.GetValueOnAnyThread(), Target)
252 Записывает в bIsPowerOfTwo значение FMath::IsPowerOfTwo(InDesc.Extent.X) && FMath::IsPowerOfTwo(InDesc.Extent.Y) && FMath::IsPowerOfTwo(InDesc.Depth)
257 Записывает в MemorySize значение InDesc.CalcMemorySizeEstimate()
260 Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_RenderTargetable | TexCreate_CPUReadback))
262   Записывает в Attachment значение GL_COLOR_ATTACHMENT0
264 Иначе
264   Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_DepthStencilTargetable))
266     Записывает в Attachment значение (InDesc.Format == PF_DepthStencil) ? GL_DEPTH_STENCIL_ATTACHMENT : GL_DEPTH_ATTACHMENT
268   Иначе
268     Если (EnumHasAnyFlags(InDesc.Flags, TexCreate_ResolveTargetable))
270       Записывает в Attachment значение (InDesc.Format == PF_DepthStencil) ? GL_DEPTH_STENCIL_ATTACHMENT : ((InDesc.Format == PF_ShadowDepth || InDesc.Format == PF_D24) ? GL_DEPTH_ATTACHMENT : GL_COLOR_ATTACHMENT0)
276     Иначе
278       Записывает в Attachment значение GL_NONE
281 Выбор ветви — switch (Attachment)
283   Ветка GL_COLOR_ATTACHMENT0
284     Вызывает check(GMaxOpenGLColorSamples >= (GLint)InDesc.NumSamples)
285     Выходит из ближайшего цикла или switch — break;
286   Ветка GL_DEPTH_ATTACHMENT
287   Ветка GL_DEPTH_STENCIL_ATTACHMENT
288     Вызывает check(GMaxOpenGLDepthSamples >= (GLint)InDesc.NumSamples)
289     Выходит из ближайшего цикла или switch — break;
290   Ветка default
291     Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1508598"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 296 · function

```
FOpenGLTexture::FOpenGLTexture(FOpenGLTexture & Other,const FString & Name,EAliasConstructorParam)
```

AST · строки 296–315

```
297 Инициализирует — : FRHITexture(FRHITextureCreateDesc(Other.GetDesc(), ERHIAccess::SRVMask, *Name)) , Target (Other.Target) , Attachment (Other.Attachment) , MemorySize (0) , bIsPowerOfTwo (Other.bIsPowerOfTwo) , bCanCreateAsEvicted(false) , bStreamable (Other.bStreamable) , bCubemap (Other.bCubemap) , bArrayTexture (Other.bArrayTexture) , bDepthStencil (Other.bDepthStencil) , bAlias (true) , bMultisampleRenderbuffer(Other.bMultisampleRenderbuffer)
310 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
311 Вызывает RHICmdList.EnqueueLambda([this, &Other](FRHICommandListImmediate&) { AliasResources(Other); })
```

<a id="sym-1508599"></a>

## FOpenGLTexture::FOpenGLTexture::__anonb44200490102

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 312 · function

```
FOpenGLTexture::FOpenGLTexture::__anonb44200490102(FRHICommandListImmediate&)
```

Лямбда AST · строки 312–314

```
311 Захват лямбды — [this, &Other]
313 Вызывает AliasResources(Other)
```

<a id="sym-1508600"></a>

## FOpenGLTexture::AliasResources

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 317 · function

```
void FOpenGLTexture::AliasResources(FOpenGLTexture & Texture)
```

AST · строки 317–329

```
319 Вызывает VERIFY_GL_SCOPE()
320 Вызывает check(bAlias && !Texture.bAlias)
323 Если (Texture.IsEvicted())
325   Вызывает Texture.RestoreEvictedGLResource(false)
328 Записывает в Resource значение Texture.Resource
```

<a id="sym-1508601"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 332 · function

```
FOpenGLTexture::FOpenGLTexture(FOpenGLTextureCreateDesc const & CreateDesc,GLuint InResource)
```

AST · строки 332–347

```
333 Инициализирует — : FRHITexture (CreateDesc) , Resource (InResource) , Target (CreateDesc.Target) , Attachment (CreateDesc.Attachment) , MemorySize (CreateDesc.MemorySize) , bIsPowerOfTwo (CreateDesc.bIsPowerOfTwo) , bCanCreateAsEvicted(false) , bStreamable (CreateDesc.bStreamable) , bCubemap (CreateDesc.bCubemap) , bArrayTexture (CreateDesc.bArrayTexture) , bDepthStencil (CreateDesc.bDepthStencil) , bAlias (true) , bMultisampleRenderbuffer(CreateDesc.bMultisampleRenderbuffer)
346 Пустое тело функции.
```

<a id="sym-1508602"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 351 · function

```
FOpenGLTexture::FOpenGLTexture(FRHICommandListBase & RHICmdList,FOpenGLTextureCreateDesc const & CreateDesc,const AHardwareBuffer_Desc & HardwareBufferDesc,AHardwareBuffer * HardwareBuffer)
```

AST · строки 351–408

```
352 Инициализирует — : FRHITexture(CreateDesc) , Target(CreateDesc.Target) , Attachment(CreateDesc.Attachment) , MemorySize(CreateDesc.MemorySize) , bIsPowerOfTwo(CreateDesc.bIsPowerOfTwo) , bCanCreateAsEvicted(CreateDesc.bCanCreateAsEvicted) , bStreamable(CreateDesc.bStreamable) , bCubemap(CreateDesc.bCubemap) , bArrayTexture(CreateDesc.bArrayTexture) , bDepthStencil(CreateDesc.bDepthStencil) , bAlias(false) , bMultisampleRenderbuffer(CreateDesc.bMultisampleRenderbuffer) , HardwareBufferImage(nullptr)
366 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLCreateTextureTime)
368 Вызывает RHICmdList.EnqueueLambda([this, HardwareBuffer](FRHICommandListBase& CmdList) { check(IsInRHIThread()); VERIFY_GL_SCOPE(); QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateDecoderExternaTexture_Execute); ensure(eglGetNativeClientBufferANDROID_p != nullptr); ensure(eglCreateImageKHR_p != nullptr); ensure(eglDestroyImageKHR_p != nullptr); ensure(glEGLImageTargetTexture2DOES_p != nullptr); // Ext. EGL_ANDROID_get_native_client_buffer EGLClientBuffer NativeClientBuffer = eglGetNativeClientBufferANDROID_p(HardwareBuffer); if (NativeClientBuffer == nullptr) { UE_LOGF(LogRHI, Warning, "eglGetNativeClientBufferANDROID - Could not get native client buffer!"); return; } // Ext. EGL_ANDROID_image_native_buffer EGLImageKHR EglImage = eglCreateImageKHR_p(eglGetCurrentDisplay(), EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, NativeClientBuffer, nullptr); if (EglImage == nullptr) { UE_LOGF(LogRHI, Warning, "eglCreateImageKHR - Could not create EGLimage from native client buffer! B=0x%llx E=0x%x", NativeClientBuffer, eglGetError()); return; } this->HardwareBufferImage = EglImage; glEGLImageTargetTexture2DOES_p(GL_TEXTURE_EXTERNAL_OES, this->HardwareBufferImage); check(eglGetError() == EGL_SUCCESS); check(glGetError() == 0); // Bind the RHI texture's GL texture to the external image we got data about now... glBindTexture(GL_TEXTURE_EXTERNAL_OES, *reinterpret_cast<int32*>(this->GetNativeResource())); check(glGetError() == 0); })
407 Вызывает UpdateTextureStats(this, true)
```

<a id="sym-1508603"></a>

## FOpenGLTexture::FOpenGLTexture::__anonb44200490202

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 369 · function

```
FOpenGLTexture::FOpenGLTexture::__anonb44200490202(FRHICommandListBase& CmdList)
```

Лямбда AST · строки 369–405

```
368 Захват лямбды — [this, HardwareBuffer]
370 Вызывает check(IsInRHIThread())
372 Вызывает VERIFY_GL_SCOPE()
373 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_FRHICommandUpdateDecoderExternaTexture_Execute)
375 Вызывает ensure(eglGetNativeClientBufferANDROID_p != nullptr)
376 Вызывает ensure(eglCreateImageKHR_p != nullptr)
377 Вызывает ensure(eglDestroyImageKHR_p != nullptr)
378 Вызывает ensure(glEGLImageTargetTexture2DOES_p != nullptr)
381 Объявляет — EGLClientBuffer NativeClientBuffer = eglGetNativeClientBufferANDROID_p(HardwareBuffer);
382 Если (NativeClientBuffer == nullptr)
384   Вызывает UE_LOGF(LogRHI, Warning, "eglGetNativeClientBufferANDROID - Could not get native client buffer!")
385   Завершает вызов без значения
389 Объявляет — EGLImageKHR EglImage = eglCreateImageKHR_p(eglGetCurrentDisplay(), EGL_NO_CONTEXT, EGL_NATIVE_BUFFER_ANDROID, NativeClientBuffer, nullptr);
390 Если (EglImage == nullptr)
392   Вызывает UE_LOGF(LogRHI, Warning, "eglCreateImageKHR - Could not create EGLimage from native client buffer! B=0x%llx E=0x%x", NativeClientBuffer, eglGetError())
393   Завершает вызов без значения
396 Записывает в this->HardwareBufferImage значение EglImage
398 Вызывает glEGLImageTargetTexture2DOES_p(GL_TEXTURE_EXTERNAL_OES, this->HardwareBufferImage)
399 Вызывает check(eglGetError() == EGL_SUCCESS)
400 Вызывает check(glGetError() == 0)
403 Вызывает glBindTexture(GL_TEXTURE_EXTERNAL_OES, *reinterpret_cast<int32*>(this->GetNativeResource()))
404 Вызывает check(glGetError() == 0)
```

<a id="sym-1508604"></a>

## FOpenGLTexture::FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 412 · function

```
FOpenGLTexture::FOpenGLTexture(const FOpenGLTextureCreateDesc & CreateDesc)
```

AST · строки 412–436

```
413 Инициализирует — : FRHITexture (CreateDesc) , Target (CreateDesc.Target) , Attachment (CreateDesc.Attachment) , MemorySize (CreateDesc.MemorySize) , bIsPowerOfTwo (CreateDesc.bIsPowerOfTwo) , bCanCreateAsEvicted(CreateDesc.bCanCreateAsEvicted) , bStreamable (CreateDesc.bStreamable) , bCubemap (CreateDesc.bCubemap) , bArrayTexture (CreateDesc.bArrayTexture) , bDepthStencil (CreateDesc.bDepthStencil) , bAlias (false) , bMultisampleRenderbuffer(CreateDesc.bMultisampleRenderbuffer)
426 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLCreateTextureTime)
428 Если (bCanCreateAsEvicted)
430   Записывает в EvictionParamsPtr значение MakeUnique<FTextureEvictionParams>(CreateDesc.NumMips)
433 Вызывает UpdateTextureStats(this, true)
435 Вызывает PixelBuffers.AddZeroed(CreateDesc.NumMips * (bCubemap ? 6 : 1) * GetEffectiveSizeZ())
```

<a id="sym-1508605"></a>

## FOpenGLTexture::~FOpenGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 438 · function

```
FOpenGLTexture::~FOpenGLTexture()
```

AST · строки 438–451

```
440 Вызывает VERIFY_GL_SCOPE()
442 Вызывает FTextureEvictionLRU::Get().Remove(this)
444 Если (!bCanCreateAsEvicted)
446   Вызывает ReleaseOpenGLFramebuffers(this)
449 Вызывает DeleteGLResource()
450 Вызывает UpdateTextureStats(this, false)
```

<a id="sym-1508606"></a>

## FOpenGLTexture::Initialize

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 453 · function

```
void FOpenGLTexture::Initialize(FRHICommandListBase & RHICmdList)
```

AST · строки 453–459

```
455 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { FOpenGLDynamicRHI::Get().InitializeGLTexture(this, nullptr, 0); })
```

<a id="sym-1508607"></a>

## FOpenGLTexture::Initialize::__anonb44200490302

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 456 · function

```
FOpenGLTexture::Initialize::__anonb44200490302(FRHICommandListBase&)
```

Лямбда AST · строки 456–458

```
455 Захват лямбды — [this]
457 Вызывает FOpenGLDynamicRHI::Get().InitializeGLTexture(this, nullptr, 0)
```

<a id="sym-1508608"></a>

## FOpenGLTexture::DeleteGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 461 · function

```
void FOpenGLTexture::DeleteGLResource()
```

AST · строки 461–505

```
463 Вызывает VERIFY_GL_SCOPE()
464 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLDeleteGLTextureTime)
466 Ветка препроцессора — #if PLATFORM_ANDROID
467   Если (HardwareBufferImage != nullptr)
469     Вызывает eglDestroyImageKHR_p(eglGetCurrentDisplay(), HardwareBufferImage)
473 Если (Resource != 0)
475   Выбор ветви — switch (Target)
477     Ветка GL_TEXTURE_2D
478     Ветка GL_TEXTURE_2D_MULTISAMPLE
479     Ветка GL_TEXTURE_3D
480     Ветка GL_TEXTURE_CUBE_MAP
481     Ветка GL_TEXTURE_2D_ARRAY
482     Ветка GL_TEXTURE_CUBE_MAP_ARRAY
483     Ветка GL_TEXTURE_EXTERNAL_OES
484       Вызывает FOpenGLDynamicRHI::Get().InvalidateTextureResourceInCache(Resource)
485       Если (!bAlias)
487         Вызывает FOpenGL::DeleteTextures(1, &Resource)
489       Выходит из ближайшего цикла или switch — break;
491     Ветка GL_RENDERBUFFER
492       Если (!bAlias)
494         Вызывает glDeleteRenderbuffers(1, &Resource)
496       Выходит из ближайшего цикла или switch — break;
498     Ветка default
499       Вызывает checkNoEntry()
500       Выходит из ближайшего цикла или switch — break;
504 Записывает в Resource значение GL_NONE
```

<a id="sym-1508609"></a>

## IsAstcLdrRGBAFormat

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 507 · function

```
bool IsAstcLdrRGBAFormat(GLenum Format)
```

AST · строки 507–510

```
509 Возвращает Format >= GL_COMPRESSED_RGBA_ASTC_4x4_KHR && Format <= GL_COMPRESSED_RGBA_ASTC_12x12_KHR
```

<a id="sym-1508610"></a>

## FOpenGLDynamicRHI::InitializeGLTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 515 · function

```
void FOpenGLDynamicRHI::InitializeGLTexture(FOpenGLTexture * Texture,const void * BulkDataPtr,uint64 BulkDataSize)
```

AST · строки 515–574

```
517 Вызывает VERIFY_GL_SCOPE()
519 Если (EnumHasAnyFlags(Texture->GetDesc().Flags, TexCreate_Presentable))
520   Завершает вызов без значения
523 Объявляет — GLuint TextureID;
524 Если (Texture->bMultisampleRenderbuffer)
526   Вызывает check(Texture->Target == GL_RENDERBUFFER)
527   Вызывает glGenRenderbuffers(1, &TextureID)
529 Иначе
531   Вызывает check(Texture->Target != GL_RENDERBUFFER)
532   Вызывает glGenTextures(1, &TextureID)
534 Вызывает Texture->SetResource(TextureID)
536 Если (!Texture->IsEvicted())
538   Вызывает InitializeGLTextureInternal(Texture, BulkDataPtr, BulkDataSize)
540 Иначе
543   Операция — GTotalTexStorageSkipped++
545   Объявляет — EPixelFormat PixelFormat = Texture->GetFormat();
546   Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
547   Объявляет — bool bIsCompressed = GLFormat.bCompressed;
548   Обновляет GTotalCompressedTexStorageSkipped операцией += с bIsCompressed ? 1 : 0
550   Если (BulkDataPtr)
552     Вызывает check(!GLFormat.bCompressed)
553     Объявляет — const uint32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
554     Объявляет — const uint32 BlockSizeY = GPixelFormats[PixelFormat].BlockSizeY;
556     Объявляет — uint8* Data = (uint8*)BulkDataPtr;
557     Объявляет — uint32 MipOffset = 0;
559     Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
562     Цикл — for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; MipIndex++)
564       Объявляет — uint32 NumBlocksX = AlignArbitrary(FMath::Max<uint32>(1, (Desc.Extent.X >> MipIndex)), BlockSizeX) / BlockSizeX;
565       Объявляет — uint32 NumBlocksY = AlignArbitrary(FMath::Max<uint32>(1, (Desc.Extent.Y >> MipIndex)), BlockSizeY) / BlockSizeY;
566       Объявляет — uint32 NumLayers = FMath::Max<uint32>(1, Desc.ArraySize);
567       Объявляет — uint32 MipDataSize = NumBlocksX * NumBlocksY * NumLayers * GPixelFormats[PixelFormat].BlockBytes;
569       Вызывает Texture->EvictionParamsPtr->SetMipData(MipIndex, &Data[MipOffset], MipDataSize)
570       Обновляет MipOffset операцией += с MipDataSize
```

<a id="sym-1508611"></a>

## FOpenGLDynamicRHI::InitializeGLTextureInternal

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 576 · function

```
void FOpenGLDynamicRHI::InitializeGLTextureInternal(FOpenGLTexture * Texture,void const * BulkDataPtr,uint64 BulkDataSize)
```

AST с фрагментами · строки 576–822

```
578 Вызывает VERIFY_GL_SCOPE()
580 Объявляет — GLuint const TextureID = Texture->GetRawResourceName();
582 Объявляет — const FRHITextureDesc& Desc = Texture->GetDesc();
583 Объявляет — const GLenum Target = Texture->Target;
585 Объявляет — const bool bSRGB = EnumHasAnyFlags(Desc.Flags, TexCreate_SRGB);
586 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[Desc.Format];
587 Если (GLFormat.InternalFormat[bSRGB] == GL_NONE)
589   Вызывает UE_LOGF(LogRHI, Fatal,"Texture format '%ls' not supported (sRGB=%d).", GPixelFormats[Desc.Format].Name, bSRGB)
592 Объявляет — const bool bMultiviewMSAADepthTarget = (Texture->bDepthStencil && Desc.NumSamples > 1 && Desc.Dimension == ETextureDimension::Texture2DArray);
595 Вызывает CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
597 Объявляет — bool bAllocatedStorage = false;
598 Если (Texture->bMultisampleRenderbuffer)
600   Вызывает check(Texture->IsMultisampled())
601   Вызывает check(Target == GL_RENDERBUFFER)
604 Иначе
607   Вызывает CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Target, TextureID, 0, Desc.NumMips)
609   Если ((GLFormat.bBGRA && !EnumHasAnyFlags(Desc.Flags, TexCreate_RenderTargetable)) #if !PLATFORM_ANDROID || (GLFormat.InternalFormat[0] == GL_RGB5_A1) #endif )
615     Вызывает glTexParameteri(Target, GL_TEXTURE_SWIZZLE_R, GL_BLUE)
616     Вызывает glTexParameteri(Target, GL_TEXTURE_SWIZZLE_B, GL_RED)
619   Если (!Texture->IsMultisampled())
621     Если (Target == GL_TEXTURE_EXTERNAL_OES || !FMath::IsPowerOfTwo(Desc.Extent.X) || !FMath::IsPowerOfTwo(Desc.Extent.Y))
623       Вызывает glTexParameteri(Target, GL_TEXTURE_WRAP_S, GL_CLAMP_TO_EDGE)
624       Вызывает glTexParameteri(Target, GL_TEXTURE_WRAP_T, GL_CLAMP_TO_EDGE)
625       Если (FOpenGL::SupportsTexture3D())
627         Вызывает glTexParameteri(Target, GL_TEXTURE_WRAP_R, GL_CLAMP_TO_EDGE)
630     Иначе
632       Вызывает glTexParameteri(Target, GL_TEXTURE_WRAP_S, GL_REPEAT)
633       Вызывает glTexParameteri(Target, GL_TEXTURE_WRAP_T, GL_REPEAT)
634       Если (FOpenGL::SupportsTexture3D())
636         Вызывает glTexParameteri(Target, GL_TEXTURE_WRAP_R, GL_REPEAT)
640     Вызывает glTexParameteri(Target, GL_TEXTURE_MAG_FILTER, GL_NEAREST)
641     Вызывает glTexParameteri(Target, GL_TEXTURE_MIN_FILTER, Desc.NumMips > 1 ? GL_NEAREST_MIPMAP_NEAREST : GL_NEAREST)
643     Если (FOpenGL::SupportsTextureFilterAnisotropic())
645       Вызывает glTexParameteri(Target, GL_TEXTURE_MAX_ANISOTROPY_EXT, 1)
649   Вызывает glTexParameteri(Target, GL_TEXTURE_BASE_LEVEL, 0)
651   Вызывает TextureMipLimits.Add(TextureID, TPair<GLenum, GLenum>(0, Desc.NumMips - 1))
653   Если (FOpenGL::SupportsASTCDecodeMode())
655     Если (IsAstcLdrRGBAFormat(GLFormat.InternalFormat[bSRGB]))
657       Вызывает glTexParameteri(Target, TEXTURE_ASTC_DECODE_PRECISION_EXT, GL_RGBA8)
661   Если (Target != GL_TEXTURE_EXTERNAL_OES)
663     Операция — using TEnumerationCallback = TFunctionRef<bool(GLenum Target, FUintVector3 Extent, uint32 MipIndex, uint32 ArraySlice, const void* MipSliceData, uint64 MipSliceSize)>;
665     Объявляет — auto EnumerateSubresources = [&](void const* Data, TEnumerationCallback&& Callback) { FScopedPackAlignment PackAlignment; const FPixelFormatInfo& PixelFormat = GPixelFormats[Desc.Format]; for (uint32 ArraySlice = 0; ArraySlice < Desc.ArraySize; ++ArraySlice) { for (uint32 FaceIndex = 0; FaceIndex < (Desc.IsTextureCube() ? 6u : 1u); ++FaceIndex) { for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; ++MipIndex) { uint64 SubresourceStride{}; uint64 SubresourceSize{}; uint64 ResourceOffset = UE::RHITextureUtils::CalculateSubresourceOffset(Desc, FaceIndex, ArraySlice, MipIndex, SubresourceStride, SubresourceSize); const uint64 MipSize = SubresourceSize; const FUintVector3 BlockCounts = UE::RHITextureUtils::CalculateMipBlockCounts(Desc, MipIndex); const FUintVector3 MipExtents = FUintVector3(BlockCounts.X * PixelFormat.BlockSizeX, BlockCounts.Y * PixelFormat.BlockSizeY, BlockCounts.Z * PixelFormat.BlockSizeZ); const GLenum CurrentTarget = Target == GL_TEXTURE_CUBE_MAP ? GL_TEXTURE_CUBE_MAP_POSITIVE_X + FaceIndex : Target; if (!Callback(CurrentTarget, MipExtents, MipIndex, ArraySlice, reinterpret_cast<const uint8*>(Data) + ResourceOffset, MipSize)) { return; } } } } };
699     Выбор ветви — switch (Target)
701       Ветка default
701         Вызывает checkNoEntry()
702       Ветка GL_RENDERBUFFER
703       Ветка GL_TEXTURE_2D
704       Ветка GL_TEXTURE_CUBE_MAP
707         Вызывает FOpenGL::TexStorage2D(Target, Desc.NumMips, GLFormat.InternalFormat[bSRGB], Desc.Extent.X, Desc.Extent.Y, GLFormat.Format, GLFormat.Type, Desc.Flags)
710         Записывает в bAllocatedStorage значение true
712         Если (BulkDataPtr)
714           Вызывает EnumerateSubresources(BulkDataPtr, [&](GLenum CurrentTarget, FUintVector3 MipExtent, uint32 MipIndex, uint32 ArraySlice, void const* MipSliceData, uint32 MipSliceSize) { if (GLFormat.bCompressed) { glCompressedTexSubImage2D( CurrentTarget, MipIndex, 0, 0, // X/Y offset MipExtent.X, MipExtent.Y, GLFormat.Format, MipSliceSize, MipSliceData ); GL_CHECK(); } else { glTexSubImage2D( CurrentTarget, MipIndex, 0, 0, // X/Y offset MipExtent.X, MipExtent.Y, GLFormat.Format, GLFormat.Type, MipSliceData ); GL_CHECK(); } return true; })
747         Выходит из ближайшего цикла или switch — break;
749       Ветка GL_TEXTURE_2D_ARRAY
750       Ветка GL_TEXTURE_CUBE_MAP_ARRAY
751       Ветка GL_TEXTURE_3D
753         Записывает в bAllocatedStorage значение true
755         Объявляет — const uint32 SizeZ = Target == GL_TEXTURE_3D ? Desc.Depth : Target == GL_TEXTURE_CUBE_MAP_ARRAY ? Desc.ArraySize * 6 : Desc.ArraySize;
760         Вызывает FOpenGL::TexStorage3D(Target, Desc.NumMips, GLFormat.InternalFormat[bSRGB], Desc.Extent.X, Desc.Extent.Y, SizeZ, GLFormat.Format, GLFormat.Type)
763         Если (BulkDataPtr)
765           Вызывает EnumerateSubresources(BulkDataPtr, [&](GLenum CurrentTarget, FUintVector3 MipExtent, uint32 MipIndex, uint32 ArraySlice, void const* MipSliceData, uint32 MipSliceSize) { if (GLFormat.bCompressed) { glCompressedTexSubImage3D( CurrentTarget, MipIndex, 0, 0, ArraySlice, // X/Y/Z offset MipExtent.X, MipExtent.Y, MipExtent.Z, GLFormat.Format, MipSliceSize, MipSliceData ); GL_CHECK(); } else { glTexSubImage3D( CurrentTarget, MipIndex, 0, 0, ArraySlice, // X/Y/Z offset MipExtent.X, MipExtent.Y, MipExtent.Z, GLFormat.Format, GLFormat.Type, MipSliceData ); GL_CHECK(); } return true; })
798         Выходит из ближайшего цикла или switch — break;
800       Ветка GL_TEXTURE_2D_MULTISAMPLE
802         Вызывает checkf(BulkDataPtr == nullptr, TEXT("Multisample textures cannot be created with initial bulk data."))
805         Объявляет — const int32 NumSamples = Texture->GetDesc().NumSamples;
806         Объявляет — const bool FixedSampleLocations = true;
807         Вызывает FOpenGL::TexStorage2DMultisample(Target, NumSamples, GLFormat.InternalFormat[bSRGB], Desc.Extent.X, Desc.Extent.Y, FixedSampleLocations)
808         Записывает в bAllocatedStorage значение true
810         Выходит из ближайшего цикла или switch — break;
817 Вызывает Texture->SetAllocatedStorage(bAllocatedStorage)
```

<a id="sym-1508612"></a>

## FOpenGLDynamicRHI::InitializeGLTextureInternal::__anonb44200490402

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 666 · function

```
FOpenGLDynamicRHI::InitializeGLTextureInternal::__anonb44200490402(void const* Data, TEnumerationCallback&& Callback)
```

Лямбда AST · строки 666–696

```
665 Захват лямбды — [&]
667 Объявляет — FScopedPackAlignment PackAlignment;
669 Объявляет — const FPixelFormatInfo& PixelFormat = GPixelFormats[Desc.Format];
671 Цикл — for (uint32 ArraySlice = 0; ArraySlice < Desc.ArraySize; ++ArraySlice)
673   Цикл — for (uint32 FaceIndex = 0; FaceIndex < (Desc.IsTextureCube() ? 6u : 1u); ++FaceIndex)
675     Цикл — for (uint32 MipIndex = 0; MipIndex < Desc.NumMips; ++MipIndex)
677       Объявляет — uint64 SubresourceStride{};
678       Объявляет — uint64 SubresourceSize{};
679       Объявляет — uint64 ResourceOffset = UE::RHITextureUtils::CalculateSubresourceOffset(Desc, FaceIndex, ArraySlice, MipIndex, SubresourceStride, SubresourceSize);
680       Объявляет — const uint64 MipSize = SubresourceSize;
682       Объявляет — const FUintVector3 BlockCounts = UE::RHITextureUtils::CalculateMipBlockCounts(Desc, MipIndex);
683       Объявляет — const FUintVector3 MipExtents = FUintVector3(BlockCounts.X * PixelFormat.BlockSizeX, BlockCounts.Y * PixelFormat.BlockSizeY, BlockCounts.Z * PixelFormat.BlockSizeZ);
685       Объявляет — const GLenum CurrentTarget = Target == GL_TEXTURE_CUBE_MAP ? GL_TEXTURE_CUBE_MAP_POSITIVE_X + FaceIndex : Target;
689       Если (!Callback(CurrentTarget, MipExtents, MipIndex, ArraySlice, reinterpret_cast<const uint8*>(Data) + ResourceOffset, MipSize))
691         Завершает вызов без значения
```

<a id="sym-1508613"></a>

## FOpenGLDynamicRHI::InitializeGLTextureInternal::__anonb44200490502

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 715 · function

```
FOpenGLDynamicRHI::InitializeGLTextureInternal::__anonb44200490502(GLenum CurrentTarget, FUintVector3 MipExtent, uint32 MipIndex, uint32 ArraySlice, void const* MipSliceData, uint32 MipSliceSize)
```

Лямбда AST · строки 715–744

```
714 Захват лямбды — [&]
716 Если (GLFormat.bCompressed)
718   Вызывает glCompressedTexSubImage2D( CurrentTarget, MipIndex, 0, 0, // X/Y offset MipExtent.X, MipExtent.Y, GLFormat.Format, MipSliceSize, MipSliceData )
727   Вызывает GL_CHECK()
729 Иначе
731   Вызывает glTexSubImage2D( CurrentTarget, MipIndex, 0, 0, // X/Y offset MipExtent.X, MipExtent.Y, GLFormat.Format, GLFormat.Type, MipSliceData )
740   Вызывает GL_CHECK()
743 Возвращает true
```

<a id="sym-1508614"></a>

## FOpenGLDynamicRHI::InitializeGLTextureInternal::__anonb44200490602

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 766 · function

```
FOpenGLDynamicRHI::InitializeGLTextureInternal::__anonb44200490602(GLenum CurrentTarget, FUintVector3 MipExtent, uint32 MipIndex, uint32 ArraySlice, void const* MipSliceData, uint32 MipSliceSize)
```

Лямбда AST · строки 766–795

```
765 Захват лямбды — [&]
767 Если (GLFormat.bCompressed)
769   Вызывает glCompressedTexSubImage3D( CurrentTarget, MipIndex, 0, 0, ArraySlice, // X/Y/Z offset MipExtent.X, MipExtent.Y, MipExtent.Z, GLFormat.Format, MipSliceSize, MipSliceData )
778   Вызывает GL_CHECK()
780 Иначе
782   Вызывает glTexSubImage3D( CurrentTarget, MipIndex, 0, 0, ArraySlice, // X/Y/Z offset MipExtent.X, MipExtent.Y, MipExtent.Z, GLFormat.Format, GLFormat.Type, MipSliceData )
791   Вызывает GL_CHECK()
794 Возвращает true
```

<a id="sym-1508615"></a>

## FOpenGLDynamicRHI::ResolveTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 825 · function

```
void FOpenGLDynamicRHI::ResolveTexture(FOpenGLTexture * Texture,uint32 MipIndex,uint32 ArrayIndex)
```

AST · строки 825–907

```
827 Вызывает VERIFY_GL_SCOPE()
828 Вызывает check(!Texture->GetTexture2D() || Texture->GetNumSamples() == 1)
831 Объявляет — EPixelFormat PixelFormat = Texture->GetFormat();
832 Объявляет — const uint32 BlockSizeX = GPixelFormats[PixelFormat].BlockSizeX;
833 Объявляет — const uint32 BlockSizeY = GPixelFormats[PixelFormat].BlockSizeY;
834 Объявляет — const uint32 BlockBytes = GPixelFormats[PixelFormat].BlockBytes;
835 Объявляет — const uint32 MipSizeX = FMath::Max(Texture->GetSizeX() >> MipIndex, BlockSizeX);
836 Объявляет — const uint32 MipSizeY = FMath::Max(Texture->GetSizeY() >> MipIndex, BlockSizeY);
837 Объявляет — uint32 NumBlocksX = (MipSizeX + BlockSizeX - 1) / BlockSizeX;
838 Объявляет — uint32 NumBlocksY = (MipSizeY + BlockSizeY - 1) / BlockSizeY;
839 Объявляет — const uint32 MipBytes = NumBlocksX * NumBlocksY * BlockBytes;
841 Объявляет — const int32 BufferIndex = MipIndex * (Texture->bCubemap ? 6 : 1) * Texture->GetEffectiveSizeZ() + ArrayIndex;
844 Если (!IsValidRef(Texture->PixelBuffers[BufferIndex]))
846   Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("PixelBuffer"), MipBytes, 0, EBufferUsageFlags::Dynamic);
849   Записывает в Texture->PixelBuffers[BufferIndex] значение new FOpenGLPixelBuffer(nullptr, GL_PIXEL_UNPACK_BUFFER, CreateDesc, nullptr)
852 Объявляет — TRefCountPtr<FOpenGLPixelBuffer> PixelBuffer = Texture->PixelBuffers[BufferIndex];
853 Вызывает check(PixelBuffer->GetSize() == MipBytes)
854 Вызывает check(!PixelBuffer->IsLocked())
859 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
860 Объявляет — const bool bSRGB = EnumHasAnyFlags(Texture->GetFlags(), TexCreate_SRGB);
863 Вызывает CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Texture->Target, Texture->GetResource(), -1, Texture->GetNumMips())
865 Вызывает glBindBuffer( GL_PIXEL_PACK_BUFFER, PixelBuffer->Resource )
868 Если (Texture->GetDesc().IsTextureArray() || Texture->GetDesc().IsTexture3D())
872   Вызывает check(0)
874 Иначе
876   Если (GLFormat.bCompressed)
878     Вызывает FOpenGL::GetCompressedTexImage( Texture->bCubemap ? GL_TEXTURE_CUBE_MAP_POSITIVE_X + ArrayIndex : Texture->Target, MipIndex, 0)
885   Иначе
888     Объявляет — GLuint SourceFramebuffer = GetOpenGLFramebuffer(1, &Texture, (Texture->bCubemap ? &ArrayIndex : nullptr), &MipIndex, nullptr);
890     Вызывает glBindFramebuffer(UGL_READ_FRAMEBUFFER, SourceFramebuffer)
891     Вызывает FOpenGL::ReadBuffer(GL_COLOR_ATTACHMENT0)
893     Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 1)
894     Вызывает glReadPixels(0, 0, MipSizeX, MipSizeY, GLFormat.Format, GLFormat.Type, 0)
895     Вызывает glPixelStorei(GL_PACK_ALIGNMENT, 4)
897     Записывает в ContextState.Framebuffer значение (GLuint)-1
902 Вызывает glBindBuffer(GL_PIXEL_PACK_BUFFER, 0)
```

<a id="sym-1508616"></a>

## FOpenGLTexture::GetLockSize

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 909 · function

```
uint32 FOpenGLTexture::GetLockSize(uint32 InMipIndex,EResourceLockMode LockMode,uint32 & DestStride)
```

AST · строки 909–917

```
911 Вызывает check(LockMode != EResourceLockMode::RLM_WriteOnly_NoOverwrite)
912 Объявляет — uint64 LargerStride{};
913 Объявляет — const uint64 MipSize = UE::RHITextureUtils::CalculateTextureMipSize(GetDesc(), InMipIndex, LargerStride);
915 Записывает в DestStride значение static_cast<uint32>(LargerStride)
916 Возвращает MipSize
```

<a id="sym-1508617"></a>

## FOpenGLTexture::FillGLTextureImage

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 919 · function

```
void FOpenGLTexture::FillGLTextureImage(const FOpenGLTextureFormat & GLFormat,bool bSRGB,uint32 MipIndex,uint32 ArrayIndex,const FUintVector3 & MipExtents,const void * BufferOrPBOOffset,size_t ImageSize)
```

AST · строки 919–1007

```
921 Объявляет — FScopedPackAlignment PackAlignment;
923 Если (GetDesc().IsTextureArray() || GetDesc().IsTexture3D())
925   Объявляет — const GLsizei Depth = 1;
927   Если (GLFormat.bCompressed)
929     Вызывает FOpenGL::CompressedTexSubImage3D( Target, MipIndex, 0, 0, ArrayIndex, MipExtents.X, MipExtents.Y, Depth, GLFormat.InternalFormat[bSRGB], ImageSize, BufferOrPBOOffset )
938     Вызывает GL_CHECK()
940   Иначе
942     Вызывает check(FOpenGL::SupportsTexture3D())
943     Вызывает FOpenGL::TexSubImage3D( Target, MipIndex, 0, 0, ArrayIndex, MipExtents.X, MipExtents.Y, Depth, GLFormat.Format, GLFormat.Type, BufferOrPBOOffset )
952     Вызывает GL_CHECK()
955 Иначе
957   Объявляет — const GLenum ActualTarget = bCubemap ? GL_TEXTURE_CUBE_MAP_POSITIVE_X + ArrayIndex : Target;
959   Если (GLFormat.bCompressed)
961     Если (GetAllocatedStorageForMip(MipIndex, ArrayIndex))
963       Вызывает glCompressedTexSubImage2D( ActualTarget, MipIndex, 0, 0, MipExtents.X, MipExtents.Y, GLFormat.InternalFormat[bSRGB], ImageSize, BufferOrPBOOffset )
972       Вызывает GL_CHECK()
974     Иначе
976       Вызывает glCompressedTexImage2D( ActualTarget, MipIndex, GLFormat.InternalFormat[bSRGB], MipExtents.X, MipExtents.Y, 0, ImageSize, BufferOrPBOOffset )
985       Вызывает GL_CHECK()
987       Вызывает SetAllocatedStorageForMip(MipIndex, ArrayIndex)
990   Иначе
993     Вызывает check(GetAllocatedStorageForMip(MipIndex, ArrayIndex) == true)
995     Вызывает glTexSubImage2D( ActualTarget, MipIndex, 0, 0, MipExtents.X, MipExtents.Y, GLFormat.Format, GLFormat.Type, BufferOrPBOOffset )
1004     Вызывает GL_CHECK()
```

<a id="sym-1508618"></a>

## FOpenGLTexture::Lock

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1009 · function

```
void * FOpenGLTexture::Lock(uint32 InMipIndex,uint32 ArrayIndex,EResourceLockMode LockMode,uint32 & DestStride)
```

AST · строки 1009–1066

```
1011 Вызывает VERIFY_GL_SCOPE()
1012 Вызывает check(!GetTexture2D() || GetNumSamples() == 1)
1014 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLLockTextureTime)
1016 Объявляет — const uint32 MipBytes = GetLockSize(InMipIndex, LockMode, DestStride);
1018 Вызывает check(!IsEvicted() || ArrayIndex==0)
1019 Объявляет — void* result = NULL;
1021 Объявляет — const int32 BufferIndex = InMipIndex * (bCubemap ? 6 : 1) * this->GetEffectiveSizeZ() + ArrayIndex;
1022 Объявляет — EPixelFormat PixelFormat = this->GetFormat();
1025 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
1026 Если (IsEvicted())
1028   Вызывает check(ArrayIndex == 0)
1029   Вызывает EvictionParamsPtr->SetMipData(InMipIndex, nullptr, MipBytes)
1030   Возвращает EvictionParamsPtr->MipImageData[InMipIndex].GetData()
1032 Иначе
1034   Если (LockMode != RLM_ReadOnly)
1037     Вызывает RemoveEvictionData()
1041   Объявляет — bool bBufferExists = true;
1042   Если (!IsValidRef(PixelBuffers[BufferIndex]))
1044     Записывает в bBufferExists значение false
1045     Объявляет — const FRHIBufferCreateDesc CreateDesc = FRHIBufferCreateDesc::Create(TEXT("PixelBuffer"), MipBytes, 0, EBufferUsageFlags::Dynamic);
1047     Записывает в PixelBuffers[BufferIndex] значение new FOpenGLPixelBuffer(nullptr, GL_PIXEL_UNPACK_BUFFER, CreateDesc, nullptr)
1050   Объявляет — TRefCountPtr<FOpenGLPixelBuffer> PixelBuffer = PixelBuffers[BufferIndex];
1051   Вызывает check(PixelBuffer->GetSize() == MipBytes)
1052   Вызывает check(!PixelBuffer->IsLocked())
1055   Объявляет — const bool bCPUTexResolved = bBufferExists && EnumHasAnyFlags(this->GetFlags(), TexCreate_CPUReadback) && !EnumHasAnyFlags(this->GetFlags(), TexCreate_RenderTargetable|TexCreate_DepthStencilTargetable);
1057   Если (LockMode != RLM_WriteOnly && !bCPUTexResolved)
1059     Вызывает FOpenGLDynamicRHI::Get().ResolveTexture(this, InMipIndex, ArrayIndex)
1062   Записывает в result значение PixelBuffer->Lock(0, PixelBuffer->GetSize(), LockMode == RLM_ReadOnly, LockMode != RLM_ReadOnly)
1065 Возвращает result
```

<a id="sym-1508619"></a>

## HalfFloatToFloatInteger

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1069 · function

```
uint32 HalfFloatToFloatInteger(uint16 HalfFloat)
```

AST · строки 1069–1105

```
1071 Объявляет — uint32 Sign = (HalfFloat >> 15) & 0x00000001;
1072 Объявляет — uint32 Exponent = (HalfFloat >> 10) & 0x0000001f;
1073 Объявляет — uint32 Mantiss = HalfFloat & 0x000003ff;
1075 Если (Exponent == 0)
1077   Если (Mantiss == 0)
1079     Возвращает Sign << 31
1081   Иначе
1083     Цикл с условием — while ((Mantiss & 0x00000400) == 0)
1085       Обновляет Mantiss операцией <<= с 1
1086       Обновляет Exponent операцией -= с 1
1089     Обновляет Exponent операцией += с 1
1090     Обновляет Mantiss операцией &= с ~0x00000400
1093 Иначе
1093   Если (Exponent == 31)
1095     Если (Mantiss == 0)
1096       Возвращает (Sign << 31) | 0x7f800000
1097     Иначе
1098       Возвращает (Sign << 31) | 0x7f800000 | (Mantiss << 13)
1101 Записывает в Exponent значение Exponent + (127 - 15)
1102 Записывает в Mantiss значение Mantiss << 13
1104 Возвращает (Sign << 31) | (Exponent << 23) | Mantiss
```

<a id="sym-1508620"></a>

## HalfFloatToFloat

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1107 · function

```
float HalfFloatToFloat(uint16 HalfFloat)
```

AST · строки 1107–1117

```
1109 Объявляет — union { float F; uint32 I; } Convert;
1115 Записывает в Convert.I значение HalfFloatToFloatInteger(HalfFloat)
1116 Возвращает Convert.F
```

<a id="sym-1508621"></a>

## FOpenGLTexture::Unlock

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1119 · function

```
void FOpenGLTexture::Unlock(uint32 MipIndex,uint32 ArrayIndex)
```

AST · строки 1119–1228

```
1121 Вызывает VERIFY_GL_SCOPE()
1122 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLUnlockTextureTime)
1124 Если (IsEvicted())
1127   Вызывает check(ArrayIndex == 0)
1129   Вызывает ensure(MipIndex < (uint32)EvictionParamsPtr->MipImageData.Num() && EvictionParamsPtr->MipImageData[MipIndex].Num())
1130   Завершает вызов без значения
1133 Объявляет — const int32 BufferIndex = MipIndex * (bCubemap ? 6 : 1) * this->GetEffectiveSizeZ() + ArrayIndex;
1134 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[this->GetFormat()];
1135 Объявляет — const bool bSRGB = EnumHasAnyFlags(this->GetFlags(), TexCreate_SRGB);
1137 Вызывает check(BufferIndex < PixelBuffers.Num())
1138 Объявляет — TRefCountPtr<FOpenGLPixelBuffer> PixelBuffer = PixelBuffers[BufferIndex];
1140 Вызывает check(IsValidRef(PixelBuffer))
1142 Ветка препроцессора — #if PLATFORM_ANDROID
1144   Если (this->GetFormat() == PF_FloatRGBA && GLFormat.Type == GL_UNSIGNED_BYTE)
1146     Вызывает UE_LOGF(LogRHI, Warning, "Converting texture from PF_FloatRGBA to RGBA8!  Only supported for limited cases of 0.0 to 1.0 values (clamped)")
1150     Вызывает check(this->GetSizeZ() == 0)
1153     Вызывает FOpenGLDynamicRHI::Get().CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Target, GetResource(), -1, this->GetNumMips())
1155     Вызывает FOpenGLDynamicRHI::Get().CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
1158     Объявляет — uint16* floatData = (uint16*)PixelBuffer->GetLockedBuffer();
1159     Объявляет — int32 texWidth = FMath::Max<uint32>(1, (this->GetSizeX() >> MipIndex));
1160     Объявляет — int32 texHeight = FMath::Max<uint32>(1, (this->GetSizeY() >> MipIndex));
1163     Объявляет — int nValues = texWidth * texHeight * 4;
1164     Объявляет — uint8* rgbaData = (uint8*)FMemory::Malloc(nValues);
1167     Объявляет — uint8* outPtr = rgbaData;
1168     Цикл с условием — while (nValues--)
1170       Объявляет — int32 pixelValue = (int32)(HalfFloatToFloat(*floatData++) * 255.0f);
1171       Записывает в *outPtr++ значение (uint8)(pixelValue < 0 ? 0 : (pixelValue < 256 ? pixelValue : 255))
1176     Вызывает check(GetAllocatedStorageForMip(MipIndex, ArrayIndex) == true)
1177     Вызывает glTexSubImage2D( bCubemap ? GL_TEXTURE_CUBE_MAP_POSITIVE_X + ArrayIndex : Target, MipIndex, 0, 0, texWidth, texHeight, GLFormat.Format, GLFormat.Type, rgbaData)
1189     Вызывает FMemory::Free(rgbaData)
1192     Вызывает PixelBuffer->Unlock()
1198     Вызывает FOpenGLDynamicRHI::Get().CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
1200     Завершает вызов без значения
1205 Вызывает check(IsValidRef(PixelBuffers[BufferIndex]))
1207 Вызывает PixelBuffer->Unlock()
1210 Если (!PixelBuffer->IsLockReadOnly())
1213   Вызывает FOpenGLDynamicRHI::Get().CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Target, GetResource(), -1, this->GetNumMips())
1215   Объявляет — const FUintVector3 MipExtents = UE::RHITextureUtils::CalculateMipExtents(GetDesc(), MipIndex);
1217   Вызывает FillGLTextureImage(GLFormat, bSRGB, MipIndex, ArrayIndex, MipExtents, nullptr, PixelBuffer->GetSize())
1221 Записывает в PixelBuffers[BufferIndex] значение NULL
1227 Вызывает FOpenGLDynamicRHI::Get().CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
```

<a id="sym-1508622"></a>

## FOpenGLTexture::RestoreEvictedGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1243 · function

```
void FOpenGLTexture::RestoreEvictedGLResource(bool bAttemptToRetainMips)
```

AST · строки 1243–1308

```
1247 Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLRestoreEvictedTextureTime)
1249 Вызывает check(!EvictionParamsPtr->bHasRestored)
1250 Записывает в EvictionParamsPtr->bHasRestored значение true
1252 Объявляет — const FClearValueBinding ClearBinding = this->GetClearBinding();
1253 Вызывает FOpenGLDynamicRHI::Get().InitializeGLTextureInternal(this, nullptr, 0)
1255 Объявляет — EPixelFormat PixelFormat = this->GetFormat();
1256 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
1257 Объявляет — const bool bSRGB = EnumHasAnyFlags(this->GetFlags(), TexCreate_SRGB);
1258 Вызывает checkf(EvictionParamsPtr->MipImageData.Num() == this->GetNumMips(), TEXT("EvictionParamsPtr->MipImageData.Num() =%d, this->GetNumMips() = %d"), EvictionParamsPtr->MipImageData.Num(), this->GetNumMips())
1260 Вызывает FOpenGLDynamicRHI::Get().CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
1262 Цикл — for (int32 MipIndex = EvictionParamsPtr->MipImageData.Num() - 1; MipIndex >= 0; MipIndex--)
1264   Объявляет — TConstArrayView<uint8> MipMem = EvictionParamsPtr->MipImageData[MipIndex];
1265   Если (MipMem.Num())
1267     Объявляет — const FUintVector3 MipExtents = UE::RHITextureUtils::CalculateMipExtents(GetDesc(), MipIndex);
1269     Вызывает FillGLTextureImage(GLFormat, bSRGB, MipIndex, 0, MipExtents, MipMem.GetData(), MipMem.Num())
1274 Объявляет — uint32 DeferTextureCreationKeepLowerMipCount = (uint32)(GOGLDeferTextureCreationKeepLowerMipCount >= 0 ? GOGLDeferTextureCreationKeepLowerMipCount : UTexture::GetStaticMinTextureResidentMipCount());
1276 Объявляет — uint32 RetainMips = bAttemptToRetainMips && EnumHasAnyFlags(this->GetFlags(), TexCreate_Streamable) && this->GetNumMips() > 1 && !bAlias ? DeferTextureCreationKeepLowerMipCount : 0;
1281 Вызывает EvictionParamsPtr->ReleaseMipData(RetainMips)
1283 Если (CanBeEvicted())
1285   Если (FTextureEvictionLRU::Get().Add(this) == false)
1288     Вызывает EvictionParamsPtr->ReleaseMipData(0)
1292 Ветка препроцессора — #if GLDEBUG_LABELS_ENABLED
1293   Если (FAnsiString& TextureDebugName = EvictionParamsPtr->GetDebugLabelName(); TextureDebugName.Len())
1295     Вызывает SetOpenGLResourceName(this, *TextureDebugName)
1296     Если (RetainMips == 0)
1298       Вызывает TextureDebugName.Empty()
1303 Обновляет GTotalEvictedMipMemDuplicated операцией += с EvictionParamsPtr->GetTotalAllocated()
```

<a id="sym-1508623"></a>

## FOpenGLTexture::TryEvictGLResource

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1310 · function

```
void FOpenGLTexture::TryEvictGLResource()
```

AST · строки 1310–1328

```
1312 Вызывает VERIFY_GL_SCOPE()
1313 Если (bCanCreateAsEvicted && EvictionParamsPtr->bHasRestored)
1315   Если (CanBeEvicted())
1317     Вызывает QUICK_SCOPE_CYCLE_COUNTER(STAT_OpenGLTryEvictGLResource)
1318     Вызывает DeleteGLResource()
1321     Записывает в EvictionParamsPtr->bHasRestored значение false
1322     Объявляет — const FClearValueBinding ClearBinding = this->GetClearBinding();
1324     Вызывает FOpenGLDynamicRHI::Get().InitializeGLTexture(this, nullptr, 0)
1325     Обновляет GTotalEvictedMipMemDuplicated операцией -= с EvictionParamsPtr->GetTotalAllocated()
```

<a id="sym-1508624"></a>

## FOpenGLTextureDesc::CanDeferTextureCreation

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1330 · function

```
bool FOpenGLTextureDesc::CanDeferTextureCreation()
```

AST · строки 1330–1357

```
1332 Объявляет — bool bCanDeferTextureCreation = CVarDeferTextureCreation.GetValueOnAnyThread() != 0;
1333 Ветка препроцессора — #if PLATFORM_ANDROID
1334   Объявляет — static bool bDeferTextureCreationConfigRulesChecked = false;
1335   Объявляет — static TOptional<bool> bConfigRulesCanDeferTextureCreation;
1336   Если (!bDeferTextureCreationConfigRulesChecked)
1338     Объявляет — const FString* ConfigRulesDeferOpenGLTextureCreationStr = FAndroidMisc::GetConfigRulesVariable(TEXT("DeferOpenGLTextureCreation"));
1339     Если (ConfigRulesDeferOpenGLTextureCreationStr)
1341       Записывает в bConfigRulesCanDeferTextureCreation значение ConfigRulesDeferOpenGLTextureCreationStr->Equals("true", ESearchCase::IgnoreCase)
1342       Вызывает UE_LOGF(LogRHI, Log, "OpenGL deferred texture creation, set by config rules: %d", (int)bConfigRulesCanDeferTextureCreation.GetValue())
1344     Иначе
1346       Вызывает UE_LOGF(LogRHI, Log, "OpenGL deferred texture creation, no config rule set: %d", (int)bCanDeferTextureCreation)
1348     Записывает в bDeferTextureCreationConfigRulesChecked значение true
1351   Если (bConfigRulesCanDeferTextureCreation.IsSet())
1353     Записывает в bCanDeferTextureCreation значение bConfigRulesCanDeferTextureCreation.GetValue()
1356 Возвращает bCanDeferTextureCreation
```

<a id="sym-1508625"></a>

## FOpenGLTexture::CanBeEvicted

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1359 · function

```
bool FOpenGLTexture::CanBeEvicted()
```

AST · строки 1359–1371

```
1361 Вызывает VERIFY_GL_SCOPE()
1362 Вызывает checkf(!bCanCreateAsEvicted || EvictionParamsPtr.IsValid(), TEXT("%p, bCanCreateAsEvicted %d, EvictionParamsPtr.IsValid() %d"), this, bCanCreateAsEvicted, EvictionParamsPtr.IsValid())
1365 Вызывает check(!bCanCreateAsEvicted || !bAlias || (EvictionParamsPtr->MipImageData.Num() == 0 && EvictionParamsPtr->MipImageData.Num() != this->GetNumMips()))
1368 Объявляет — bool bRet = bCanCreateAsEvicted && EvictionParamsPtr->MipImageData.Num() == this->GetNumMips() && EvictionParamsPtr->AreAllMipsPresent();
1370 Возвращает bRet
```

<a id="sym-1508626"></a>

## FOpenGLTexture::RemoveEvictionData

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1373 · function

```
void FOpenGLTexture::RemoveEvictionData()
```

AST · строки 1373–1383

```
1375 Если (EvictionParamsPtr.IsValid() && CanBeEvicted())
1378   Вызывает TryRestoreGLResource()
1380   Вызывает EvictionParamsPtr->ReleaseMipData(0)
1381   Вызывает FTextureEvictionLRU::Get().Remove(this)
```

<a id="sym-1508627"></a>

## CreateWritableTextureInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1389 · function

```
UE::RHICore::FDefaultLayoutTextureInitializer CreateWritableTextureInitializer(FRHICommandListBase & RHICmdList,FOpenGLTexture * Texture,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1389–1435

```
1391 Объявляет — const uint64 WritableMemorySize = UE::RHITextureUtils::CalculateTextureSize(CreateDesc);
1392 Объявляет — void* WritableMemory = FMemory::Malloc(WritableMemorySize, 16);
1396 Возвращает UE::RHICore::FDefaultLayoutTextureInitializer(RHICmdList, Texture, WritableMemory, WritableMemorySize, [Texture = TRefCountPtr<FOpenGLTexture>(Texture), WritableMemory = UE::RHICore::FInitializerScopedMemory(WritableMemory), WritableMemorySize](FRHICommandListBase& RHICmdList) mutable { RHICmdList.EnqueueLambda( [Texture, WritableMemory = MoveTemp(WritableMemory), WritableMemorySize](FRHICommandListBase& RHICmdList) { FOpenGLDynamicRHI::Get().InitializeGLTexture(Texture, nullptr, 0); const FRHITextureDesc& TextureDesc = Texture->GetDesc(); const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1; for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++) { for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++) { for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++) { uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize); check((Offset + SubresourceSize) <= WritableMemorySize); const uint32 GLArrayIndex = FaceIndex + ArrayIndex * FaceCount; uint32 DestStride = 0; void* DestinationMemory = Texture->Lock(MipIndex, GLArrayIndex, RLM_WriteOnly, DestStride); FMemory::Memcpy(DestinationMemory, reinterpret_cast<const uint8*>(WritableMemory.Pointer) + Offset, SubresourceSize); Texture->Unlock(MipIndex, GLArrayIndex); } } } } ); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); } )
```

<a id="sym-1508628"></a>

## CreateWritableTextureInitializer::__anonb44200490802

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1398 · function

```
CreateWritableTextureInitializer::__anonb44200490802(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1398–1433

```
1397 Захват лямбды — [Texture = TRefCountPtr<FOpenGLTexture>(Texture), WritableMemory = UE::RHICore::FInitializerScopedMemory(WritableMemory), WritableMemorySize]
1399 Вызывает RHICmdList.EnqueueLambda( [Texture, WritableMemory = MoveTemp(WritableMemory), WritableMemorySize](FRHICommandListBase& RHICmdList) { FOpenGLDynamicRHI::Get().InitializeGLTexture(Texture, nullptr, 0); const FRHITextureDesc& TextureDesc = Texture->GetDesc(); const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1; for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++) { for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++) { for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++) { uint64 SubresourceStride = 0; uint64 SubresourceSize = 0; const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize); check((Offset + SubresourceSize) <= WritableMemorySize); const uint32 GLArrayIndex = FaceIndex + ArrayIndex * FaceCount; uint32 DestStride = 0; void* DestinationMemory = Texture->Lock(MipIndex, GLArrayIndex, RLM_WriteOnly, DestStride); FMemory::Memcpy(DestinationMemory, reinterpret_cast<const uint8*>(WritableMemory.Pointer) + Offset, SubresourceSize); Texture->Unlock(MipIndex, GLArrayIndex); } } } } )
1432 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1508629"></a>

## CreateWritableTextureInitializer::__anonb44200490802::__anonb44200490902

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1401 · function

```
CreateWritableTextureInitializer::__anonb44200490802::__anonb44200490902(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1401–1429

```
1400 Захват лямбды — [Texture, WritableMemory = MoveTemp(WritableMemory), WritableMemorySize]
1402 Вызывает FOpenGLDynamicRHI::Get().InitializeGLTexture(Texture, nullptr, 0)
1404 Объявляет — const FRHITextureDesc& TextureDesc = Texture->GetDesc();
1405 Объявляет — const uint32 FaceCount = TextureDesc.IsTextureCube() ? 6 : 1;
1407 Цикл — for (uint32 FaceIndex = 0; FaceIndex < FaceCount; FaceIndex++)
1409   Цикл — for (uint32 ArrayIndex = 0; ArrayIndex < TextureDesc.ArraySize; ArrayIndex++)
1411     Цикл — for (uint32 MipIndex = 0; MipIndex < TextureDesc.NumMips; MipIndex++)
1413       Объявляет — uint64 SubresourceStride = 0;
1414       Объявляет — uint64 SubresourceSize = 0;
1415       Объявляет — const uint64 Offset = UE::RHITextureUtils::CalculateSubresourceOffset(TextureDesc, FaceIndex, ArrayIndex, MipIndex, SubresourceStride, SubresourceSize);
1417       Вызывает check((Offset + SubresourceSize) <= WritableMemorySize)
1419       Объявляет — const uint32 GLArrayIndex = FaceIndex + ArrayIndex * FaceCount;
1421       Объявляет — uint32 DestStride = 0;
1422       Объявляет — void* DestinationMemory = Texture->Lock(MipIndex, GLArrayIndex, RLM_WriteOnly, DestStride);
1424       Вызывает FMemory::Memcpy(DestinationMemory, reinterpret_cast<const uint8*>(WritableMemory.Pointer) + Offset, SubresourceSize)
1425       Вызывает Texture->Unlock(MipIndex, GLArrayIndex)
```

<a id="sym-1508630"></a>

## FOpenGLDynamicRHI::RHICreateTextureInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1437 · function

```
FRHITextureInitializer FOpenGLDynamicRHI::RHICreateTextureInitializer(FRHICommandListBase & RHICmdList,const FRHITextureCreateDesc & CreateDesc)
```

AST · строки 1437–1476

```
1439 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.OwnerName, ELLMTagSet::Assets)
1440 Вызывает LLM_SCOPE_DYNAMIC_STAT_OBJECTPATH_FNAME(CreateDesc.GetTraceClassName(), ELLMTagSet::AssetClasses)
1441 Вызывает UE_TRACE_METADATA_SCOPE_ASSET_FNAME(CreateDesc.DebugName, CreateDesc.GetTraceClassName(), CreateDesc.OwnerName)
1443 Объявляет — FOpenGLTexture* Texture = new FOpenGLTexture(CreateDesc);
1445 Если (CreateDesc.InitAction == ERHITextureInitAction::Default)
1447   Возвращает UE::RHICore::FBaseTextureInitializerImplementation(RHICmdList, Texture, [Texture = TRefCountPtr<FOpenGLTexture>(Texture)](FRHICommandListBase& RHICmdList) mutable { Texture->Initialize(RHICmdList); return TRefCountPtr<FRHITexture>(MoveTemp(Texture)); } )
1456 Если (CreateDesc.InitAction == ERHITextureInitAction::BulkData)
1458   Вызывает check(CreateDesc.BulkData)
1460   Объявляет — UE::RHICore::FDefaultLayoutTextureInitializer Initializer = CreateWritableTextureInitializer(RHICmdList, Texture, CreateDesc);
1461   Вызывает check(CreateDesc.BulkData->GetResourceBulkDataSize() <= Initializer.GetWritableSize())
1463   Вызывает FMemory::Memcpy(Initializer.GetWritableData(), CreateDesc.BulkData->GetResourceBulkData(), CreateDesc.BulkData->GetResourceBulkDataSize())
1465   Вызывает CreateDesc.BulkData->Discard()
1467   Возвращает MoveTemp(Initializer)
1470 Если (CreateDesc.InitAction == ERHITextureInitAction::Initializer)
1472   Возвращает CreateWritableTextureInitializer(RHICmdList, Texture, CreateDesc)
1475 Возвращает UE::RHICore::HandleUnknownTextureInitializerInitAction(RHICmdList, CreateDesc)
```

<a id="sym-1508631"></a>

## FOpenGLDynamicRHI::RHICreateTextureInitializer::__anonb44200490a02

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1449 · function

```
FOpenGLDynamicRHI::RHICreateTextureInitializer::__anonb44200490a02(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1449–1452

```
1448 Захват лямбды — [Texture = TRefCountPtr<FOpenGLTexture>(Texture)]
1450 Вызывает Texture->Initialize(RHICmdList)
1451 Возвращает TRefCountPtr<FRHITexture>(MoveTemp(Texture))
```

<a id="sym-1508632"></a>

## FOpenGLDynamicRHI::RHIAsyncCreateTexture2D

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1479 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHIAsyncCreateTexture2D(uint32 SizeX,uint32 SizeY,uint8 Format,uint32 NumMips,ETextureCreateFlags Flags,ERHIAccess InResourceState,void ** InitialMipData,uint32 NumInitialMips,const TCHAR * DebugName,FGraphEventRef & OutCompletionEvent)
```

AST · строки 1479–1483

```
1481 Вызывает check(0)
1482 Возвращает FTextureRHIRef()
```

<a id="sym-1508633"></a>

## FOpenGLDynamicRHI::RHIGenerateMips

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1486 · function

```
void FOpenGLDynamicRHI::RHIGenerateMips(FRHITexture * TextureRHI)
```

AST · строки 1486–1495

```
1488 Вызывает VERIFY_GL_SCOPE()
1490 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
1493 Вызывает CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Texture->Target, Texture->GetResource(), -1, Texture->GetNumMips())
1494 Вызывает FOpenGL::GenerateMipmap(Texture->Target)
```

<a id="sym-1508634"></a>

## FOpenGLDynamicRHI::RHIComputeMemorySize

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1505 · function

```
uint32 FOpenGLDynamicRHI::RHIComputeMemorySize(FRHITexture * TextureRHI)
```

AST · строки 1505–1514

```
1507 Если (!TextureRHI)
1509   Возвращает 0
1512 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
1513 Возвращает Texture->MemorySize
```

<a id="sym-1508635"></a>

## FOpenGLDynamicRHI::RHIUpdateTexture2D

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1516 · function

```
void FOpenGLDynamicRHI::RHIUpdateTexture2D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion2D & UpdateRegion,uint32 SourcePitch,const uint8 * SourceData)
```

AST · строки 1516–1612

```
1518 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[TextureRHI->GetFormat()];
1520 Вызывает check(UpdateRegion.Width % FormatInfo.BlockSizeX == 0)
1521 Вызывает check(UpdateRegion.Height % FormatInfo.BlockSizeY == 0)
1522 Вызывает check(UpdateRegion.DestX % FormatInfo.BlockSizeX == 0)
1523 Вызывает check(UpdateRegion.DestY % FormatInfo.BlockSizeY == 0)
1524 Вызывает check(UpdateRegion.SrcX % FormatInfo.BlockSizeX == 0)
1525 Вызывает check(UpdateRegion.SrcY % FormatInfo.BlockSizeY == 0)
1527 Объявляет — const uint32 SrcXInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcX, FormatInfo.BlockSizeX);
1528 Объявляет — const uint32 SrcYInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.SrcY, FormatInfo.BlockSizeY);
1529 Объявляет — const uint32 WidthInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Width, FormatInfo.BlockSizeX);
1530 Объявляет — const uint32 HeightInBlocks = FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY);
1532 Объявляет — const void* UpdateMemory = SourceData + FormatInfo.BlockBytes * SrcXInBlocks + SourcePitch * SrcYInBlocks;
1533 Объявляет — uint32 UpdatePitch = SourcePitch;
1535 Объявляет — const bool bNeedStagingMemory = RHICmdList.IsTopOfPipe();
1536 Если (bNeedStagingMemory)
1538   Объявляет — const size_t SourceDataSizeInBlocks = static_cast<size_t>(WidthInBlocks) * static_cast<size_t>(HeightInBlocks);
1539   Объявляет — const size_t SourceDataSize = SourceDataSizeInBlocks * FormatInfo.BlockBytes;
1541   Объявляет — uint8* const StagingMemory = (uint8*)FMemory::Malloc(SourceDataSize);
1542   Объявляет — const size_t StagingPitch = static_cast<size_t>(WidthInBlocks) * FormatInfo.BlockBytes;
1544   Объявляет — const uint8* CopySrc = (const uint8*)UpdateMemory;
1545   Объявляет — uint8* CopyDst = (uint8*)StagingMemory;
1546   Цикл — for (uint32 BlockRow = 0; BlockRow < HeightInBlocks; BlockRow++)
1548     Вызывает FMemory::Memcpy(CopyDst, CopySrc, WidthInBlocks * FormatInfo.BlockBytes)
1549     Обновляет CopySrc операцией += с SourcePitch
1550     Обновляет CopyDst операцией += с StagingPitch
1553   Записывает в UpdateMemory значение StagingMemory
1554   Записывает в UpdatePitch значение StagingPitch
1557 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, MipIndex, UpdateRegion, UpdatePitch, UpdateMemory, bNeedStagingMemory](FRHICommandListBase&) { VERIFY_GL_SCOPE(); FOpenGLTexture* Texture = ResourceCast(TextureRHI); const EPixelFormat PixelFormat = TextureRHI->GetFormat(); const FPixelFormatInfo& FormatInfo = GPixelFormats[PixelFormat]; const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat]; // Use a texture stage that's not likely to be used for draws, to avoid waiting
		CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Texture->Target, Texture->GetResource(), 0, Texture->GetNumMips());
		CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);

		glPixelStorei(GL_UNPACK_ROW_LENGTH, UpdatePitch / FormatInfo.BlockBytes);
		glPixelStorei(GL_UNPACK_ALIGNMENT, 1);

		if (GLFormat.bCompressed)
		{
			glCompressedTexSubImage2D(
				Texture->Target,
				MipIndex,
				UpdateRegion.DestX, UpdateRegion.DestY,
				UpdateRegion.Width, UpdateRegion.Height,
				GLFormat.Format,
				UpdatePitch * FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY),
				UpdateMemory);
			GL_CHECK();
		}
		else
		{
			glTexSubImage2D(
				Texture->Target,
				MipIndex,
				UpdateRegion.DestX, UpdateRegion.DestY,
				UpdateRegion.Width, UpdateRegion.Height,
				GLFormat.Format,
				GLFormat.Type,
				UpdateMemory);
			GL_CHECK();
		}

		glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
		glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);

		// No need to restore texture stage; leave it like this,
		// and the next draw will take care of cleaning it up; or
		// next operation that needs the stage will switch something else in on it.

		// free source data if we're on RHIT if (bNeedStagingMemory) { FMemory::Free(const_cast<void*>(UpdateMemory)); } })
```

<a id="sym-1508636"></a>

## FOpenGLDynamicRHI::RHIUpdateTexture2D::__anonb44200490b02

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1558 · function

```
FOpenGLDynamicRHI::RHIUpdateTexture2D::__anonb44200490b02(FRHICommandListBase&)
```

Лямбда AST · строки 1558–1611

```
1557 Захват лямбды — [this, TextureRHI, MipIndex, UpdateRegion, UpdatePitch, UpdateMemory, bNeedStagingMemory]
1559 Вызывает VERIFY_GL_SCOPE()
1561 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
1562 Объявляет — const EPixelFormat PixelFormat = TextureRHI->GetFormat();
1564 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[PixelFormat];
1565 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
1568 Вызывает CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Texture->Target, Texture->GetResource(), 0, Texture->GetNumMips())
1569 Вызывает CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
1571 Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, UpdatePitch / FormatInfo.BlockBytes)
1572 Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 1)
1574 Если (GLFormat.bCompressed)
1576   Вызывает glCompressedTexSubImage2D( Texture->Target, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.Width, UpdateRegion.Height, GLFormat.Format, UpdatePitch * FMath::DivideAndRoundUp<uint32>(UpdateRegion.Height, FormatInfo.BlockSizeY), UpdateMemory)
1584   Вызывает GL_CHECK()
1586 Иначе
1588   Вызывает glTexSubImage2D( Texture->Target, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.Width, UpdateRegion.Height, GLFormat.Format, GLFormat.Type, UpdateMemory)
1596   Вызывает GL_CHECK()
1599 Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 4)
1600 Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, 0)
1607 Если (bNeedStagingMemory)
1609   Вызывает FMemory::Free(const_cast<void*>(UpdateMemory))
```

<a id="sym-1508637"></a>

## FOpenGLDynamicRHI::RHIUpdateTexture3D

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1614 · function

```
void FOpenGLDynamicRHI::RHIUpdateTexture3D(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,uint32 MipIndex,const FUpdateTextureRegion3D & UpdateRegion,uint32 SourceRowPitch,uint32 SourceDepthPitch,const uint8 * SourceData)
```

AST · строки 1614–1683

```
1616 Объявляет — uint8* RHITSourceData = nullptr;
1617 Если (RHICmdList.IsTopOfPipe())
1619   Объявляет — uint32 DataSize = SourceDepthPitch * UpdateRegion.Depth;
1620   Записывает в RHITSourceData значение (uint8*)FMemory::Malloc(DataSize, 16)
1621   Вызывает FMemory::Memcpy(RHITSourceData, SourceData, DataSize)
1622   Записывает в SourceData значение RHITSourceData
1625 Вызывает RHICmdList.EnqueueLambda([this, TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData, RHITSourceData](FRHICommandListBase&) { VERIFY_GL_SCOPE(); check(FOpenGL::SupportsTexture3D()); FOpenGLTexture* Texture = ResourceCast(TextureRHI); // Use a texture stage that's not likely to be used for draws, to avoid waiting
		CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Texture->Target, Texture->GetResource(), 0, Texture->GetNumMips());
		CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0);

		EPixelFormat PixelFormat = Texture->GetFormat();
		const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
		const FPixelFormatInfo& FormatInfo = GPixelFormats[PixelFormat];
		const uint32 FormatBPP = FormatInfo.BlockBytes;

		check(FOpenGL::SupportsTexture3D());
		// TO DO - add appropriate offsets to source data when necessary
		check(UpdateRegion.SrcX == 0);
		check(UpdateRegion.SrcY == 0);
		check(UpdateRegion.SrcZ == 0);

		glPixelStorei(GL_UNPACK_ALIGNMENT, 1);

		const bool bSRGB = EnumHasAnyFlags(Texture->GetFlags(), TexCreate_SRGB);

		if (GLFormat.bCompressed)
		{
			FOpenGL::CompressedTexSubImage3D(
				Texture->Target,
				MipIndex,
				UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ,
				UpdateRegion.Width, UpdateRegion.Height, UpdateRegion.Depth,
				GLFormat.InternalFormat[bSRGB],
				SourceDepthPitch * UpdateRegion.Depth,
				SourceData);
		}
		else
		{
			glPixelStorei(GL_UNPACK_ROW_LENGTH, UpdateRegion.Width / FormatInfo.BlockSizeX);
			glPixelStorei(GL_UNPACK_IMAGE_HEIGHT, UpdateRegion.Height / FormatInfo.BlockSizeY);

			FOpenGL::TexSubImage3D(Texture->Target, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ, UpdateRegion.Width, UpdateRegion.Height, UpdateRegion.Depth, GLFormat.Format, GLFormat.Type, SourceData);
		}

		glPixelStorei(GL_UNPACK_ALIGNMENT, 4);
		glPixelStorei(GL_UNPACK_IMAGE_HEIGHT, 0);
		glPixelStorei(GL_UNPACK_ROW_LENGTH, 0);

		// free source data if we're on RHIT if (RHITSourceData) { FMemory::Free(RHITSourceData); } // No need to restore texture stage; leave it like this, // and the next draw will take care of cleaning it up; or // next operation that needs the stage will switch something else in on it. })
```

<a id="sym-1508638"></a>

## FOpenGLDynamicRHI::RHIUpdateTexture3D::__anonb44200490c02

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1626 · function

```
FOpenGLDynamicRHI::RHIUpdateTexture3D::__anonb44200490c02(FRHICommandListBase&)
```

Лямбда AST · строки 1626–1682

```
1625 Захват лямбды — [this, TextureRHI, MipIndex, UpdateRegion, SourceRowPitch, SourceDepthPitch, SourceData, RHITSourceData]
1627 Вызывает VERIFY_GL_SCOPE()
1628 Вызывает check(FOpenGL::SupportsTexture3D())
1629 Объявляет — FOpenGLTexture* Texture = ResourceCast(TextureRHI);
1632 Вызывает CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Texture->Target, Texture->GetResource(), 0, Texture->GetNumMips())
1633 Вызывает CachedBindBuffer(GL_PIXEL_UNPACK_BUFFER, 0)
1635 Объявляет — EPixelFormat PixelFormat = Texture->GetFormat();
1636 Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[PixelFormat];
1637 Объявляет — const FPixelFormatInfo& FormatInfo = GPixelFormats[PixelFormat];
1638 Объявляет — const uint32 FormatBPP = FormatInfo.BlockBytes;
1640 Вызывает check(FOpenGL::SupportsTexture3D())
1642 Вызывает check(UpdateRegion.SrcX == 0)
1643 Вызывает check(UpdateRegion.SrcY == 0)
1644 Вызывает check(UpdateRegion.SrcZ == 0)
1646 Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 1)
1648 Объявляет — const bool bSRGB = EnumHasAnyFlags(Texture->GetFlags(), TexCreate_SRGB);
1650 Если (GLFormat.bCompressed)
1652   Вызывает FOpenGL::CompressedTexSubImage3D( Texture->Target, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ, UpdateRegion.Width, UpdateRegion.Height, UpdateRegion.Depth, GLFormat.InternalFormat[bSRGB], SourceDepthPitch * UpdateRegion.Depth, SourceData)
1661 Иначе
1663   Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, UpdateRegion.Width / FormatInfo.BlockSizeX)
1664   Вызывает glPixelStorei(GL_UNPACK_IMAGE_HEIGHT, UpdateRegion.Height / FormatInfo.BlockSizeY)
1666   Вызывает FOpenGL::TexSubImage3D(Texture->Target, MipIndex, UpdateRegion.DestX, UpdateRegion.DestY, UpdateRegion.DestZ, UpdateRegion.Width, UpdateRegion.Height, UpdateRegion.Depth, GLFormat.Format, GLFormat.Type, SourceData)
1669 Вызывает glPixelStorei(GL_UNPACK_ALIGNMENT, 4)
1670 Вызывает glPixelStorei(GL_UNPACK_IMAGE_HEIGHT, 0)
1671 Вызывает glPixelStorei(GL_UNPACK_ROW_LENGTH, 0)
1674 Если (RHITSourceData)
1676   Вызывает FMemory::Free(RHITSourceData)
```

<a id="sym-1508639"></a>

## FOpenGLDynamicRHI::InvalidateTextureResourceInCache

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1685 · function

```
void FOpenGLDynamicRHI::InvalidateTextureResourceInCache(GLuint Resource)
```

AST · строки 1685–1708

```
1687 Вызывает VERIFY_GL_SCOPE()
1688 Объявляет — auto InvalidateContextTextureResources = [&Resource](TArray<FTextureStage>& Textures) { for (FTextureStage& TextureStage : Textures) { if (TextureStage.Resource == Resource) { TextureStage.Target = GL_NONE; TextureStage.Resource = 0; } } };
1699 Вызывает InvalidateContextTextureResources(ContextState.Textures)
1700 Вызывает InvalidateContextTextureResources(PendingState.Textures)
1702 Вызывает TextureMipLimits.Remove(Resource)
1704 Если (PendingState.DepthStencil && PendingState.DepthStencil->GetResource() == Resource)
1706   Записывает в PendingState.DepthStencil значение nullptr
```

<a id="sym-1508640"></a>

## FOpenGLDynamicRHI::InvalidateTextureResourceInCache::__anonb44200490d02

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1689 · function

```
FOpenGLDynamicRHI::InvalidateTextureResourceInCache::__anonb44200490d02(TArray<FTextureStage>& Textures)
```

Лямбда AST · строки 1689–1698

```
1688 Захват лямбды — [&Resource]
1690 Перебор — for (FTextureStage& TextureStage : Textures)
1692   Если (TextureStage.Resource == Resource)
1694     Записывает в TextureStage.Target значение GL_NONE
1695     Записывает в TextureStage.Resource значение 0
```

<a id="sym-1508641"></a>

## FOpenGLDynamicRHI::InvalidateUAVResourceInCache

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1710 · function

```
void FOpenGLDynamicRHI::InvalidateUAVResourceInCache(GLuint Resource)
```

AST · строки 1710–1729

```
1712 Вызывает VERIFY_GL_SCOPE()
1713 Объявляет — int32 NumUAVs = ContextState.UAVs.Num();
1715 Цикл — for (int32 UAVIndex = 0; UAVIndex < NumUAVs; ++UAVIndex)
1717   Если (ContextState.UAVs[UAVIndex].Resource == Resource)
1719     Записывает в ContextState.UAVs[UAVIndex].Format значение GL_NONE
1720     Записывает в ContextState.UAVs[UAVIndex].Resource значение 0
1723   Если (PendingState.UAVs[UAVIndex].Resource == Resource)
1725     Записывает в PendingState.UAVs[UAVIndex].Format значение GL_NONE
1726     Записывает в PendingState.UAVs[UAVIndex].Resource значение 0
```

<a id="sym-1508642"></a>

## FOpenGLDynamicRHI::RHIBindDebugLabelName

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1735 · function

```
void FOpenGLDynamicRHI::RHIBindDebugLabelName(FRHICommandListBase & RHICmdList,FRHITexture * TextureRHI,const TCHAR * Name)
```

AST · строки 1735–1747

```
1737 Вызывает TextureRHI->SetName(Name)
1739 Ветка препроцессора — #if GLDEBUG_LABELS_ENABLED
1740   Вызывает RHICmdList.EnqueueLambda( [TextureRHI, Name = FAnsiString(Name)] (FRHICommandListBase& RHICmdList) { SetOpenGLResourceName(ResourceCast(TextureRHI), *Name); } )
```

<a id="sym-1508643"></a>

## FOpenGLDynamicRHI::RHIBindDebugLabelName::__anonb44200490e02

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1742 · function

```
FOpenGLDynamicRHI::RHIBindDebugLabelName::__anonb44200490e02(FRHICommandListBase& RHICmdList)
```

Лямбда AST · строки 1742–1744

```
1741 Захват лямбды — [TextureRHI, Name = FAnsiString(Name)]
1743 Вызывает SetOpenGLResourceName(ResourceCast(TextureRHI), *Name)
```

<a id="sym-1508644"></a>

## FOpenGLDynamicRHI::RHICopyTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1749 · function

```
void FOpenGLDynamicRHI::RHICopyTexture(FRHITexture * SourceTextureRHI,FRHITexture * DestTextureRHI,const FRHICopyTextureInfo & CopyInfo)
```

AST · строки 1749–1880

```
1751 Вызывает VERIFY_GL_SCOPE()
1752 Объявляет — FOpenGLTexture* SourceTexture = ResourceCast(SourceTextureRHI);
1753 Объявляет — FOpenGLTexture* DestTexture = ResourceCast(DestTextureRHI);
1755 Если (DestTexture->IsEvicted() && SourceTexture->EvictionParamsPtr.IsValid() && SourceTexture->GetFormat() == DestTexture->GetFormat() && CopyInfo.SourceSliceIndex == 0 && CopyInfo.DestSliceIndex == 0 && CopyInfo.NumSlices == 1 && CopyInfo.SourcePosition.IsZero() && CopyInfo.DestPosition.IsZero())
1768   Объявляет — FUintVector3 SrcMipExtent = UE::RHITextureUtils::CalculateMipExtents(SourceTexture->GetDesc(), CopyInfo.SourceMipIndex);
1769   Объявляет — FUintVector3 DstMipExtent = UE::RHITextureUtils::CalculateMipExtents(DestTexture->GetDesc(), CopyInfo.DestMipIndex);
1771   Если (SrcMipExtent == DstMipExtent && (CopyInfo.Size.IsZero() || CopyInfo.Size == FIntVector3(SrcMipExtent)))
1774     Объявляет — bool bRequiredSrcMipsPresent = true;
1775     Объявляет — const TArray<TArray<uint8>>& SrcMipData = SourceTexture->EvictionParamsPtr->MipImageData;
1777     Цикл — for (uint32 Mip = CopyInfo.SourceMipIndex, Index = 0; Index < CopyInfo.NumMips; ++Mip, ++Index)
1779       Если (!SrcMipData.IsValidIndex(Mip) || SrcMipData[Mip].IsEmpty())
1781         Записывает в bRequiredSrcMipsPresent значение false
1782         Выходит из ближайшего цикла или switch — break;
1786     Если (bRequiredSrcMipsPresent)
1790       Вызывает DestTexture->EvictionParamsPtr->CloneMipData(*SourceTexture->EvictionParamsPtr, CopyInfo.NumMips, CopyInfo.SourceMipIndex, CopyInfo.DestMipIndex)
1793       Завершает вызов без значения
1799 Вызывает DestTexture->RemoveEvictionData()
1801 Объявляет — GLsizei Width, Height, Depth;
1803 Если (CopyInfo.Size == FIntVector::ZeroValue)
1805   Объявляет — const FRHITextureDesc& SourceDesc = SourceTextureRHI->GetDesc();
1808   Объявляет — FIntVector SrcTexSize = SourceDesc.GetSize();
1809   Записывает в Width значение FMath::Max(1, SrcTexSize.X >> CopyInfo.SourceMipIndex)
1810   Записывает в Height значение FMath::Max(1, SrcTexSize.Y >> CopyInfo.SourceMipIndex)
1811   Выбор ветви — switch (SourceTexture->Target)
1813     Ветка GL_TEXTURE_3D
1813       Записывает в Depth значение FMath::Max(1, SrcTexSize.Z >> CopyInfo.SourceMipIndex)
1813       Выходит из ближайшего цикла или switch — break;
1814     Ветка GL_TEXTURE_CUBE_MAP
1814       Записывает в Depth значение 6
1814       Выходит из ближайшего цикла или switch — break;
1815     Ветка default
1815       Записывает в Depth значение 1
1815       Выходит из ближайшего цикла или switch — break;
1817   Вызывает ensure(CopyInfo.SourcePosition == FIntVector::ZeroValue)
1819 Иначе
1821   Записывает в Width значение CopyInfo.Size.X
1822   Записывает в Height значение CopyInfo.Size.Y
1823   Выбор ветви — switch (SourceTexture->Target)
1825     Ветка GL_TEXTURE_3D
1825       Записывает в Depth значение CopyInfo.Size.Z
1825       Выходит из ближайшего цикла или switch — break;
1826     Ветка GL_TEXTURE_CUBE_MAP
1826       Записывает в Depth значение CopyInfo.NumSlices
1826       Выходит из ближайшего цикла или switch — break;
1827     Ветка default
1827       Записывает в Depth значение 1
1827       Выходит из ближайшего цикла или switch — break;
1831 Объявляет — GLint SrcMip = CopyInfo.SourceMipIndex;
1832 Объявляет — GLint DestMip = CopyInfo.DestMipIndex;
1834 Цикл — for (uint32 MipIndex = 0; MipIndex < CopyInfo.NumMips; ++MipIndex)
1837   Объявляет — FIntVector Src, Dst;
1839   Объявляет — auto SetOffsets = [MipIndex, &CopyInfo, &Depth] (const GLenum Target, const FIntVector& Position, const uint32& SliceIndex, FIntVector& OutOffsets) { switch (Target) { case GL_TEXTURE_3D: case GL_TEXTURE_CUBE_MAP: // For cube maps, the Z offsets select the starting faces. OutOffsets.Z = Position.Z >> MipIndex; break; case GL_TEXTURE_1D_ARRAY: case GL_TEXTURE_2D_ARRAY: // For texture arrays, the Z offsets and depth actually refer to the range of slices to copy. OutOffsets.Z = SliceIndex; Depth = CopyInfo.NumSlices; break; default: OutOffsets.Z = 0; break; } OutOffsets.X = Position.X >> MipIndex; OutOffsets.Y = Position.Y >> MipIndex; };
1863   Вызывает SetOffsets(SourceTexture->Target, CopyInfo.SourcePosition, CopyInfo.SourceSliceIndex, Src)
1864   Вызывает SetOffsets(DestTexture->Target, CopyInfo.DestPosition, CopyInfo.DestSliceIndex, Dst)
1866   Вызывает FOpenGL::CopyImageSubData(SourceTexture->GetResource(), SourceTexture->Target, SrcMip, Src.X, Src.Y, Src.Z, DestTexture->GetResource(), DestTexture->Target, DestMip, Dst.X, Dst.Y, Dst.Z, Width, Height, Depth)
1870   Операция — ++SrcMip
1871   Операция — ++DestMip
1873   Записывает в Width значение FMath::Max(1, Width >> 1)
1874   Записывает в Height значение FMath::Max(1, Height >> 1)
1875   Если (DestTexture->Target == GL_TEXTURE_3D)
1877     Записывает в Depth значение FMath::Max(1, Depth >> 1)
```

<a id="sym-1508645"></a>

## FOpenGLDynamicRHI::RHICopyTexture::__anonb44200490f02

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1840 · function

```
FOpenGLDynamicRHI::RHICopyTexture::__anonb44200490f02(const GLenum Target, const FIntVector& Position, const uint32& SliceIndex, FIntVector& OutOffsets)
```

Лямбда AST · строки 1840–1861

```
1839 Захват лямбды — [MipIndex, &CopyInfo, &Depth]
1841 Выбор ветви — switch (Target)
1843   Ветка GL_TEXTURE_3D
1844   Ветка GL_TEXTURE_CUBE_MAP
1846     Записывает в OutOffsets.Z значение Position.Z >> MipIndex
1847     Выходит из ближайшего цикла или switch — break;
1848   Ветка GL_TEXTURE_1D_ARRAY
1849   Ветка GL_TEXTURE_2D_ARRAY
1851     Записывает в OutOffsets.Z значение SliceIndex
1852     Записывает в Depth значение CopyInfo.NumSlices
1853     Выходит из ближайшего цикла или switch — break;
1854   Ветка default
1855     Записывает в OutOffsets.Z значение 0
1856     Выходит из ближайшего цикла или switch — break;
1859 Записывает в OutOffsets.X значение Position.X >> MipIndex
1860 Записывает в OutOffsets.Y значение Position.Y >> MipIndex
```

<a id="sym-1508646"></a>

## FOpenGLDynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1883 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags TexCreateFlags)
```

AST · строки 1883–1894

```
1885 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("RHICreateTexture2DFromResource"), SizeX, SizeY, Format) .SetClearValue(ClearValueBinding) .SetFlags(TexCreateFlags) .SetNumMips(NumMips) .SetNumSamples(NumSamples) .DetermineInititialState();
1893 Возвращает new FOpenGLTexture(Desc, Resource)
```

<a id="sym-1508647"></a>

## FOpenGLDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1897 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer(FRHICommandListBase & RHICmdList,AHardwareBuffer * HardwareBuffer)
```

AST · строки 1897–1918

```
1899 Вызывает check(HardwareBuffer)
1901 Объявляет — AHardwareBuffer_Desc HardwareBufferDesc;
1902 Вызывает AHardwareBuffer_describe(HardwareBuffer, &HardwareBufferDesc)
1903 Вызывает check((HardwareBufferDesc.usage & AHARDWAREBUFFER_USAGE_GPU_SAMPLED_IMAGE) != 0)
1910 Объявляет — EPixelFormat PixelFormat = PF_R8G8B8A8;
1912 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("OpenGLTexture2DFromAndroidHardwareBuffer"), HardwareBufferDesc.width, HardwareBufferDesc.height, PixelFormat) .SetFlags(ETextureCreateFlags::External) .DetermineInititialState();
1917 Возвращает new FOpenGLTexture(RHICmdList, Desc, HardwareBufferDesc, HardwareBuffer)
```

<a id="sym-1508648"></a>

## FOpenGLDynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1921 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags TexCreateFlags)
```

AST · строки 1921–1932

```
1923 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2DArray(TEXT("RHICreateTexture2DArrayFromResource"), SizeX, SizeY, ArraySize, Format) .SetClearValue(ClearValueBinding) .SetFlags(TexCreateFlags) .SetNumMips(NumMips) .SetNumSamples(NumSamples) .DetermineInititialState();
1931 Возвращает new FOpenGLTexture(Desc, Resource)
```

<a id="sym-1508649"></a>

## FOpenGLDynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1934 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,uint32 Size,bool bArray,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags TexCreateFlags)
```

AST · строки 1934–1948

```
1936 Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create(TEXT("RHICreateTextureCubeFromResource"), bArray ? ETextureDimension::TextureCube : ETextureDimension::TextureCubeArray) .SetExtent(Size) .SetArraySize(bArray ? ArraySize : 1) .SetFormat(Format) .SetClearValue(ClearValueBinding) .SetFlags(TexCreateFlags) .SetNumMips(NumMips) .SetNumSamples(NumSamples) .DetermineInititialState();
1947 Возвращает new FOpenGLTexture(Desc, Resource)
```

<a id="sym-1508650"></a>

## FOpenGLDynamicRHI::RHIAliasTextureResources

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1950 · function

```
void FOpenGLDynamicRHI::RHIAliasTextureResources(FTextureRHIRef & DestRHITexture,FTextureRHIRef & SrcRHITexture)
```

AST · строки 1950–1960

```
1952 Вызывает VERIFY_GL_SCOPE()
1953 Объявляет — FOpenGLTexture* DestTexture = ResourceCast(DestRHITexture);
1954 Объявляет — FOpenGLTexture* SrcTexture = ResourceCast(SrcRHITexture);
1956 Если (DestTexture && SrcTexture)
1958   Вызывает DestTexture->AliasResources(*SrcTexture)
```

<a id="sym-1508651"></a>

## FOpenGLDynamicRHI::RHICreateAliasedTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1962 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHICreateAliasedTexture(FTextureRHIRef & SourceTexture)
```

AST · строки 1962–1966

```
1964 Объявляет — const FString Name = SourceTexture->GetName().ToString() + TEXT("Alias");
1965 Возвращает new FOpenGLTexture(*ResourceCast(SourceTexture), *Name, FOpenGLTexture::AliasResource)
```

<a id="sym-1508652"></a>

## FOpenGLDynamicRHI::RHILockTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1968 · function

```
FRHILockTextureResult FOpenGLDynamicRHI::RHILockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 1968–1998

```
1970 Вызывает check(IsInRenderingThread())
1971 Вызывает check(Arguments.LockMode != EResourceLockMode::RLM_WriteOnly_NoOverwrite)
1973 Объявляет — FOpenGLTexture* Texture = ResourceCast(Arguments.Texture);
1974 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Texture->GetDesc(), Arguments);
1976 Объявляет — FRHILockTextureResult Result;
1978 Если (Arguments.LockMode == RLM_ReadOnly)
1980   Вызывает RHICmdList.EnqueueLambda([this, &Result, Texture, MipIndex = Arguments.MipIndex, ArrayIndex](FRHICommandListImmediate&) { Result.Data = Texture->Lock(MipIndex, ArrayIndex, RLM_ReadOnly, Result.Stride); })
1985   Операция — RHITHREAD_GLTRACE_BLOCKING
1986   Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
1987   Записывает в Result.ByteCount значение Texture->GetLockSize(Arguments.MipIndex, RLM_ReadOnly, Result.Stride)
1989 Иначе
1991   Записывает в Result.ByteCount значение Texture->GetLockSize(Arguments.MipIndex, RLM_WriteOnly, Result.Stride)
1992   Записывает в Result.Data значение FMemory::Malloc(Result.ByteCount, 16)
1995 Вызывает check(Result.Data)
1996 Вызывает GLLockTracker.Lock(Texture, Result.Data, ArrayIndex, Arguments.MipIndex, Result.Stride, Result.ByteCount, Arguments.LockMode)
1997 Возвращает Result
```

<a id="sym-1508653"></a>

## FOpenGLDynamicRHI::RHILockTexture::__anonb44200491002

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 1981 · function

```
FOpenGLDynamicRHI::RHILockTexture::__anonb44200491002(FRHICommandListImmediate&)
```

Лямбда AST · строки 1981–1983

```
1980 Захват лямбды — [this, &Result, Texture, MipIndex = Arguments.MipIndex, ArrayIndex]
1982 Записывает в Result.Data значение Texture->Lock(MipIndex, ArrayIndex, RLM_ReadOnly, Result.Stride)
```

<a id="sym-1508654"></a>

## FOpenGLDynamicRHI::RHIUnlockTexture

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2000 · function

```
void FOpenGLDynamicRHI::RHIUnlockTexture(FRHICommandListImmediate & RHICmdList,const FRHILockTextureArgs & Arguments)
```

AST · строки 2000–2029

```
2002 Вызывает check(IsInRenderingThread())
2004 Объявляет — FOpenGLTexture* Texture = ResourceCast(Arguments.Texture);
2005 Объявляет — const uint32 ArrayIndex = UE::RHICore::GetLockArrayIndex(Texture->GetDesc(), Arguments);
2007 Объявляет — FTextureLockTracker::FLockParams Params = GLLockTracker.Unlock(Texture, ArrayIndex, Arguments.MipIndex);
2008 Если (Params.LockMode == RLM_ReadOnly)
2010   Вызывает RHICmdList.EnqueueLambda([this, Texture, MipIndex = Arguments.MipIndex, ArrayIndex](FRHICommandListImmediate&) { Texture->Unlock(MipIndex, ArrayIndex); })
2015 Иначе
2017   Вызывает RHICmdList.EnqueueLambda([this, Params, Texture, MipIndex = Arguments.MipIndex, ArrayIndex](FRHICommandListImmediate&) { uint32 DestStride = 0; void* DestinationMemory = Texture->Lock(MipIndex, ArrayIndex, RLM_WriteOnly, DestStride); check(DestStride == Params.Stride); FMemory::Memcpy(DestinationMemory, Params.Buffer, Params.BufferSize); FMemory::Free(Params.Buffer); Texture->Unlock(MipIndex, ArrayIndex); })
```

<a id="sym-1508655"></a>

## FOpenGLDynamicRHI::RHIUnlockTexture::__anonb44200491102

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2011 · function

```
FOpenGLDynamicRHI::RHIUnlockTexture::__anonb44200491102(FRHICommandListImmediate&)
```

Лямбда AST · строки 2011–2013

```
2010 Захват лямбды — [this, Texture, MipIndex = Arguments.MipIndex, ArrayIndex]
2012 Вызывает Texture->Unlock(MipIndex, ArrayIndex)
```

<a id="sym-1508656"></a>

## FOpenGLDynamicRHI::RHIUnlockTexture::__anonb44200491202

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2018 · function

```
FOpenGLDynamicRHI::RHIUnlockTexture::__anonb44200491202(FRHICommandListImmediate&)
```

Лямбда AST · строки 2018–2027

```
2017 Захват лямбды — [this, Params, Texture, MipIndex = Arguments.MipIndex, ArrayIndex]
2019 Объявляет — uint32 DestStride = 0;
2020 Объявляет — void* DestinationMemory = Texture->Lock(MipIndex, ArrayIndex, RLM_WriteOnly, DestStride);
2021 Вызывает check(DestStride == Params.Stride)
2023 Вызывает FMemory::Memcpy(DestinationMemory, Params.Buffer, Params.BufferSize)
2024 Вызывает FMemory::Free(Params.Buffer)
2026 Вызывает Texture->Unlock(MipIndex, ArrayIndex)
```

<a id="sym-1508657"></a>

## LogTextureEvictionDebugInfo

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2031 · function

```
void LogTextureEvictionDebugInfo()
```

AST · строки 2031–2048

```
2033 Объявляет — static int counter = 0;
2034 Если (GOGLTextureEvictLogging && ++counter == 100)
2036   Вызывает UE_LOGF(LogRHI, Warning, "txdbg: Texture mipmem %d. GTotalTexStorageSkipped %d, GTotalCompressedTexStorageSkipped %d, Total noncompressed = %d", GTotalEvictedMipMemStored, GTotalTexStorageSkipped, GTotalCompressedTexStorageSkipped, GTotalTexStorageSkipped - GTotalCompressedTexStorageSkipped)
2037   Вызывает UE_LOGF(LogRHI, Warning, "txdbg: Texture GTotalEvictedMipMemDuplicated %d", GTotalEvictedMipMemDuplicated)
2038   Вызывает UE_LOGF(LogRHI, Warning, "txdbg: Texture GTotalMipRestores %d, GTotalMipStoredCount %d", GTotalMipRestores, GTotalMipStoredCount)
2039   Вызывает UE_LOGF(LogRHI, Warning, "txdbg: Texture GAvgRestoreTime %f (%d), GMaxRestoreTime %f, TotalRestoreTime %f", GAvgRestoreCount ? (float)(GAvgRestoreTime / GAvgRestoreCount) : 0.f, GAvgRestoreCount, (float)GMaxRestoreTime, (float)GAvgRestoreTime)
2040   Вызывает UE_LOGF(LogRHI, Warning, "txdbg: Texture LRU %d", FTextureEvictionLRU::Get().Num())
2042   Записывает в GAvgRestoreCount значение 0
2043   Записывает в GMaxRestoreTime значение 0
2044   Записывает в GAvgRestoreTime значение 0
2046   Записывает в counter значение 0
```

<a id="sym-1508658"></a>

## FTextureEvictionLRU::TickEviction

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2050 · function

```
void FTextureEvictionLRU::TickEviction()
```

AST · строки 2050–2067

```
2052 Ветка препроцессора — #if (UE_BUILD_DEBUG || UE_BUILD_DEVELOPMENT)
2053   Вызывает LogTextureEvictionDebugInfo()
2056 Объявляет — FScopeLock Lock(&TextureLRULock);
2057 Объявляет — FOpenGLTextureLRUContainer& TextureLRU = GetLRUContainer();
2059 Цикл — for (int32 EvictCount = 0; TextureLRU.Num() > FMath::Max(0, GOGLTextureMinLRUCapacity) && (TextureLRU.GetLeastRecent()->EvictionParamsPtr->FrameLastRendered + GOGLTextureEvictFramesToLive) < GFrameNumberRenderThread && EvictCount < GOGLTexturesToEvictPerFrame ;EvictCount++)
2063   Объявляет — FOpenGLTexture* RemovedFromLRU = TextureLRU.RemoveLeastRecent();
2064   Записывает в RemovedFromLRU->EvictionParamsPtr->LRUNode значение FSetElementId()
2065   Вызывает RemovedFromLRU->TryEvictGLResource()
```

<a id="sym-1508659"></a>

## FTextureEvictionLRU::Remove

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2069 · function

```
void FTextureEvictionLRU::Remove(FOpenGLTexture * TextureBase)
```

AST · строки 2069–2083

```
2071 Если ( TextureBase->EvictionParamsPtr.IsValid() )
2073   Объявляет — FScopeLock Lock(&TextureLRULock);
2075   Вызывает check(!TextureBase->EvictionParamsPtr->LRUNode.IsValidId() || GetLRUContainer().Contains(TextureBase))
2076   Вызывает check(TextureBase->EvictionParamsPtr->LRUNode.IsValidId() || !GetLRUContainer().Contains(TextureBase))
2077   Если ( TextureBase->EvictionParamsPtr->LRUNode.IsValidId())
2079     Вызывает GetLRUContainer().Remove(TextureBase)
2080     Записывает в TextureBase->EvictionParamsPtr->LRUNode значение FSetElementId()
```

<a id="sym-1508660"></a>

## FTextureEvictionLRU::Add

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2085 · function

```
bool FTextureEvictionLRU::Add(FOpenGLTexture * TextureBase)
```

AST с фрагментами · строки 2085–2100

```
2087 Объявляет — FScopeLock Lock(&TextureLRULock);
2088 Вызывает check(TextureBase->EvictionParamsPtr)
2089 Вызывает check(!TextureBase->EvictionParamsPtr->LRUNode.IsValidId())
2090 Объявляет — FOpenGLTextureLRUContainer& TextureLRU = GetLRUContainer();
2091 Вызывает check(!TextureLRU.Contains(TextureBase))
2093 Если (ensure(TextureLRU.Num() != TextureLRU.Max()))
2095   Записывает в TextureBase->EvictionParamsPtr->LRUNode значение TextureLRU.Add(TextureBase, TextureBase)
2096   Записывает в TextureBase->EvictionParamsPtr->FrameLastRendered значение GFrameNumberRenderThread
2097   Возвращает true
2099 Возвращает false
```

<a id="sym-1508661"></a>

## FTextureEvictionLRU::Touch

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2102 · function

```
void FTextureEvictionLRU::Touch(FOpenGLTexture * TextureBase)
```

AST с фрагментами · строки 2102–2110

```
2104 Объявляет — FScopeLock Lock(&TextureLRULock);
2105 Вызывает check(TextureBase->EvictionParamsPtr)
2106 Вызывает check(TextureBase->EvictionParamsPtr->LRUNode.IsValidId())
2107 Вызывает check(GetLRUContainer().Contains(TextureBase))
2108 Вызывает GetLRUContainer().MarkAsRecent(TextureBase->EvictionParamsPtr->LRUNode)
2109 Записывает в TextureBase->EvictionParamsPtr->FrameLastRendered значение GFrameNumberRenderThread
```

<a id="sym-1508662"></a>

## FTextureEvictionLRU::GetLeastRecent

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2112 · function

```
FOpenGLTexture * FTextureEvictionLRU::GetLeastRecent()
```

AST · строки 2112–2115

```
2114 Возвращает GetLRUContainer().GetLeastRecent()
```

<a id="sym-1508663"></a>

## FTextureEvictionParams::FTextureEvictionParams

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2118 · function

```
FTextureEvictionParams::FTextureEvictionParams(uint32 NumMips)
```

AST · строки 2118–2122

```
2118 Инициализирует — : bHasRestored(0), FrameLastRendered(0)
2120 Вызывает MipImageData.Reserve(NumMips)
2121 Вызывает MipImageData.SetNum(NumMips)
```

<a id="sym-1508664"></a>

## FTextureEvictionParams::~FTextureEvictionParams

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2124 · function

```
FTextureEvictionParams::~FTextureEvictionParams()
```

AST · строки 2124–2138

```
2126 Вызывает VERIFY_GL_SCOPE()
2128 Если (bHasRestored)
2130   Обновляет GTotalEvictedMipMemDuplicated операцией -= с GetTotalAllocated()
2133 Цикл — for (int i = MipImageData.Num() - 1; i >= 0; i--)
2135   Обновляет GTotalEvictedMipMemStored операцией -= с MipImageData[i].Num()
2137 Обновляет GTotalMipStoredCount операцией -= с MipImageData.Num()
```

<a id="sym-1508665"></a>

## FTextureEvictionParams::SetMipData

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2140 · function

```
void FTextureEvictionParams::SetMipData(uint32 MipIndex,const void * Data,uint32 Bytes)
```

AST · строки 2140–2157

```
2142 Вызывает checkf(Bytes, TEXT("FTextureEvictionParams::SetMipData: MipIndex %d, Data %p, Bytes %d)"), MipIndex, Data, Bytes)
2143 Вызывает ensure(MipIndex < (uint32)MipImageData.Num())
2145 Вызывает VERIFY_GL_SCOPE()
2146 Если (MipImageData[MipIndex].Num() == 0)
2148   Операция — GTotalMipStoredCount++
2150 Вызывает MipImageData[MipIndex].Reserve(Bytes)
2151 Вызывает MipImageData[MipIndex].SetNumUninitialized(Bytes)
2152 Если (Data)
2154   Вызывает FMemory::Memcpy(MipImageData[MipIndex].GetData(), Data, Bytes)
2156 Обновляет GTotalEvictedMipMemStored операцией += с Bytes
```

<a id="sym-1508666"></a>

## FTextureEvictionParams::CloneMipData

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2159 · function

```
void FTextureEvictionParams::CloneMipData(const FTextureEvictionParams & Src,uint32 InNumMips,int32 SrcOffset,int DstOffset)
```

AST · строки 2159–2177

```
2161 Вызывает VERIFY_GL_SCOPE()
2163 Объявляет — int32 MaxMip = FMath::Min((int32)InNumMips, (int32)Src.MipImageData.Num() - SrcOffset);
2164 Цикл — for (int32 MipIndex = 0; MipIndex < MaxMip; ++MipIndex)
2166   Если (MipImageData[MipIndex + DstOffset].Num())
2168     Вызывает checkNoEntry()
2170   Иначе
2172     Операция — GTotalMipStoredCount++
2174   Записывает в MipImageData[MipIndex + DstOffset] значение Src.MipImageData[MipIndex + SrcOffset]
2175   Обновляет GTotalEvictedMipMemStored операцией += с MipImageData[MipIndex + DstOffset].Num()
```

<a id="sym-1508667"></a>

## FTextureEvictionParams::ReleaseMipData

Source/Runtime/OpenGLDrv/Private/OpenGLTexture.cpp, строка 2179 · function

```
void FTextureEvictionParams::ReleaseMipData(uint32 RetainMips)
```

AST · строки 2179–2195

```
2181 Вызывает VERIFY_GL_SCOPE()
2183 Цикл — for (int i = MipImageData.Num() - 1 - RetainMips; i >= 0; i--)
2185   Обновляет GTotalEvictedMipMemStored операцией -= с MipImageData[i].Num()
2186   Обновляет GTotalMipStoredCount операцией -= с MipImageData[i].Num() ? 1 : 0
2187   Вызывает MipImageData[i].Empty()
2191 Если (RetainMips == 0)
2193   Вызывает MipImageData.Empty()
```

<a id="sym-1508668"></a>

## FOpenGLViewableResource::UpdateLinkedViews

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 10 · function

```
void FOpenGLViewableResource::UpdateLinkedViews()
```

AST · строки 10–16

```
12 Цикл — for (FOpenGLView* View = LinkedViews; View; View = View->Next())
14   Вызывает View->UpdateView()
```

<a id="sym-1508669"></a>

## BindGLTexBufferRange

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 19 · function

```
void BindGLTexBufferRange(GLenum Target,GLenum InternalFormat,GLuint Buffer,uint32 StartOffsetBytes,uint32 NumElements,uint32 Stride)
```

AST · строки 19–38

```
21 Если (StartOffsetBytes == 0 && NumElements == UINT32_MAX)
23   Вызывает FOpenGL::TexBuffer(Target, InternalFormat, Buffer)
25 Иначе
28   Объявляет — GLintptr Offset = StartOffsetBytes;
29   Объявляет — GLsizeiptr Size = NumElements * Stride;
31   Ветка препроцессора — #if DO_CHECK
32     Объявляет — GLint Alignment = FOpenGLBase::GetTextureBufferAlignment();
33     Вызывает check(Stride > 0 && Offset % Alignment == 0)
36   Вызывает FOpenGL::TexBufferRange(Target, InternalFormat, Buffer, Offset, Size)
```

<a id="sym-1508670"></a>

## FOpenGLShaderResourceView::FOpenGLShaderResourceView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 40 · function

```
FOpenGLShaderResourceView::FOpenGLShaderResourceView(FRHICommandListBase & RHICmdList,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 40–48

```
41 Инициализирует — : FRHIShaderResourceView(InResource, InViewDesc)
43 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { LinkHead(GetBaseResource()->LinkedViews); UpdateView(); })
```

<a id="sym-1508671"></a>

## FOpenGLShaderResourceView::FOpenGLShaderResourceView::__anonae11fc840102

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 44 · function

```
FOpenGLShaderResourceView::FOpenGLShaderResourceView::__anonae11fc840102(FRHICommandListBase&)
```

Лямбда AST · строки 44–47

```
43 Захват лямбды — [this]
45 Вызывает LinkHead(GetBaseResource()->LinkedViews)
46 Вызывает UpdateView()
```

<a id="sym-1508672"></a>

## FOpenGLShaderResourceView::GetBaseResource

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 50 · function

```
FOpenGLViewableResource * FOpenGLShaderResourceView::GetBaseResource() const
```

AST · строки 50–55

```
52 Возвращает IsBuffer() ? static_cast<FOpenGLViewableResource*>(FOpenGLDynamicRHI::ResourceCast(GetBuffer())) : static_cast<FOpenGLViewableResource*>(FOpenGLDynamicRHI::ResourceCast(GetTexture()))
```

<a id="sym-1508673"></a>

## FOpenGLShaderResourceView::UpdateView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 57 · function

```
void FOpenGLShaderResourceView::UpdateView()
```

AST · строки 57–143

```
59 Вызывает VERIFY_GL_SCOPE()
61 Вызывает Invalidate()
63 Если (ViewDesc.IsBuffer())
65   Объявляет — FOpenGLBuffer* Buffer = FOpenGLDynamicRHI::ResourceCast(GetBuffer());
66   Объявляет — auto const Info = ViewDesc.Buffer.SRV.GetViewInfo(Buffer);
68   Если (!Info.bNullView)
70     Выбор ветви — switch (Info.BufferType)
72       Ветка FRHIViewDesc::EBufferType::Typed
73         Записывает в Target значение GL_TEXTURE_BUFFER
74         Записывает в OwnsResource значение true
76         Вызывает FOpenGL::GenTextures(1, &Resource)
79         Вызывает FOpenGLDynamicRHI::Get().CachedSetupTextureStage( FOpenGL::GetMaxCombinedTextureImageUnits() - 1, GL_TEXTURE_BUFFER, Resource, -1, 1 )
87         Вызывает BindGLTexBufferRange( GL_TEXTURE_BUFFER, GOpenGLTextureFormats[Info.Format].InternalFormat[0], Buffer->Resource, Info.OffsetInBytes, Info.NumElements, GPixelFormats[Info.Format].BlockBytes )
95         Выходит из ближайшего цикла или switch — break;
97       Ветка FRHIViewDesc::EBufferType::Raw
98       Ветка FRHIViewDesc::EBufferType::Structured
100         Вызывает ensure(Info.OffsetInBytes == 0 && Info.SizeInBytes == Buffer->GetDesc().Size)
101         Записывает в Target значение GL_SHADER_STORAGE_BUFFER
102         Записывает в Resource значение Buffer->Resource
103         Выходит из ближайшего цикла или switch — break;
105       Ветка default
106         Вызывает checkNoEntry()
107         Выходит из ближайшего цикла или switch — break;
111 Иначе
113   Объявляет — FOpenGLTexture* Texture = FOpenGLDynamicRHI::ResourceCast(GetTexture());
114   Объявляет — auto const Info = ViewDesc.Texture.SRV.GetViewInfo(Texture);
116   Записывает в Target значение Texture->Target
117   Записывает в LimitMip значение Info.MipRange.Num == 1 ? Info.MipRange.First : -1
119   Вызывает ensureMsgf(Info.MipRange.ExclusiveLast() == Texture->GetDesc().NumMips, TEXT("OpenGL RHI does not currently implement creation of SRVs that don't include all mips in the mip tail."))
120   Вызывает ensureMsgf(Info.bAllSlices, TEXT("SRV array slice selection is currently unimplemented in OpenGL RHI."))
122   Объявляет — const bool bFormatsMatch = Info.Format == Texture->GetFormat() || Info.Format == PF_X24_G8;
124   Вызывает checkf(bFormatsMatch, TEXT("SRVs cannot modify the pixel format of a texture when texture views are unsupported."))
125   Записывает в Resource значение Texture->GetResource()
128   Если (Info.Format == PF_X24_G8)
131     Вызывает FOpenGLDynamicRHI::Get().CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, Target, Resource, LimitMip, Texture->GetNumMips())
134     Вызывает glTexParameteri(Target, GL_DEPTH_STENCIL_TEXTURE_MODE, GL_STENCIL_INDEX)
135     Вызывает glTexParameteri(Target, GL_TEXTURE_SWIZZLE_R, GL_ZERO)
136     Вызывает glTexParameteri(Target, GL_TEXTURE_SWIZZLE_G, GL_RED)
137     Вызывает glTexParameteri(Target, GL_TEXTURE_SWIZZLE_B, GL_ZERO)
138     Вызывает glTexParameteri(Target, GL_TEXTURE_SWIZZLE_A, GL_ZERO)
140     Записывает в Texture->bInStencilTextureMode значение true
```

<a id="sym-1508674"></a>

## FOpenGLShaderResourceView::Invalidate

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 145 · function

```
void FOpenGLShaderResourceView::Invalidate()
```

AST · строки 145–157

```
147 Если (Resource && OwnsResource)
149   Вызывает FOpenGLDynamicRHI::Get().InvalidateTextureResourceInCache(Resource)
150   Вызывает FOpenGL::DeleteTextures(1, &Resource)
153 Записывает в Resource значение GL_NONE
154 Записывает в Target значение GL_TEXTURE_BUFFER
155 Записывает в LimitMip значение -1
156 Записывает в OwnsResource значение false
```

<a id="sym-1508675"></a>

## FOpenGLShaderResourceView::~FOpenGLShaderResourceView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 159 · function

```
FOpenGLShaderResourceView::~FOpenGLShaderResourceView()
```

AST · строки 159–165

```
161 Вызывает VERIFY_GL_SCOPE()
163 Вызывает Unlink()
164 Вызывает Invalidate()
```

<a id="sym-1508676"></a>

## FOpenGLUnorderedAccessView::FOpenGLUnorderedAccessView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 167 · function

```
FOpenGLUnorderedAccessView::FOpenGLUnorderedAccessView(FRHICommandListBase & RHICmdList,FRHIViewableResource * InResource,FRHIViewDesc const & InViewDesc)
```

AST · строки 167–175

```
168 Инициализирует — : FRHIUnorderedAccessView(InResource, InViewDesc)
170 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListBase&) { LinkHead(GetBaseResource()->LinkedViews); UpdateView(); })
```

<a id="sym-1508677"></a>

## FOpenGLUnorderedAccessView::FOpenGLUnorderedAccessView::__anonae11fc840202

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 171 · function

```
FOpenGLUnorderedAccessView::FOpenGLUnorderedAccessView::__anonae11fc840202(FRHICommandListBase&)
```

Лямбда AST · строки 171–174

```
170 Захват лямбды — [this]
172 Вызывает LinkHead(GetBaseResource()->LinkedViews)
173 Вызывает UpdateView()
```

<a id="sym-1508678"></a>

## FOpenGLUnorderedAccessView::GetBaseResource

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 177 · function

```
FOpenGLViewableResource * FOpenGLUnorderedAccessView::GetBaseResource() const
```

AST · строки 177–182

```
179 Возвращает IsBuffer() ? static_cast<FOpenGLViewableResource*>(FOpenGLDynamicRHI::ResourceCast(GetBuffer())) : static_cast<FOpenGLViewableResource*>(FOpenGLDynamicRHI::ResourceCast(GetTexture()))
```

<a id="sym-1508679"></a>

## FOpenGLUnorderedAccessView::UpdateView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 184 · function

```
void FOpenGLUnorderedAccessView::UpdateView()
```

AST · строки 184–249

```
186 Вызывает VERIFY_GL_SCOPE()
188 Вызывает Invalidate()
190 Если (IsBuffer())
192   Объявляет — FOpenGLBuffer* Buffer = FOpenGLDynamicRHI::ResourceCast(GetBuffer());
193   Объявляет — auto const Info = ViewDesc.Buffer.UAV.GetViewInfo(Buffer);
195   Если (!Info.bNullView)
197     Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[Info.Format];
198     Записывает в this->UnrealFormat значение Info.Format
199     Записывает в this->Format значение GLFormat.InternalFormat[0]
201     Вызывает ensureMsgf(Info.SizeInBytes == Buffer->GetDesc().Size && Info.OffsetInBytes == 0, TEXT("Only whole-resource UAVs are currently implemented in OpenGL RHI"))
202     Вызывает checkf(!Info.bAppendBuffer && !Info.bAtomicCounter, TEXT("Atomic counter / append buffer not implemented in OpenGL RHI."))
204     Выбор ветви — switch (Info.BufferType)
206       Ветка FRHIViewDesc::EBufferType::Typed
208         Объявляет — GLuint TextureID = 0;
209         Вызывает FOpenGL::GenTextures(1, &TextureID)
212         Вызывает FOpenGLDynamicRHI::Get().CachedSetupTextureStage(FOpenGL::GetMaxCombinedTextureImageUnits() - 1, GL_TEXTURE_BUFFER, TextureID, -1, 1)
213         Вызывает FOpenGL::TexBuffer(GL_TEXTURE_BUFFER, GLFormat.InternalFormat[0], Buffer->Resource)
218         Записывает в this->Resource значение TextureID
219         Записывает в this->OwnsResource значение true
221         Выходит из ближайшего цикла или switch — break;
223       Ветка FRHIViewDesc::EBufferType::Structured
224       Ветка FRHIViewDesc::EBufferType::Raw
225         Записывает в this->BufferResource значение Buffer->Resource
226         Выходит из ближайшего цикла или switch — break;
228       Ветка default
229         Вызывает checkNoEntry()
230         Выходит из ближайшего цикла или switch — break;
234 Иначе
236   Объявляет — FOpenGLTexture* Texture = FOpenGLDynamicRHI::ResourceCast(GetTexture());
237   Объявляет — auto const Info = ViewDesc.Texture.UAV.GetViewInfo(Texture);
239   Вызывает ensureMsgf(Info.bAllSlices, TEXT("UAV array slice selection is currently unimplemented in OpenGL RHI."))
241   Объявляет — const FOpenGLTextureFormat& GLFormat = GOpenGLTextureFormats[Info.Format];
243   Вызывает check(!Texture->CanBeEvicted() && !Texture->IsEvicted())
244   Записывает в this->Resource значение Texture->GetResource()
245   Записывает в this->Format значение GLFormat.InternalFormat[0]
246   Записывает в this->UnrealFormat значение Info.Format
247   Записывает в this->Level значение Info.MipLevel
```

<a id="sym-1508680"></a>

## FOpenGLUnorderedAccessView::Invalidate

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 251 · function

```
void FOpenGLUnorderedAccessView::Invalidate()
```

AST · строки 251–264

```
253 Если (Resource && OwnsResource)
255   Вызывает FOpenGLDynamicRHI::Get().InvalidateTextureResourceInCache(Resource)
256   Вызывает FOpenGL::DeleteTextures(1, &Resource)
259 Записывает в Resource значение 0
260 Записывает в BufferResource значение 0
261 Записывает в Format значение 0
262 Записывает в UnrealFormat значение 0
263 Записывает в Level значение 0
```

<a id="sym-1508681"></a>

## FOpenGLUnorderedAccessView::~FOpenGLUnorderedAccessView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 266 · function

```
FOpenGLUnorderedAccessView::~FOpenGLUnorderedAccessView()
```

AST · строки 266–271

```
268 Вызывает VERIFY_GL_SCOPE()
269 Вызывает Unlink()
270 Вызывает Invalidate()
```

<a id="sym-1508682"></a>

## FOpenGLDynamicRHI::RHIClearUAVFloat

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 273 · function

```
void FOpenGLDynamicRHI::RHIClearUAVFloat(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FVector4f & Values)
```

AST · строки 273–320

```
275 Объявляет — FOpenGLUnorderedAccessView* UAV = ResourceCast(UnorderedAccessViewRHI);
278 Объявляет — TRHICommandList_RecursiveHazardous<FOpenGLDynamicRHI> RHICmdList(this);
280 Если (UAV->IsTexture())
282   Объявляет — FIntVector Size = UAV->GetTexture()->GetSizeXYZ();
284   Если (UAV->IsLayered())
286     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture3D, EClearReplacementValueType::Float, 4, false>(RHICmdList, UnorderedAccessViewRHI, Size.X, Size.Y, Size.Z, *reinterpret_cast<const float(*)[4]>(&Values))
288   Иначе
290     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2D, EClearReplacementValueType::Float, 4, false>(RHICmdList, UnorderedAccessViewRHI, Size.X, Size.Y, Size.Z, *reinterpret_cast<const float(*)[4]>(&Values))
293 Иначе
295   Если (UAV->UnrealFormat != 0)
298     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Buffer, EClearReplacementValueType::Float, 4, false>( RHICmdList , UnorderedAccessViewRHI , UAV->GetBufferSize() / GPixelFormats[UAV->UnrealFormat].BlockBytes , 1 , 1 , *reinterpret_cast<const float(*)[4]>(&Values) )
307   Иначе
310     Вызывает ClearUAVShader_T<EClearReplacementResourceType::StructuredBuffer, EClearReplacementValueType::Float, 1, false>( RHICmdList , UnorderedAccessViewRHI , UAV->GetBufferSize() / sizeof(float) , 1 , 1 , *reinterpret_cast<const float(*)[1]>(&Values) )
```

<a id="sym-1508683"></a>

## FOpenGLDynamicRHI::RHIClearUAVUint

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 322 · function

```
void FOpenGLDynamicRHI::RHIClearUAVUint(FRHIUnorderedAccessView * UnorderedAccessViewRHI,const FUintVector4 & Values)
```

AST · строки 322–368

```
324 Объявляет — FOpenGLUnorderedAccessView* UAV = ResourceCast(UnorderedAccessViewRHI);
326 Объявляет — TRHICommandList_RecursiveHazardous<FOpenGLDynamicRHI> RHICmdList(this);
328 Если (UAV->IsTexture())
330   Объявляет — FIntVector Size = UAV->GetTexture()->GetSizeXYZ();
332   Если (UAV->IsLayered())
334     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture3D, EClearReplacementValueType::Uint32, 4, false>(RHICmdList, UnorderedAccessViewRHI, Size.X, Size.Y, Size.Z, *reinterpret_cast<const uint32(*)[4]>(&Values))
336   Иначе
338     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Texture2D, EClearReplacementValueType::Uint32, 4, false>(RHICmdList, UnorderedAccessViewRHI, Size.X, Size.Y, Size.Z, *reinterpret_cast<const uint32(*)[4]>(&Values))
341 Иначе
343   Если (UAV->UnrealFormat != 0)
346     Вызывает ClearUAVShader_T<EClearReplacementResourceType::Buffer, EClearReplacementValueType::Uint32, 4, false>( RHICmdList , UnorderedAccessViewRHI , UAV->GetBufferSize() / GPixelFormats[UAV->UnrealFormat].BlockBytes , 1 , 1 , *reinterpret_cast<const uint32(*)[4]>(&Values) )
355   Иначе
358     Вызывает ClearUAVShader_T<EClearReplacementResourceType::StructuredBuffer, EClearReplacementValueType::Uint32, 1, false>( RHICmdList , UnorderedAccessViewRHI , UAV->GetBufferSize() / sizeof(uint32) , 1 , 1 , *reinterpret_cast<const uint32(*)[1]>(&Values) )
```

<a id="sym-1508684"></a>

## FOpenGLDynamicRHI::RHICreateShaderResourceView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 370 · function

```
FShaderResourceViewRHIRef FOpenGLDynamicRHI::RHICreateShaderResourceView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 370–373

```
372 Возвращает new FOpenGLShaderResourceView(RHICmdList, Resource, ViewDesc)
```

<a id="sym-1508685"></a>

## FOpenGLDynamicRHI::RHICreateUnorderedAccessView

Source/Runtime/OpenGLDrv/Private/OpenGLUAV.cpp, строка 375 · function

```
FUnorderedAccessViewRHIRef FOpenGLDynamicRHI::RHICreateUnorderedAccessView(class FRHICommandListBase & RHICmdList,FRHIViewableResource * Resource,FRHIViewDesc const & ViewDesc)
```

AST · строки 375–378

```
377 Возвращает new FOpenGLUnorderedAccessView(RHICmdList, Resource, ViewDesc)
```

<a id="sym-1508686"></a>

## IsSuballocatingUBOs

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 73 · function

```
bool IsSuballocatingUBOs()
```

AST · строки 73–82

```
75 Ветка препроцессора — #if SUBALLOCATED_CONSTANT_BUFFER
76   Если (!GUseEmulatedUniformBuffers)
78     Возвращает OpenGLConsoleVariables::RequestedUBOPoolSize != 0
81 Возвращает false
```

<a id="sym-1508687"></a>

## GetUBOPoolSize

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 84 · function

```
uint32 GetUBOPoolSize()
```

AST · строки 84–97

```
86 Объявляет — static uint32 UBOPoolSize = 0xFFFFFFFF;
88 Если ( UBOPoolSize == 0xFFFFFFFF )
90   Объявляет — GLint Alignment;
91   Вызывает glGetIntegerv( GL_UNIFORM_BUFFER_OFFSET_ALIGNMENT, &Alignment)
93   Записывает в UBOPoolSize значение (( OpenGLConsoleVariables::RequestedUBOPoolSize + Alignment - 1) / Alignment ) * Alignment
96 Возвращает UBOPoolSize
```

<a id="sym-1508688"></a>

## RemapBuckets

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 100 · function

```
void RemapBuckets()
```

AST · строки 100–124

```
102 Если (!IsSuballocatingUBOs())
104   Цикл — for (int32 Count = 0; Count < NUM_POOL_BUCKETS; Count++)
106     Вызывает UniformBufferSizeBuckets.Push(RequestedUniformBufferSizeBuckets[Count])
109 Иначе
111   Объявляет — GLint Alignment;
112   Вызывает glGetIntegerv( GL_UNIFORM_BUFFER_OFFSET_ALIGNMENT, &Alignment)
114   Цикл — for (int32 Count = 0; Count < NUM_POOL_BUCKETS; Count++)
116     Объявляет — uint32 AlignedSize = ((RequestedUniformBufferSizeBuckets[Count] + Alignment - 1) / Alignment ) * Alignment;
117     Если (!UniformBufferSizeBuckets.Contains(AlignedSize))
119       Вызывает UniformBufferSizeBuckets.Push(AlignedSize)
122   Вызывает UE_LOGF(LogRHI,Log,"Configured UBO bucket pool to %d buckets based on alignment of %d bytes", UniformBufferSizeBuckets.Num(), Alignment)
```

<a id="sym-1508689"></a>

## GetPoolBucketIndex

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 126 · function

```
uint32 GetPoolBucketIndex(uint32 NumBytes)
```

AST · строки 126–159

```
128 Если (UniformBufferSizeBuckets.Num() == 0)
130   Вызывает check(IsInRenderingThread())
131   Объявляет — FScopeLock Lock(&GGLUniformBufferPoolCS);
132   Вызывает RemapBuckets()
135 Вызывает check( UniformBufferSizeBuckets.Num() > 0)
137 Объявляет — unsigned long lower = 0;
138 Объявляет — unsigned long upper = UniformBufferSizeBuckets.Num();
139 Объявляет — unsigned long middle;
141 Тело цикла — do
143   Записывает в middle значение ( upper + lower ) >> 1
144   Если ( NumBytes <= UniformBufferSizeBuckets[middle-1] )
146     Записывает в upper значение middle
148   Иначе
150     Записывает в lower значение middle
141 Условие продолжения — ( upper - lower > 1 )
155 Вызывает check( NumBytes <= UniformBufferSizeBuckets[lower] )
156 Вызывает check( (lower == 0 ) || ( NumBytes > UniformBufferSizeBuckets[lower-1] ) )
158 Возвращает lower
```

<a id="sym-1508690"></a>

## GetPoolBucketSize

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 161 · function

```
uint32 GetPoolBucketSize(uint32 NumBytes)
```

AST · строки 161–164

```
163 Возвращает UniformBufferSizeBuckets[GetPoolBucketIndex(NumBytes)]
```

<a id="sym-1508691"></a>

## FUniformBufferDataFactory::Create

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 169 · function

```
FOpenGLEUniformBufferDataRef FUniformBufferDataFactory::Create(uint32 Size,GLuint & OutResource)
```

AST · строки 169–178

```
171 Объявляет — FScopeLock Lock(&GGLEmulatedUniformBufferDataFactoryCS);
172 Объявляет — static GLuint TempCounter = 0;
173 Записывает в OutResource значение ++TempCounter
175 Объявляет — FOpenGLEUniformBufferDataRef Buffer = new FOpenGLEUniformBufferData(Size);
176 Вызывает Entries.Add(OutResource, Buffer)
177 Возвращает Buffer
```

<a id="sym-1508692"></a>

## FUniformBufferDataFactory::Get

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 180 · function

```
FOpenGLEUniformBufferDataRef FUniformBufferDataFactory::Get(GLuint Resource)
```

AST · строки 180–186

```
182 Объявляет — FScopeLock Lock(&GGLEmulatedUniformBufferDataFactoryCS);
183 Объявляет — FOpenGLEUniformBufferDataRef* Buffer = Entries.Find(Resource);
184 Вызывает check(Buffer)
185 Возвращает *Buffer
```

<a id="sym-1508693"></a>

## FUniformBufferDataFactory::Destroy

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 188 · function

```
void FUniformBufferDataFactory::Destroy(GLuint Resource)
```

AST · строки 188–192

```
190 Объявляет — FScopeLock Lock(&GGLEmulatedUniformBufferDataFactoryCS);
191 Вызывает Entries.Remove(Resource)
```

<a id="sym-1508694"></a>

## ReleaseUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 218 · function

```
void ReleaseUniformBuffer(bool bEmulatedBufferData,GLuint Resource,uint32 AllocatedSize)
```

AST · строки 218–232

```
220 Вызывает VERIFY_GL_SCOPE()
221 Если (bEmulatedBufferData)
223   Вызывает UniformBufferDataFactory.Destroy(Resource)
225 Иначе
227   Вызывает check(Resource)
228   Вызывает FOpenGL::DeleteBuffers(1, &Resource)
229   Вызывает check(Resource != 0)
231 Вызывает OpenGLBufferStats::UpdateUniformBufferStats(AllocatedSize, false)
```

<a id="sym-1508695"></a>

## BeginFrame_UniformBufferPoolCleanup

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 235 · function

```
void BeginFrame_UniformBufferPoolCleanup()
```

AST · строки 235–328

```
237 Объявляет — FScopeLock Lock(&GGLUniformBufferPoolCS);
239 Объявляет — int32 NumToCleanThisFrame = 10;
241 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLUniformBufferCleanupTime)
243 Если (!IsSuballocatingUBOs())
246   Цикл — for( int32 StreamedIndex = 0; StreamedIndex < 2; ++StreamedIndex)
248     Цикл — for (int32 BucketIndex = 0; BucketIndex < UniformBufferSizeBuckets.Num(); BucketIndex++)
250       Цикл — for (int32 EntryIndex = GLUniformBufferPool[BucketIndex][StreamedIndex].Num() - 1; EntryIndex >= 0; EntryIndex--)
252         Объявляет — FPooledGLUniformBuffer& PoolEntry = GLUniformBufferPool[BucketIndex][StreamedIndex][EntryIndex];
254         Вызывает check(PoolEntry.Buffer)
257         Если (GFrameNumberRenderThread - PoolEntry.FrameFreed > 30)
259           Вызывает DEC_DWORD_STAT(STAT_OpenGLNumFreeUniformBuffers)
260           Вызывает DEC_MEMORY_STAT_BY(STAT_OpenGLFreeUniformBufferMemory, PoolEntry.CreatedSize)
261           Вызывает ReleaseUniformBuffer(false, PoolEntry.Buffer, PoolEntry.CreatedSize)
262           Вызывает GLUniformBufferPool[BucketIndex][StreamedIndex].RemoveAtSwap(EntryIndex)
264           Операция — --NumToCleanThisFrame
265           Если (NumToCleanThisFrame == 0)
267             Выходит из ближайшего цикла или switch — break;
272       Если (GUseEmulatedUniformBuffers && NumToCleanThisFrame != 0)
274         Цикл — for (int32 EntryIndex = GLEmulatedUniformBufferPool[BucketIndex][StreamedIndex].Num() - 1; EntryIndex >= 0; EntryIndex--)
276           Объявляет — FPooledGLUniformBuffer& PoolEntry = GLEmulatedUniformBufferPool[BucketIndex][StreamedIndex][EntryIndex];
278           Вызывает check(PoolEntry.Buffer)
281           Если (GFrameNumberRenderThread - PoolEntry.FrameFreed > 30)
283             Вызывает DEC_DWORD_STAT(STAT_OpenGLNumFreeUniformBuffers)
284             Вызывает DEC_MEMORY_STAT_BY(STAT_OpenGLFreeUniformBufferMemory, PoolEntry.CreatedSize)
285             Вызывает ReleaseUniformBuffer(true, PoolEntry.Buffer, PoolEntry.CreatedSize)
286             Вызывает GLEmulatedUniformBufferPool[BucketIndex][StreamedIndex].RemoveAtSwap(EntryIndex)
288             Операция — --NumToCleanThisFrame
289             Если (NumToCleanThisFrame == 0)
291               Выходит из ближайшего цикла или switch — break;
297       Если (NumToCleanThisFrame == 0)
299         Выходит из ближайшего цикла или switch — break;
303     Если (NumToCleanThisFrame == 0)
305       Выходит из ближайшего цикла или switch — break;
311 Объявляет — const int32 SafeFrameIndex = GFrameNumberRenderThread % NUM_SAFE_FRAMES;
314 Цикл — for( int32 StreamedIndex = 0; StreamedIndex < 2; ++StreamedIndex)
316   Цикл — for (int32 BucketIndex = 0; BucketIndex < UniformBufferSizeBuckets.Num(); BucketIndex++)
318     Вызывает GLUniformBufferPool[BucketIndex][StreamedIndex].Append(SafeGLUniformBufferPools[SafeFrameIndex][BucketIndex][StreamedIndex])
319     Вызывает SafeGLUniformBufferPools[SafeFrameIndex][BucketIndex][StreamedIndex].Reset()
321     Если (GUseEmulatedUniformBuffers)
323       Вызывает GLEmulatedUniformBufferPool[BucketIndex][StreamedIndex].Append(SafeGLEmulatedUniformBufferPools[SafeFrameIndex][BucketIndex][StreamedIndex])
324       Вызывает SafeGLEmulatedUniformBufferPools[SafeFrameIndex][BucketIndex][StreamedIndex].Reset()
```

<a id="sym-1508696"></a>

## IsPoolingEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 330 · function

```
bool IsPoolingEnabled()
```

AST · строки 330–335

```
332 Объявляет — static const auto CVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.UniformBufferPooling"));
333 Объявляет — int32 CVarValue = IsInParallelRenderingThread() ? CVar->GetValueOnRenderThread() : CVar->GetValueOnGameThread();
334 Возвращает CVarValue != 0
```

<a id="sym-1508697"></a>

## SuballocateUBO

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 347 · function

```
void SuballocateUBO(uint32 Size,GLuint & Resource,uint32 & Offset,uint8 * & Pointer)
```

AST · строки 347–397

```
349 Вызывает VERIFY_GL_SCOPE()
351 Вызывает check( Size <= GetUBOPoolSize())
353 Цикл — for ( int32 Buffer = 0; Buffer < UBOPool.Num(); Buffer++)
355   Объявляет — TUBOPoolBuffer &Pool = UBOPool[Buffer];
356   Если ( Size < (Pool.AllocatedSpace - Pool.ConsumedSpace))
358     Записывает в Resource значение Pool.Resource
359     Записывает в Offset значение Pool.ConsumedSpace
360     Записывает в Pointer значение Pool.Pointer ? Pool.Pointer + Offset : 0
361     Обновляет Pool.ConsumedSpace операцией += с Size
362     Завершает вызов без значения
367 Объявляет — TUBOPoolBuffer Pool;
369 Вызывает FOpenGL::GenBuffers( 1, &Pool.Resource)
371 Вызывает FOpenGLDynamicRHI::Get().CachedBindUniformBuffer(Pool.Resource)
373 Если (FOpenGL::SupportsBufferStorage() && OpenGLConsoleVariables::bUBODirectWrite)
375   Вызывает FOpenGL::BufferStorage( GL_UNIFORM_BUFFER, GetUBOPoolSize(), NULL, GL_MAP_WRITE_BIT | GL_MAP_PERSISTENT_BIT | GL_MAP_COHERENT_BIT )
376   Записывает в Pool.Pointer значение (uint8*)FOpenGL::MapBufferRange(GL_UNIFORM_BUFFER, 0, GetUBOPoolSize(), FOpenGL::EResourceLockMode::RLM_WriteOnlyPersistent)
378 Иначе
380   Вызывает glBufferData( GL_UNIFORM_BUFFER, GetUBOPoolSize(), 0, GL_DYNAMIC_DRAW)
381   Записывает в Pool.Pointer значение 0
384 Записывает в Pointer значение Pool.Pointer
386 Вызывает INC_MEMORY_STAT_BY(STAT_OpenGLFreeUniformBufferMemory, GetUBOPoolSize())
388 Записывает в Pool.ConsumedSpace значение Size
389 Записывает в Pool.AllocatedSpace значение GetUBOPoolSize()
391 Записывает в Resource значение Pool.Resource
392 Записывает в Offset значение 0
394 Вызывает UBOPool.Push(Pool)
396 Вызывает UE_LOGF(LogRHI,Log,"Allocated new buffer for uniform Pool %d buffers with %d bytes",UBOPool.Num(), UBOPool.Num()*GetUBOPoolSize())
```

<a id="sym-1508698"></a>

## UniqueUniformBufferID

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 399 · function

```
uint32 UniqueUniformBufferID()
```

AST · строки 399–404

```
402 Объявляет — static uint32 GUniqueUniformBufferID = 0;
403 Возвращает ++GUniqueUniformBufferID
```

<a id="sym-1508699"></a>

## FOpenGLUniformBuffer::FOpenGLUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 406 · function

```
FOpenGLUniformBuffer::FOpenGLUniformBuffer(const FRHIUniformBufferLayout * InLayout)
```

AST · строки 406–419

```
407 Инициализирует — : FRHIUniformBuffer(InLayout) , Resource(0) , Offset(0) , RangeSize(0) , PersistentlyMappedBuffer(nullptr) , UniqueID(UniqueUniformBufferID()) , AllocatedSize(0) , bStreamDraw(false) , bOwnsResource(true)
417 Записывает в bIsEmulatedUniformBuffer значение GUseEmulatedUniformBuffers && !EnumHasAnyFlags(InLayout->Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer|ERHIUniformBufferFlags::UniformView)
418 Записывает в RangeSize значение InLayout->ConstantBufferSize
```

<a id="sym-1508700"></a>

## FOpenGLUniformBuffer::SetGLUniformBufferParams

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 421 · function

```
void FOpenGLUniformBuffer::SetGLUniformBufferParams(GLuint InResource,uint32 InOffset,uint8 * InPersistentlyMappedBuffer,uint32 InAllocatedSize,FOpenGLEUniformBufferDataRef InEmulatedBuffer,bool bInStreamDraw)
```

AST · строки 421–432

```
423 Записывает в Resource значение InResource
424 Записывает в Offset значение InOffset
425 Записывает в PersistentlyMappedBuffer значение InPersistentlyMappedBuffer
426 Записывает в EmulatedBufferData значение InEmulatedBuffer
427 Записывает в AllocatedSize значение InAllocatedSize
428 Записывает в bStreamDraw значение bInStreamDraw
429 Записывает в bOwnsResource значение true
431 Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelAlloc(ELLMTracker::Default, ((uint8*)this)+1, InAllocatedSize))
```

<a id="sym-1508701"></a>

## FOpenGLUniformBuffer::~FOpenGLUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 434 · function

```
FOpenGLUniformBuffer::~FOpenGLUniformBuffer()
```

AST · строки 434–479

```
436 Вызывает VERIFY_GL_SCOPE()
438 Если (Resource != 0 && bOwnsResource)
440   Если (IsPoolingEnabled())
442     Объявляет — FPooledGLUniformBuffer NewEntry;
443     Записывает в NewEntry.Buffer значение Resource
444     Записывает в NewEntry.Offset значение Offset
445     Записывает в NewEntry.FrameFreed значение GFrameNumberRenderThread
446     Записывает в NewEntry.CreatedSize значение AllocatedSize
447     Записывает в NewEntry.PersistentlyMappedBuffer значение PersistentlyMappedBuffer
449     Объявляет — int StreamedIndex = bStreamDraw ? 1 : 0;
452     Объявляет — const int32 SafeFrameIndex = GFrameNumberRenderThread % NUM_SAFE_FRAMES;
453     Объявляет — const uint32 BucketIndex = GetPoolBucketIndex(AllocatedSize);
455     Вызывает check(AllocatedSize == UniformBufferSizeBuckets[BucketIndex])
458     Объявляет — FScopeLock Lock(&GGLUniformBufferPoolCS);
460     Если (GUseEmulatedUniformBuffers && !EnumHasAnyFlags(GetLayout().Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer))
462       Вызывает SafeGLEmulatedUniformBufferPools[SafeFrameIndex][BucketIndex][StreamedIndex].Add(NewEntry)
464     Иначе
466       Вызывает SafeGLUniformBufferPools[SafeFrameIndex][BucketIndex][StreamedIndex].Add(NewEntry)
468     Вызывает INC_DWORD_STAT(STAT_OpenGLNumFreeUniformBuffers)
469     Вызывает INC_MEMORY_STAT_BY(STAT_OpenGLFreeUniformBufferMemory, AllocatedSize)
471   Иначе
473     Вызывает ReleaseUniformBuffer(IsValidRef(EmulatedBufferData), Resource, AllocatedSize)
474     Записывает в Resource значение 0
477   Вызывает LLM_IF_ENABLED(FLowLevelMemTracker::Get().OnLowLevelFree(ELLMTracker::Default, ((uint8*)this)+1))
```

<a id="sym-1508702"></a>

## FOpenGLUniformBuffer::SetLayoutTable

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 482 · function

```
void FOpenGLUniformBuffer::SetLayoutTable(const void * Contents,EUniformBufferValidation Validation)
```

AST · строки 482–498

```
484 Если (GetLayout().Resources.Num())
486   Объявляет — int32 NumResources = GetLayout().Resources.Num();
487   Вызывает ResourceTable.Empty(NumResources)
488   Вызывает ResourceTable.AddZeroed(NumResources)
490   Если (Contents)
492     Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
494       Записывает в ResourceTable[Index] значение GetShaderParameterResourceRHI(Contents, GetLayout().Resources[Index].MemberOffset, GetLayout().Resources[Index].MemberType)
```

<a id="sym-1508703"></a>

## CopyDataToUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 501 · function

```
void CopyDataToUniformBuffer(FRHICommandListImmediate & RHICmdList,FOpenGLUniformBuffer * NewUniformBuffer,const void * Contents,uint32 ContentSize)
```

AST · строки 501–532

```
503 Объявляет — FOpenGLEUniformBufferDataRef EmulatedUniformDataRef = NewUniformBuffer->EmulatedBufferData;
504 Объявляет — uint8* PersistentlyMappedBuffer = NewUniformBuffer->PersistentlyMappedBuffer;
507 Если (IsValidRef(EmulatedUniformDataRef))
509   Вызывает FMemory::Memcpy(EmulatedUniformDataRef->Data.GetData(), Contents, ContentSize)
511 Иначе
511   Если (PersistentlyMappedBuffer)
513     Вызывает FMemory::Memcpy(PersistentlyMappedBuffer, Contents, ContentSize)
515   Иначе
517     Если (RHICmdList.IsTopOfPipe())
520       Объявляет — void* ConstantBufferCopy = RHICmdList.Alloc(ContentSize, 16);
521       Вызывает FMemory::Memcpy(ConstantBufferCopy, Contents, ContentSize)
523       Записывает в Contents значение ConstantBufferCopy
526     Вызывает RHICmdList.EnqueueLambda([ContentSize, Contents](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGL::BufferSubData(GL_UNIFORM_BUFFER, 0, ContentSize, Contents); })
```

<a id="sym-1508704"></a>

## CopyDataToUniformBuffer::__anon0acbdc920102

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 527 · function

```
CopyDataToUniformBuffer::__anon0acbdc920102(FRHICommandListImmediate&)
```

Лямбда AST · строки 527–530

```
526 Захват лямбды — [ContentSize, Contents]
528 Вызывает VERIFY_GL_SCOPE()
529 Вызывает FOpenGL::BufferSubData(GL_UNIFORM_BUFFER, 0, ContentSize, Contents)
```

<a id="sym-1508705"></a>

## CreateUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 534 · function

```
FUniformBufferRHIRef CreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST · строки 534–620

```
540 Вызывает check(Layout->Resources.Num() > 0 || Layout->ConstantBufferSize > 0)
542 Объявляет — FOpenGLUniformBuffer* NewUniformBuffer = new FOpenGLUniformBuffer(Layout);
544 Объявляет — const uint32 BucketIndex = GetPoolBucketIndex(Layout->ConstantBufferSize);
545 Объявляет — const uint32 SizeOfBufferToAllocate = UniformBufferSizeBuckets[BucketIndex];
546 Объявляет — const uint32 AllocatedSize = (SizeOfBufferToAllocate > 0) ? SizeOfBufferToAllocate : Layout->ConstantBufferSize;
549 Объявляет — FOpenGLEUniformBufferDataRef EmulatedUniformDataRef;
552 Объявляет — uint8* PersistentlyMappedBuffer = NULL;
554 Объявляет — bool bUseEmulatedUBs = GUseEmulatedUniformBuffers && !EnumHasAnyFlags(Layout->Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer);
556 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
559 Объявляет — const bool bStreamDraw = (Usage == UniformBuffer_SingleDraw || Usage == UniformBuffer_SingleFrame);
562 Если (bUseEmulatedUBs)
564   Объявляет — GLuint AllocatedResource = 0;
565   Объявляет — uint32 OffsetInBuffer = 0;
566   Записывает в EmulatedUniformDataRef значение UniformBufferDataFactory.Create(AllocatedSize, AllocatedResource)
567   Вызывает NewUniformBuffer->SetGLUniformBufferParams(AllocatedResource, OffsetInBuffer, PersistentlyMappedBuffer, AllocatedSize, EmulatedUniformDataRef, bStreamDraw)
569 Иначе
569   Если (IsSuballocatingUBOs())
571     Вызывает RHICmdList.EnqueueLambda([NewUniformBuffer, AllocatedSize, &PersistentlyMappedBuffer, &EmulatedUniformDataRef, bStreamDraw](FRHICommandListImmediate&) { GLuint AllocatedResource = 0; uint32 OffsetInBuffer = 0; SuballocateUBO(AllocatedSize, AllocatedResource, OffsetInBuffer, PersistentlyMappedBuffer); NewUniformBuffer->SetGLUniformBufferParams(AllocatedResource, OffsetInBuffer, PersistentlyMappedBuffer, AllocatedSize, EmulatedUniformDataRef, bStreamDraw); })
580   Иначе
582     Вызывает check(PersistentlyMappedBuffer == nullptr)
583     Вызывает RHICmdList.EnqueueLambda([NewUniformBuffer, AllocatedSize, PersistentlyMappedBuffer, EmulatedUniformDataRef, bStreamDraw](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); GLuint AllocatedResource = 0; uint32 OffsetInBuffer = 0; FOpenGL::GenBuffers(1, &AllocatedResource); FOpenGLDynamicRHI::Get().CachedBindUniformBuffer(AllocatedResource); glBufferData(GL_UNIFORM_BUFFER, AllocatedSize, NULL, bStreamDraw ? GL_STREAM_DRAW : GL_STATIC_DRAW); NewUniformBuffer->SetGLUniformBufferParams(AllocatedResource, OffsetInBuffer, nullptr, AllocatedSize, EmulatedUniformDataRef, bStreamDraw); })
596 Если (!bUseEmulatedUBs)
600   Если (RHICmdList.IsTopOfPipe() && IsSuballocatingUBOs())
602     Вызывает RHICmdList.ImmediateFlush(EImmediateFlushType::FlushRHIThread)
603     Операция — RHITHREAD_GLTRACE_BLOCKING
607 Вызывает OpenGLBufferStats::UpdateUniformBufferStats(AllocatedSize, true)
609 Вызывает check(!bUseEmulatedUBs || (IsValidRef(EmulatedUniformDataRef) && (EmulatedUniformDataRef->Data.Num() * EmulatedUniformDataRef->Data.GetTypeSize() == AllocatedSize)))
611 Если (Contents)
613   Вызывает CopyDataToUniformBuffer(RHICmdList, NewUniformBuffer, Contents, Layout->ConstantBufferSize)
617 Вызывает NewUniformBuffer->SetLayoutTable(Contents, Validation)
619 Возвращает NewUniformBuffer
```

<a id="sym-1508706"></a>

## CreateUniformBuffer::__anon0acbdc920202

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 572 · function

```
CreateUniformBuffer::__anon0acbdc920202(FRHICommandListImmediate&)
```

Лямбда AST · строки 572–578

```
571 Захват лямбды — [NewUniformBuffer, AllocatedSize, &PersistentlyMappedBuffer, &EmulatedUniformDataRef, bStreamDraw]
573 Объявляет — GLuint AllocatedResource = 0;
574 Объявляет — uint32 OffsetInBuffer = 0;
576 Вызывает SuballocateUBO(AllocatedSize, AllocatedResource, OffsetInBuffer, PersistentlyMappedBuffer)
577 Вызывает NewUniformBuffer->SetGLUniformBufferParams(AllocatedResource, OffsetInBuffer, PersistentlyMappedBuffer, AllocatedSize, EmulatedUniformDataRef, bStreamDraw)
```

<a id="sym-1508707"></a>

## CreateUniformBuffer::__anon0acbdc920302

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 584 · function

```
CreateUniformBuffer::__anon0acbdc920302(FRHICommandListImmediate&)
```

Лямбда AST · строки 584–592

```
583 Захват лямбды — [NewUniformBuffer, AllocatedSize, PersistentlyMappedBuffer, EmulatedUniformDataRef, bStreamDraw]
585 Вызывает VERIFY_GL_SCOPE()
586 Объявляет — GLuint AllocatedResource = 0;
587 Объявляет — uint32 OffsetInBuffer = 0;
588 Вызывает FOpenGL::GenBuffers(1, &AllocatedResource)
589 Вызывает FOpenGLDynamicRHI::Get().CachedBindUniformBuffer(AllocatedResource)
590 Вызывает glBufferData(GL_UNIFORM_BUFFER, AllocatedSize, NULL, bStreamDraw ? GL_STREAM_DRAW : GL_STATIC_DRAW)
591 Вызывает NewUniformBuffer->SetGLUniformBufferParams(AllocatedResource, OffsetInBuffer, nullptr, AllocatedSize, EmulatedUniformDataRef, bStreamDraw)
```

<a id="sym-1508708"></a>

## CreateUniformBufferView

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 622 · function

```
FOpenGLUniformBuffer * CreateUniformBufferView(FRHICommandListImmediate & RHICmdList,const FRHIUniformBufferLayout * Layout,const void * Contents)
```

AST · строки 622–666

```
624 Объявляет — FOpenGLUniformBuffer* UniformBufferView = nullptr;
626 Если (EnumHasAnyFlags(Layout->Flags, ERHIUniformBufferFlags::UniformView))
628   Записывает в UniformBufferView значение new FOpenGLUniformBuffer(Layout)
629   Вызывает UniformBufferView->SetLayoutTable(Contents, EUniformBufferValidation::None)
631   Объявляет — FRHIShaderResourceView* UniformViewSRV = nullptr;
632   Цикл — for (int32 Index = 0; Index < Layout->Resources.Num() && !UniformViewSRV; ++Index)
634     Объявляет — EUniformBufferBaseType ResourceBaseType = Layout->Resources[Index].MemberType;
635     Если (ResourceBaseType == UBMT_SRV || ResourceBaseType == UBMT_RDG_BUFFER_SRV)
638       Записывает в UniformViewSRV значение (FRHIShaderResourceView*)GetShaderParameterResourceRHI(Contents, Layout->Resources[Index].MemberOffset, ResourceBaseType)
642   Вызывает check(UniformViewSRV)
644   Вызывает RHICmdList.EnqueueLambda([UniformBufferView, UniformViewSRV](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGLBuffer* UBO = FOpenGLDynamicRHI::ResourceCast(UniformViewSRV->GetBuffer()); const FRHIViewDesc::FBufferSRV& SRVInfo = UniformViewSRV->GetDesc().Buffer.SRV; check(UBO->Resource); check(UBO->GetSize() >= PLATFORM_MAX_UNIFORM_BUFFER_RANGE); UniformBufferView->Resource = UBO->Resource; UniformBufferView->AllocatedSize = UBO->GetSize(); UniformBufferView->bOwnsResource = false; UniformBufferView->Offset = SRVInfo.OffsetInBytes; UniformBufferView->RangeSize = PLATFORM_MAX_UNIFORM_BUFFER_RANGE; UniformBufferView->PersistentlyMappedBuffer = nullptr; UniformBufferView->EmulatedBufferData = nullptr; UniformBufferView->bStreamDraw = false; })
665 Возвращает UniformBufferView
```

<a id="sym-1508709"></a>

## CreateUniformBufferView::__anon0acbdc920402

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 645 · function

```
CreateUniformBufferView::__anon0acbdc920402(FRHICommandListImmediate&)
```

Лямбда AST · строки 645–662

```
644 Захват лямбды — [UniformBufferView, UniformViewSRV]
646 Вызывает VERIFY_GL_SCOPE()
648 Объявляет — FOpenGLBuffer* UBO = FOpenGLDynamicRHI::ResourceCast(UniformViewSRV->GetBuffer());
649 Объявляет — const FRHIViewDesc::FBufferSRV& SRVInfo = UniformViewSRV->GetDesc().Buffer.SRV;
651 Вызывает check(UBO->Resource)
652 Вызывает check(UBO->GetSize() >= PLATFORM_MAX_UNIFORM_BUFFER_RANGE)
654 Записывает в UniformBufferView->Resource значение UBO->Resource
655 Записывает в UniformBufferView->AllocatedSize значение UBO->GetSize()
656 Записывает в UniformBufferView->bOwnsResource значение false
657 Записывает в UniformBufferView->Offset значение SRVInfo.OffsetInBytes
658 Записывает в UniformBufferView->RangeSize значение PLATFORM_MAX_UNIFORM_BUFFER_RANGE
659 Записывает в UniformBufferView->PersistentlyMappedBuffer значение nullptr
660 Записывает в UniformBufferView->EmulatedBufferData значение nullptr
661 Записывает в UniformBufferView->bStreamDraw значение false
```

<a id="sym-1508710"></a>

## FOpenGLDynamicRHI::RHICreateUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 668 · function

```
FUniformBufferRHIRef FOpenGLDynamicRHI::RHICreateUniformBuffer(const void * Contents,const FRHIUniformBufferLayout * Layout,EUniformBufferUsage Usage,EUniformBufferValidation Validation)
```

AST · строки 668–780

```
670 Объявляет — FRHICommandListImmediate& RHICmdList = FRHICommandListImmediate::Get();
676 Вызывает check(Layout->Resources.Num() > 0 || Layout->ConstantBufferSize > 0)
678 Если (Contents && Validation == EUniformBufferValidation::ValidateResources)
680   Вызывает ValidateShaderParameterResourcesRHI(Contents, *Layout)
684 Объявляет — FOpenGLUniformBuffer* UniformBufferView = CreateUniformBufferView(RHICmdList, Layout, Contents);
685 Если (UniformBufferView)
687   Возвращает UniformBufferView
690 Объявляет — bool bUseEmulatedUBs = GUseEmulatedUniformBuffers && !EnumHasAnyFlags(Layout->Flags, ERHIUniformBufferFlags::NoEmulatedUniformBuffer);
692 Объявляет — bool bStreamDraw = (Usage == UniformBuffer_SingleDraw || Usage == UniformBuffer_SingleFrame);
693 Объявляет — GLuint AllocatedResource = 0;
694 Объявляет — uint32 OffsetInBuffer = 0;
695 Объявляет — uint8* PersistentlyMappedBuffer = NULL;
696 Объявляет — uint32 AllocatedSize = 0;
697 Объявляет — FOpenGLEUniformBufferDataRef EmulatedUniformDataRef;
700 Если (Layout->ConstantBufferSize > 0)
702   Объявляет — uint32 SizeOfBufferToAllocate = 0;
703   Если (IsPoolingEnabled())
706     Объявляет — const uint32 BucketIndex = GetPoolBucketIndex(Layout->ConstantBufferSize);
707     Объявляет — int StreamedIndex = bStreamDraw ? 1 : 0;
709     Объявляет — FPooledGLUniformBuffer FreeBufferEntry;
710     Записывает в FreeBufferEntry.Buffer значение 0
711     Записывает в FreeBufferEntry.CreatedSize значение 0
712     Объявляет — bool bHasEntry = false;
714     Объявляет — FScopeLock Lock(&GGLUniformBufferPoolCS);
716     Объявляет — TArray<FPooledGLUniformBuffer>* PoolBucket;
718     Если (bUseEmulatedUBs)
720       Записывает в PoolBucket значение &GLEmulatedUniformBufferPool[BucketIndex][StreamedIndex]
722     Иначе
724       Записывает в PoolBucket значение &GLUniformBufferPool[BucketIndex][StreamedIndex]
727     Если (PoolBucket->Num() > 0)
730       Записывает в FreeBufferEntry значение PoolBucket->Pop()
731       Записывает в bHasEntry значение true
734     Если (bHasEntry)
736       Вызывает DEC_DWORD_STAT(STAT_OpenGLNumFreeUniformBuffers)
737       Вызывает DEC_MEMORY_STAT_BY(STAT_OpenGLFreeUniformBufferMemory, FreeBufferEntry.CreatedSize)
739       Записывает в AllocatedResource значение FreeBufferEntry.Buffer
740       Записывает в AllocatedSize значение FreeBufferEntry.CreatedSize
742       Если (bUseEmulatedUBs)
744         Записывает в EmulatedUniformDataRef значение UniformBufferDataFactory.Get(AllocatedResource)
746       Иначе
748         Вызывает RHICmdList.EnqueueLambda([AllocatedResource](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGLDynamicRHI::Get().CachedBindUniformBuffer(AllocatedResource); })
755     Иначе
757       Записывает в SizeOfBufferToAllocate значение UniformBufferSizeBuckets[BucketIndex]
762 Если (AllocatedSize == 0)
764   Возвращает CreateUniformBuffer(Contents, Layout, Usage, Validation)
767 Объявляет — FOpenGLUniformBuffer* NewUniformBuffer = new FOpenGLUniformBuffer(Layout);
768 Вызывает NewUniformBuffer->SetGLUniformBufferParams(AllocatedResource, OffsetInBuffer, PersistentlyMappedBuffer, AllocatedSize, EmulatedUniformDataRef, bStreamDraw)
770 Вызывает check(!bUseEmulatedUBs || (IsValidRef(EmulatedUniformDataRef) && (EmulatedUniformDataRef->Data.Num() * EmulatedUniformDataRef->Data.GetTypeSize() == AllocatedSize)))
771 Если (Contents)
773   Вызывает CopyDataToUniformBuffer(RHICmdList, NewUniformBuffer, Contents, Layout->ConstantBufferSize)
777 Вызывает NewUniformBuffer->SetLayoutTable(Contents, Validation)
779 Возвращает NewUniformBuffer
```

<a id="sym-1508711"></a>

## FOpenGLDynamicRHI::RHICreateUniformBuffer::__anon0acbdc920502

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 749 · function

```
FOpenGLDynamicRHI::RHICreateUniformBuffer::__anon0acbdc920502(FRHICommandListImmediate&)
```

Лямбда AST · строки 749–752

```
748 Захват лямбды — [AllocatedResource]
750 Вызывает VERIFY_GL_SCOPE()
751 Вызывает FOpenGLDynamicRHI::Get().CachedBindUniformBuffer(AllocatedResource)
```

<a id="sym-1508712"></a>

## UpdateUniformBufferContents

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 782 · function

```
void UpdateUniformBufferContents(FOpenGLUniformBuffer * UniformBuffer,const void * Contents,uint32 ConstantBufferSize)
```

AST · строки 782–803

```
784 Если (ConstantBufferSize > 0)
786   Объявляет — FOpenGLEUniformBufferDataRef EmulatedUniformDataRef = UniformBuffer->EmulatedBufferData;
787   Объявляет — uint8* PersistentlyMappedBuffer = UniformBuffer->PersistentlyMappedBuffer;
789   Если (IsValidRef(EmulatedUniformDataRef))
791     Вызывает FMemory::Memcpy(EmulatedUniformDataRef->Data.GetData(), Contents, ConstantBufferSize)
793   Иначе
793     Если (PersistentlyMappedBuffer)
795       Вызывает UE_LOGF(LogRHI, Fatal, "RHIUpdateUniformBuffer doesn't support PersistentlyMappedBuffer yet!")
797     Иначе
799       Вызывает FOpenGLDynamicRHI::Get().CachedBindUniformBuffer(UniformBuffer->Resource)
800       Вызывает FOpenGL::BufferSubData(GL_UNIFORM_BUFFER, 0, ConstantBufferSize, Contents)
```

<a id="sym-1508713"></a>

## FOpenGLDynamicRHI::RHIUpdateUniformBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 805 · function

```
void FOpenGLDynamicRHI::RHIUpdateUniformBuffer(FRHICommandListBase & RHICmdList,FRHIUniformBuffer * UniformBufferRHI,const void * Contents)
```

AST · строки 805–865

```
807 Объявляет — FOpenGLUniformBuffer* UniformBuffer = ResourceCast(UniformBufferRHI);
809 Объявляет — const FRHIUniformBufferLayout& Layout = UniformBufferRHI->GetLayout();
810 Вызывает ValidateShaderParameterResourcesRHI(Contents, Layout)
812 Объявляет — const int32 ConstantBufferSize = Layout.ConstantBufferSize;
813 Объявляет — const int32 NumResources = Layout.Resources.Num();
815 Вызывает check(UniformBuffer->GetResourceTable().Num() == NumResources)
817 Объявляет — uint32 NextUniqueID = UniqueUniformBufferID();
819 Если (RHICmdList.Bypass())
821   Вызывает UpdateUniformBufferContents(UniformBuffer, Contents, ConstantBufferSize)
823   Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
825     Записывает в UniformBuffer->GetResourceTable()[Index] значение GetShaderParameterResourceRHI(Contents, Layout.Resources[Index].MemberOffset, Layout.Resources[Index].MemberType)
828   Записывает в UniformBuffer->UniqueID значение NextUniqueID
830 Иначе
832   Объявляет — FRHIResource** CmdListResources = nullptr;
833   Объявляет — void* CmdListConstantBufferData = nullptr;
835   Если (NumResources > 0)
837     Записывает в CmdListResources значение (FRHIResource**)RHICmdList.Alloc(sizeof(FRHIResource*) * NumResources, alignof(FRHIResource*))
839     Цикл — for (int32 Index = 0; Index < NumResources; ++Index)
841       Объявляет — const auto Parameter = Layout.Resources[Index];
842       Записывает в CmdListResources[Index] значение GetShaderParameterResourceRHI(Contents, Parameter.MemberOffset, Parameter.MemberType)
846   Если (ConstantBufferSize > 0)
848     Записывает в CmdListConstantBufferData значение (void*)RHICmdList.Alloc(ConstantBufferSize, 16)
849     Вызывает FMemory::Memcpy(CmdListConstantBufferData, Contents, ConstantBufferSize)
852   Вызывает RHICmdList.EnqueueLambda([UniformBuffer, CmdListResources, NumResources, CmdListConstantBufferData, ConstantBufferSize, NextUniqueID](FRHICommandListBase&) { UpdateUniformBufferContents(UniformBuffer, CmdListConstantBufferData, ConstantBufferSize); // Update resource table. for (int32 ResourceIndex = 0; ResourceIndex < NumResources; ++ResourceIndex) { UniformBuffer->GetResourceTable()[ResourceIndex] = CmdListResources[ResourceIndex]; } UniformBuffer->UniqueID = NextUniqueID; })
863   Вызывает RHICmdList.RHIThreadFence(true)
```

<a id="sym-1508714"></a>

## FOpenGLDynamicRHI::RHIUpdateUniformBuffer::__anon0acbdc920602

Source/Runtime/OpenGLDrv/Private/OpenGLUniformBuffer.cpp, строка 853 · function

```
FOpenGLDynamicRHI::RHIUpdateUniformBuffer::__anon0acbdc920602(FRHICommandListBase&)
```

Лямбда AST · строки 853–862

```
852 Захват лямбды — [UniformBuffer, CmdListResources, NumResources, CmdListConstantBufferData, ConstantBufferSize, NextUniqueID]
854 Вызывает UpdateUniformBufferContents(UniformBuffer, CmdListConstantBufferData, ConstantBufferSize)
857 Цикл — for (int32 ResourceIndex = 0; ResourceIndex < NumResources; ++ResourceIndex)
859   Записывает в UniformBuffer->GetResourceTable()[ResourceIndex] значение CmdListResources[ResourceIndex]
861 Записывает в UniformBuffer->UniqueID значение NextUniqueID
```

<a id="sym-1508715"></a>

## SetOpenGLResourceName

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 13 · function

```
void SetOpenGLResourceName(FOpenGLTexture * Texture,const ANSICHAR * Name)
```

AST · строки 13–27

```
15 Ветка препроцессора — #if GLDEBUG_LABELS_ENABLED
16   Вызывает VERIFY_GL_SCOPE()
18   Если (Texture->IsEvicted())
20     Вызывает Texture->EvictionParamsPtr->SetDebugLabelName(Name)
22   Иначе
24     Вызывает FOpenGL::LabelObject(GL_TEXTURE, Texture->GetResource(), Name)
```

<a id="sym-1508716"></a>

## SetOpenGLResourceName

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 29 · function

```
void SetOpenGLResourceName(FOpenGLTexture * Texture,const TCHAR * Name)
```

AST · строки 29–35

```
31 Ветка препроцессора — #if GLDEBUG_LABELS_ENABLED
32   Объявляет — const FAnsiString AnsiName(Name);
33   Вызывает SetOpenGLResourceName(Texture, *AnsiName)
```

<a id="sym-1508717"></a>

## IsOGLDebugOutputEnabled

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 42 · function

```
bool IsOGLDebugOutputEnabled()
```

AST · строки 42–45

```
44 Возвращает GetOGLDebugOutputLevel() != 0
```

<a id="sym-1508718"></a>

## GetOGLDebugOutputLevel

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 47 · function

```
int32 GetOGLDebugOutputLevel()
```

AST · строки 47–69

```
49 Если (GOGLDebugOutputLevel < 0)
52   Если (FCommandLine::IsInitialized())
54     Объявляет — int32 DebugLevel = 0;
55     Записывает в GOGLDebugOutputLevel значение FParse::Value(FCommandLine::Get(), TEXT("OpenGLDebugLevel="), DebugLevel) ? DebugLevel : 0
57     Если (FParse::Param(FCommandLine::Get(), TEXT("openglDebug")))
59       Записывает в GOGLDebugOutputLevel значение 1
62   Иначе
64     Возвращает 0
68 Возвращает GOGLDebugOutputLevel
```

<a id="sym-1508719"></a>

## VerifyOpenGLResult

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 73 · function

```
void VerifyOpenGLResult(GLenum ErrorCode,const TCHAR * Msg1,const TCHAR * Msg2,const TCHAR * Filename,uint32 Line)
```

AST · строки 73–93

```
75 Если (ErrorCode != GL_NO_ERROR)
77   Объявляет — static const TCHAR* ErrorStrings[] = { TEXT("GL_INVALID_ENUM"), TEXT("GL_INVALID_VALUE"), TEXT("GL_INVALID_OPERATION"), TEXT("GL_STACK_OVERFLOW"), TEXT("GL_STACK_UNDERFLOW"), TEXT("GL_OUT_OF_MEMORY"), TEXT("GL_INVALID_FRAMEBUFFER_OPERATION_EXT"), TEXT("UNKNOWN ERROR") };
89   Объявляет — uint32 ErrorIndex = FMath::Min<uint32>(ErrorCode - GL_INVALID_ENUM, UE_ARRAY_COUNT(ErrorStrings) - 1);
90   Вызывает UE_LOGF(LogRHI,Warning,"%ls(%u): %ls%ls failed with error %ls (0x%x)", Filename,Line,Msg1,Msg2,ErrorStrings[ErrorIndex],ErrorCode)
```

<a id="sym-1508720"></a>

## GetOpenGLCubeFace

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 95 · function

```
GLenum GetOpenGLCubeFace(ECubeFace Face)
```

AST · строки 95–113

```
97 Выбор ветви — switch (Face)
99   Ветка CubeFace_PosX
100   Ветка default
101     Возвращает GL_TEXTURE_CUBE_MAP_POSITIVE_X
102   Ветка CubeFace_NegX
103     Возвращает GL_TEXTURE_CUBE_MAP_NEGATIVE_X
104   Ветка CubeFace_PosY
105     Возвращает GL_TEXTURE_CUBE_MAP_POSITIVE_Y
106   Ветка CubeFace_NegY
107     Возвращает GL_TEXTURE_CUBE_MAP_NEGATIVE_Y
108   Ветка CubeFace_PosZ
109     Возвращает GL_TEXTURE_CUBE_MAP_POSITIVE_Z
110   Ветка CubeFace_NegZ
111     Возвращает GL_TEXTURE_CUBE_MAP_NEGATIVE_Z
112 Операция — ;
```

<a id="sym-1508721"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 120 · prototype

```
DEFINE_STAT(STAT_OpenGLPresentTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508722"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 121 · prototype

```
DEFINE_STAT(STAT_OpenGLCreateTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508723"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 122 · prototype

```
DEFINE_STAT(STAT_OpenGLLockTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508724"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 123 · prototype

```
DEFINE_STAT(STAT_OpenGLUnlockTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508725"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 124 · prototype

```
DEFINE_STAT(STAT_OpenGLCopyTextureTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508726"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 125 · prototype

```
DEFINE_STAT(STAT_OpenGLCopyMipToMipAsyncTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508727"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 126 · prototype

```
DEFINE_STAT(STAT_OpenGLUploadTextureMipTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508728"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 127 · prototype

```
DEFINE_STAT(STAT_OpenGLCreateBoundShaderStateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508729"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 128 · prototype

```
DEFINE_STAT(STAT_OpenGLConstantBufferUpdateTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508730"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 129 · prototype

```
DEFINE_STAT(STAT_OpenGLUniformCommitTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508731"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 130 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderCompileTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508732"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 131 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderCompileVerifyTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508733"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 132 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLinkTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508734"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 133 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLinkVerifyTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508735"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 134 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderBindParameterTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508736"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 135 · prototype

```
DEFINE_STAT(STAT_OpenGLUniformBufferCleanupTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508737"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 136 · prototype

```
DEFINE_STAT(STAT_OpenGLEmulatedUniformBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508738"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 137 · prototype

```
DEFINE_STAT(STAT_OpenGLFreeUniformBufferMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508739"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 138 · prototype

```
DEFINE_STAT(STAT_OpenGLNumFreeUniformBuffers)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508740"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 139 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderFirstDrawTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508741"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 140 · prototype

```
DEFINE_STAT(STAT_OpenGLProgramBinaryMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508742"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 141 · prototype

```
DEFINE_STAT(STAT_OpenGLProgramCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508743"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 142 · prototype

```
DEFINE_STAT(STAT_OpenGLUseCachedProgramTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508744"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 143 · prototype

```
DEFINE_STAT(STAT_OpenGLCreateProgramFromBinaryTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508745"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 145 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUEvictTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508746"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 146 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUMissTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508747"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 147 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUProgramCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508748"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 148 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUEvictedProgramCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508749"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 149 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUMissCount)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508750"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 150 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUProgramMemory)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508751"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 151 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderLRUProgramMemoryMapped)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508752"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 154 · prototype

```
DEFINE_STAT(STAT_OpenGLDrawPrimitiveTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508753"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 155 · prototype

```
DEFINE_STAT(STAT_OpenGLDrawPrimitiveDriverTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508754"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 156 · prototype

```
DEFINE_STAT(STAT_OpenGLDrawPrimitiveUPTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508755"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 157 · prototype

```
DEFINE_STAT(STAT_OpenGLMapBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508756"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 158 · prototype

```
DEFINE_STAT(STAT_OpenGLUnmapBufferTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508757"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 159 · prototype

```
DEFINE_STAT(STAT_OpenGLShaderBindTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508758"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 160 · prototype

```
DEFINE_STAT(STAT_OpenGLTextureBindTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508759"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 161 · prototype

```
DEFINE_STAT(STAT_OpenGLUniformBindTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508760"></a>

## DEFINE_STAT

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 162 · prototype

```
DEFINE_STAT(STAT_OpenGLVBOSetupTime)
```

[Одноимённые определения макроса](macros.md#macro-451)

<a id="sym-1508761"></a>

## OpenGLBufferStats::UpdateUniformBufferStats

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 166 · function

```
void OpenGLBufferStats::UpdateUniformBufferStats(int64 BufferSize,bool bAllocating)
```

Передаёт управление UE::RHICore::UpdateGlobalUniformBufferStats с аргументами BufferSize, bAllocating. Сам вызов записан как отдельная инструкция.

AST · строки 166–169

```
168 Вызывает UE::RHICore::UpdateGlobalUniformBufferStats(BufferSize, bAllocating)
```

<a id="sym-1508762"></a>

## OpenGLBufferStats::UpdateBufferStats

Source/Runtime/OpenGLDrv/Private/OpenGLUtil.cpp, строка 171 · function

```
void OpenGLBufferStats::UpdateBufferStats(const FRHIBufferDesc & BufferDesc,bool bAllocating)
```

Передаёт управление UE::RHICore::UpdateGlobalBufferStats с аргументами BufferDesc, BufferDesc.Size, bAllocating. Сам вызов записан как отдельная инструкция.

AST · строки 171–174

```
173 Вызывает UE::RHICore::UpdateGlobalBufferStats(BufferDesc, BufferDesc.Size, bAllocating)
```

<a id="sym-1508763"></a>

## SetupGLElement

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 11 · function

```
void SetupGLElement(FOpenGLVertexElement & GLElement,GLenum Type,GLuint Size,bool bNormalized,bool bShouldConvertToFloat)
```

AST · строки 11–17

```
13 Записывает в GLElement.Type значение Type
14 Записывает в GLElement.Size значение Size
15 Записывает в GLElement.bNormalized значение bNormalized
16 Записывает в GLElement.bShouldConvertToFloat значение bShouldConvertToFloat
```

<a id="sym-1508764"></a>

## FOpenGLVertexDeclarationKey::FOpenGLVertexDeclarationKey

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 32 · function

```
FOpenGLVertexDeclarationKey::FOpenGLVertexDeclarationKey(const FVertexDeclarationElementList & InElements)
```

AST с фрагментами · строки 32–130

```
34 Объявляет — uint16 UsedStreamsMask = 0;
35 Вызывает FMemory::Memzero(StreamStrides)
37 Цикл — for(int32 ElementIndex = 0;ElementIndex < InElements.Num();ElementIndex++)
39   Объявляет — const FVertexElement& Element = InElements[ElementIndex];
40   Объявляет — FOpenGLVertexElement GLElement;
41   Записывает в GLElement.StreamIndex значение Element.StreamIndex
42   Записывает в GLElement.Offset значение Element.Offset
43   Записывает в GLElement.Divisor значение Element.bUseInstanceIndex ? 1 : 0
44   Записывает в GLElement.AttributeIndex значение Element.AttributeIndex
45   Записывает в GLElement.HashStride значение Element.Stride
46   Записывает в GLElement.Padding значение 0
47   Выбор ветви — switch(Element.Type)
49     Ветка VET_Float1
49       Вызывает SetupGLElement(GLElement, GL_FLOAT, 1, false, true)
49       Выходит из ближайшего цикла или switch — break;
50     Ветка VET_Float2
50       Вызывает SetupGLElement(GLElement, GL_FLOAT, 2, false, true)
50       Выходит из ближайшего цикла или switch — break;
51     Ветка VET_Float3
51       Вызывает SetupGLElement(GLElement, GL_FLOAT, 3, false, true)
51       Выходит из ближайшего цикла или switch — break;
52     Ветка VET_Float4
52       Вызывает SetupGLElement(GLElement, GL_FLOAT, 4, false, true)
52       Выходит из ближайшего цикла или switch — break;
53     Ветка VET_PackedNormal
53       Вызывает SetupGLElement(GLElement, GL_BYTE, 4, true, true)
53       Выходит из ближайшего цикла или switch — break;
54     Ветка VET_UByte4
54       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_BYTE, 4, false, false)
54       Выходит из ближайшего цикла или switch — break;
55     Ветка VET_UByte4N
55       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_BYTE, 4, true, true)
55       Выходит из ближайшего цикла или switch — break;
56     Ветка VET_Color
57       Если (FOpenGL::SupportsVertexArrayBGRA())
59         Вызывает SetupGLElement(GLElement, GL_UNSIGNED_BYTE, GL_BGRA, true, true)
61       Иначе
63         Вызывает SetupGLElement(GLElement, GL_UNSIGNED_BYTE, 4, true, true)
65       Выходит из ближайшего цикла или switch — break;
66     Ветка VET_Short2
66       Вызывает SetupGLElement(GLElement, GL_SHORT, 2, false, false)
66       Выходит из ближайшего цикла или switch — break;
67     Ветка VET_Short4
67       Вызывает SetupGLElement(GLElement, GL_SHORT, 4, false, false)
67       Выходит из ближайшего цикла или switch — break;
68     Ветка VET_Short2N
68       Вызывает SetupGLElement(GLElement, GL_SHORT, 2, true, true)
68       Выходит из ближайшего цикла или switch — break;
69     Ветка VET_Half2
69       Вызывает SetupGLElement(GLElement, GL_HALF_FLOAT, 2, false, true)
69       Выходит из ближайшего цикла или switch — break;
70     Ветка VET_Half4
70       Вызывает SetupGLElement(GLElement, GL_HALF_FLOAT, 4, false, true)
70       Выходит из ближайшего цикла или switch — break;
71     Ветка VET_Short4N
71       Вызывает SetupGLElement(GLElement, GL_SHORT, 4, true, true)
71       Выходит из ближайшего цикла или switch — break;
72     Ветка VET_UShort2
72       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_SHORT, 2, false, false)
72       Выходит из ближайшего цикла или switch — break;
73     Ветка VET_UShort4
73       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_SHORT, 4, false, false)
73       Выходит из ближайшего цикла или switch — break;
74     Ветка VET_UShort2N
74       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_SHORT, 2, true, true)
74       Выходит из ближайшего цикла или switch — break;
75     Ветка VET_UShort4N
75       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_SHORT, 4, true, true)
75       Выходит из ближайшего цикла или switch — break;
76     Ветка VET_URGB10A2N
76       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_INT_2_10_10_10_REV, 4, true, true)
76       Выходит из ближайшего цикла или switch — break;
77     Ветка VET_UInt
77       Вызывает SetupGLElement(GLElement, GL_UNSIGNED_INT, 1, false, false)
77       Выходит из ближайшего цикла или switch — break;
78     Ветка default
78       Вызывает UE_LOGF(LogRHI, Fatal,"Unknown RHI vertex element type %u",(uint8)InElements[ElementIndex].Type)
79   Операция — ;
81   Если ((UsedStreamsMask & 1 << Element.StreamIndex) != 0)
83     Вызывает ensure(StreamStrides[Element.StreamIndex] == Element.Stride)
85   Иначе
87     Записывает в UsedStreamsMask значение UsedStreamsMask | (1 << Element.StreamIndex)
88     Записывает в StreamStrides[Element.StreamIndex] значение Element.Stride
91   Вызывает VertexElements.Add(GLElement)
94 Операция — struct FCompareFOpenGLVertexElement { FORCEINLINE bool operator()( const FOpenGLVertexElement& A, const FOpenGLVertexElement& B ) const { if (A.StreamIndex < B.StreamIndex) { return true; } if (A.StreamIndex > B.StreamIndex) { return false; } if (A.Offset < B.Offset) { return true; } if (A.Offset > B.Offset) { return false; } if (A.AttributeIndex < B.AttributeIndex) { return true; } if (A.AttributeIndex > B.AttributeIndex) { return false; } return false; } }
126 Вызывает Algo::StableSort( VertexElements, FCompareFOpenGLVertexElement() )
128 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(VertexElements.GetData(),VertexElements.Num()*sizeof(FOpenGLVertexElement))
129 Записывает в Hash значение FCrc::MemCrc_DEPRECATED(StreamStrides, sizeof(StreamStrides), Hash)
```

<a id="sym-1508765"></a>

## FOpenGLVertexDeclarationKey::FOpenGLVertexDeclarationKey::FCompareFOpenGLVertexElement::operator ()

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 96 · function

```
bool FOpenGLVertexDeclarationKey::FOpenGLVertexDeclarationKey::FCompareFOpenGLVertexElement::operator ()(const FOpenGLVertexElement & A,const FOpenGLVertexElement & B) const
```

AST · строки 96–123

```
98 Если (A.StreamIndex < B.StreamIndex)
100   Возвращает true
102 Если (A.StreamIndex > B.StreamIndex)
104   Возвращает false
106 Если (A.Offset < B.Offset)
108   Возвращает true
110 Если (A.Offset > B.Offset)
112   Возвращает false
114 Если (A.AttributeIndex < B.AttributeIndex)
116   Возвращает true
118 Если (A.AttributeIndex > B.AttributeIndex)
120   Возвращает false
122 Возвращает false
```

<a id="sym-1508766"></a>

## GetTypeHash

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 134 · function

```
uint32 GetTypeHash(const FOpenGLVertexDeclarationKey & Key)
```

AST · строки 134–137

```
136 Возвращает Key.Hash
```

<a id="sym-1508767"></a>

## operator ==

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 140 · function

```
bool operator ==(const FOpenGLVertexElement & A,const FOpenGLVertexElement & B)
```

AST · строки 140–145

```
142 Возвращает A.Type == B.Type && A.StreamIndex == B.StreamIndex && A.Offset == B.Offset && A.Size == B.Size && A.Divisor == B.Divisor && A.bNormalized == B.bNormalized && A.AttributeIndex == B.AttributeIndex && A.bShouldConvertToFloat == B.bShouldConvertToFloat && A.HashStride == B.HashStride
```

<a id="sym-1508768"></a>

## operator ==

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 148 · function

```
bool operator ==(const FOpenGLVertexDeclarationKey & A,const FOpenGLVertexDeclarationKey & B)
```

Результат определяет оператор == для левого операнда A.VertexElements и правого операнда B.VertexElements.

AST · строки 148–151

```
150 Возвращает A.VertexElements == B.VertexElements
```

<a id="sym-1508769"></a>

## FOpenGLDynamicRHI::RHICreateVertexDeclaration

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 156 · function

```
FVertexDeclarationRHIRef FOpenGLDynamicRHI::RHICreateVertexDeclaration(const FVertexDeclarationElementList & Elements)
```

AST · строки 156–179

```
159 Объявляет — FOpenGLVertexDeclarationKey Key(Elements);
162 Объявляет — FVertexDeclarationRHIRef* VertexDeclarationRefPtr = GOpenGLVertexDeclarationCache.Find(Key);
163 Если (VertexDeclarationRefPtr == NULL)
166   Записывает в VertexDeclarationRefPtr значение &GOpenGLVertexDeclarationCache.Add(Key,new FOpenGLVertexDeclaration(Key.VertexElements, Key.StreamStrides))
168   Вызывает check(VertexDeclarationRefPtr)
169   Вызывает check(IsValidRef(*VertexDeclarationRefPtr))
173 Вызывает check(VertexDeclarationRefPtr)
174 Вызывает check(IsValidRef(*VertexDeclarationRefPtr))
175 Объявляет — FOpenGLVertexDeclaration* OpenGLVertexDeclaration = (FOpenGLVertexDeclaration*)VertexDeclarationRefPtr->GetReference();
176 Вызывает checkSlow(OpenGLVertexDeclaration->VertexElements == Key.VertexElements)
178 Возвращает *VertexDeclarationRefPtr
```

<a id="sym-1508770"></a>

## FOpenGLVertexDeclaration::GetInitializer

Source/Runtime/OpenGLDrv/Private/OpenGLVertexDeclaration.cpp, строка 181 · function

```
bool FOpenGLVertexDeclaration::GetInitializer(FVertexDeclarationElementList & Init)
```

AST · строки 181–348

```
183 Вызывает check(!Init.Num())
184 Цикл — for(int32 ElementIndex = 0;ElementIndex < VertexElements.Num();ElementIndex++)
186   Объявляет — FOpenGLVertexElement const& GLElement = VertexElements[ElementIndex];
187   Объявляет — FVertexElement Element;
188   Записывает в Element.StreamIndex значение GLElement.StreamIndex
189   Записывает в Element.Offset значение GLElement.Offset
190   Записывает в Element.bUseInstanceIndex значение GLElement.Divisor == 1
191   Записывает в Element.AttributeIndex значение GLElement.AttributeIndex
192   Записывает в Element.Stride значение GLElement.HashStride
194   Выбор ветви — switch(GLElement.Type)
196     Ветка GL_FLOAT
198       Выбор ветви — switch(GLElement.Size)
200         Ветка 1
201           Записывает в Element.Type значение VET_Float1
202           Выходит из ближайшего цикла или switch — break;
203         Ветка 2
204           Записывает в Element.Type значение VET_Float2
205           Выходит из ближайшего цикла или switch — break;
206         Ветка 3
207           Записывает в Element.Type значение VET_Float3
208           Выходит из ближайшего цикла или switch — break;
209         Ветка 4
210           Записывает в Element.Type значение VET_Float4
211           Выходит из ближайшего цикла или switch — break;
212         Ветка default
213           Вызывает check(false)
214           Выходит из ближайшего цикла или switch — break;
216       Выходит из ближайшего цикла или switch — break;
218     Ветка GL_UNSIGNED_BYTE
220       Если (GLElement.Size == 4)
223         Записывает в Element.Type значение (GLElement.bNormalized) ? VET_UByte4N : VET_UByte4
225       Иначе
225         Если (GLElement.Size == GL_BGRA)
227           Записывает в Element.Type значение VET_Color
229         Иначе
231           Вызывает check(false)
233       Выходит из ближайшего цикла или switch — break;
235     Ветка GL_BYTE
237       Если (GLElement.Size == 4)
240         Вызывает ensure(GLElement.bNormalized)
241         Записывает в Element.Type значение VET_PackedNormal
243       Иначе
245         Вызывает checkf(false, TEXT("Vertex Declaration GL_BYTE, Size=%d"), GLElement.Size)
247       Выходит из ближайшего цикла или switch — break;
249     Ветка GL_SHORT
251       Выбор ветви — switch(GLElement.Size)
253         Ветка 2
254           Если (GLElement.bNormalized)
256             Записывает в Element.Type значение VET_Short2N
258           Иначе
260             Записывает в Element.Type значение (!GLElement.bShouldConvertToFloat) ? VET_Short2 : VET_Half2
262           Выходит из ближайшего цикла или switch — break;
263         Ветка 4
264           Если (GLElement.bNormalized)
266             Записывает в Element.Type значение VET_Short4N
268           Иначе
270             Записывает в Element.Type значение (!GLElement.bShouldConvertToFloat) ? VET_Short4 : VET_Half4
272           Выходит из ближайшего цикла или switch — break;
273         Ветка default
274           Вызывает check(false)
275           Выходит из ближайшего цикла или switch — break;
277       Выходит из ближайшего цикла или switch — break;
279     Ветка препроцессора — #if defined(GL_HALF_FLOAT)
280       Ветка GL_HALF_FLOAT
282     Ветка препроцессора — #if defined(GL_HALF_FLOAT_OES)
283       Ветка GL_HALF_FLOAT_OES
286     Выбор ветви — switch(GLElement.Size)
288       Ветка 2
289         Записывает в Element.Type значение VET_Half2
290         Выходит из ближайшего цикла или switch — break;
291       Ветка 4
292         Записывает в Element.Type значение VET_Half4
293         Выходит из ближайшего цикла или switch — break;
294       Ветка default
295         Вызывает check(false)
296         Выходит из ближайшего цикла или switch — break;
298     Выходит из ближайшего цикла или switch — break;
300     Ветка GL_UNSIGNED_SHORT
302       Выбор ветви — switch(GLElement.Size)
304         Ветка 2
305           Если (GLElement.bNormalized)
307             Записывает в Element.Type значение VET_UShort2N
309           Иначе
311             Записывает в Element.Type значение VET_UShort2
313           Выходит из ближайшего цикла или switch — break;
314         Ветка 4
315           Если (GLElement.bNormalized)
317             Записывает в Element.Type значение VET_UShort4N
319           Иначе
321             Записывает в Element.Type значение VET_UShort4
323           Выходит из ближайшего цикла или switch — break;
324         Ветка default
325           Вызывает check(false)
326           Выходит из ближайшего цикла или switch — break;
328       Выходит из ближайшего цикла или switch — break;
330     Ветка GL_UNSIGNED_INT_2_10_10_10_REV
332       Записывает в Element.Type значение VET_URGB10A2N
333       Выходит из ближайшего цикла или switch — break;
335     Ветка GL_UNSIGNED_INT
337       Записывает в Element.Type значение VET_UInt
338       Выходит из ближайшего цикла или switch — break;
340     Ветка default
341       Вызывает checkf(false, TEXT("Unknown GLEnum 0x%x"), (int32)GLElement.Type)
342       Выходит из ближайшего цикла или switch — break;
344   Вызывает Init.Add(Element)
347 Возвращает true
```

<a id="sym-1508771"></a>

## CheckForGLErrors

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 30 · function

```
void CheckForGLErrors()
```

AST · строки 30–51

```
32 Ветка препроцессора — #if !UE_BUILD_SHIPPING
33   Если (GOpenGLPerFrameErrorCheck && IsOGLDebugOutputEnabled() == false && !ENABLE_VERIFY_GL)
35     Объявляет — int32 Error = PlatformGlGetError();
36     Если (Error != GL_NO_ERROR)
38       Выбор ветви — switch (GOpenGLPerFrameErrorCheck)
40         Ветка 1
41           Вызывает UE_LOGF(LogRHI, Error, "GL Error encountered during frame %d, glerror=0x%x. Set command line arg -OpenGLDebugLevel=1 for detailed debugging.", GFrameNumber, Error)
42           Выходит из ближайшего цикла или switch — break;
43         Ветка default
43           Вызывает checkNoEntry()
43           Операция — [[fallthrough]];
44         Ветка 2
45           Вызывает UE_LOGF(LogRHI, Fatal, "GL Error encountered during frame %d, glerror=0x%x. Set command line arg -OpenGLDebugLevel=1 for detailed debugging.", GFrameNumber, Error)
46           Выходит из ближайшего цикла или switch — break;
```

<a id="sym-1508772"></a>

## FOpenGLDynamicRHI::RHIGetSupportedResolution

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 53 · function

```
void FOpenGLDynamicRHI::RHIGetSupportedResolution(uint32 & Width,uint32 & Height)
```

Передаёт управление PlatformGetSupportedResolution с аргументами Width, Height. Сам вызов записан как отдельная инструкция.

AST · строки 53–56

```
55 Вызывает PlatformGetSupportedResolution(Width, Height)
```

<a id="sym-1508773"></a>

## FOpenGLDynamicRHI::RHIGetAvailableResolutions

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 58 · function

```
bool FOpenGLDynamicRHI::RHIGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 58–80

```
60 Объявляет — const bool Result = PlatformGetAvailableResolutions(Resolutions, bIgnoreRefreshRate);
61 Если (Result)
63   Вызывает Resolutions.Sort([](const FScreenResolutionRHI& L, const FScreenResolutionRHI& R) { if (L.Width != R.Width) { return L.Width < R.Width; } else if (L.Height != R.Height) { return L.Height < R.Height; } else { return L.RefreshRate < R.RefreshRate; } })
79 Возвращает Result
```

<a id="sym-1508774"></a>

## FOpenGLDynamicRHI::RHIGetAvailableResolutions::__anon6378c4980102

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 64 · function

```
FOpenGLDynamicRHI::RHIGetAvailableResolutions::__anon6378c4980102(const FScreenResolutionRHI& L, const FScreenResolutionRHI& R)
```

Лямбда AST · строки 64–77

```
63 Захват лямбды — []
65 Если (L.Width != R.Width)
67   Возвращает L.Width < R.Width
69 Иначе
69   Если (L.Height != R.Height)
71     Возвращает L.Height < R.Height
73   Иначе
75     Возвращает L.RefreshRate < R.RefreshRate
```

<a id="sym-1508775"></a>

## FOpenGLDynamicRHI::RHICreateViewport

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 85 · function

```
FViewportRHIRef FOpenGLDynamicRHI::RHICreateViewport(void * WindowHandle,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat PixelFormat)
```

AST · строки 85–89

```
87 Вызывает check(IsInGameThread())
88 Возвращает new FOpenGLViewport(this, WindowHandle, SizeX, SizeY, bIsFullscreen, PixelFormat)
```

<a id="sym-1508776"></a>

## FOpenGLDynamicRHI::RHIResizeViewport

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 91 · function

```
void FOpenGLDynamicRHI::RHIResizeViewport(FRHIViewport * ViewportRHI,uint32 SizeX,uint32 SizeY,bool bIsFullscreen,EPixelFormat)
```

AST · строки 91–95

```
93 Вызывает check(IsInGameThread())
94 Вызывает ResourceCast(ViewportRHI)->Resize(SizeX, SizeY, bIsFullscreen)
```

<a id="sym-1508777"></a>

## FOpenGLDynamicRHI::RHITick

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 97 · function

```
void FOpenGLDynamicRHI::RHITick(float DeltaTime)
```

AST · строки 97–99

```
98 Пустое тело функции.
```

<a id="sym-1508778"></a>

## FOpenGLDynamicRHI::RHIEndDrawingViewport

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 105 · function

```
void FOpenGLDynamicRHI::RHIEndDrawingViewport(FRHICommandListImmediate & RHICmdList,FRHIViewport * ViewportRHI,const FRHIPresentArgs & PresentArgs)
```

AST · строки 105–168

```
111 Вызывает RHICmdList.EnqueueLambda(TEXT("RHIEndDrawingViewport"), [this, ViewportRHI, PresentArgs](FRHICommandListImmediate&) { VERIFY_GL_SCOPE(); FOpenGLViewport* Viewport = ResourceCast(ViewportRHI); SCOPE_CYCLE_COUNTER(STAT_OpenGLPresentTime); { FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent); FOpenGLTexture* BackBuffer = Viewport->GetBackBuffer(); if (ContextState.bScissorEnabled) { ContextState.bScissorEnabled = false; glDisable(GL_SCISSOR_TEST); } bool bNeedFinishFrame = PlatformBlitToViewport(*this, PlatformDevice, *Viewport, BackBuffer->GetSizeX(), BackBuffer->GetSizeY(), PresentArgs.bPresent, PresentArgs.bLockToVsync ); // Always consider the Framebuffer in the rendering context dirty after the blit ContextState.Framebuffer = -1; if (bNeedFinishFrame) { static const auto CFinishFrameVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FinishCurrentFrame")); int32 FinishCurrentFrame = CFinishFrameVar->GetValueOnRenderThread(); if (FinishCurrentFrame == 0) { // Wait for the GPU to finish rendering the previous frame before finishing this frame. Viewport->WaitForFrameEventCompletion(); Viewport->IssueFrameEvent(); } else if (FinishCurrentFrame > 0) { // Finish current frame immediately to reduce latency Viewport->IssueFrameEvent(); Viewport->WaitForFrameEventCompletion(); } else if (FinishCurrentFrame < 0) { //No frame wait } } } EndFrameTick(); CheckForGLErrors(); })
```

<a id="sym-1508779"></a>

## FOpenGLDynamicRHI::RHIEndDrawingViewport::__anon6378c4980202

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 112 · function

```
FOpenGLDynamicRHI::RHIEndDrawingViewport::__anon6378c4980202(FRHICommandListImmediate&)
```

Лямбда AST · строки 112–167

```
111 Захват лямбды — [this, ViewportRHI, PresentArgs]
113 Вызывает VERIFY_GL_SCOPE()
115 Объявляет — FOpenGLViewport* Viewport = ResourceCast(ViewportRHI);
117 Вызывает SCOPE_CYCLE_COUNTER(STAT_OpenGLPresentTime)
119 Объявляет — FRenderThreadIdleScope IdleScope(ERenderThreadIdleTypes::WaitingForGPUPresent);
121 Объявляет — FOpenGLTexture* BackBuffer = Viewport->GetBackBuffer();
123 Если (ContextState.bScissorEnabled)
125   Записывает в ContextState.bScissorEnabled значение false
126   Вызывает glDisable(GL_SCISSOR_TEST)
129 Объявляет — bool bNeedFinishFrame = PlatformBlitToViewport(*this, PlatformDevice, *Viewport, BackBuffer->GetSizeX(), BackBuffer->GetSizeY(), PresentArgs.bPresent, PresentArgs.bLockToVsync );
138 Записывает в ContextState.Framebuffer значение -1
140 Если (bNeedFinishFrame)
142   Объявляет — static const auto CFinishFrameVar = IConsoleManager::Get().FindTConsoleVariableDataInt(TEXT("r.FinishCurrentFrame"));
143   Объявляет — int32 FinishCurrentFrame = CFinishFrameVar->GetValueOnRenderThread();
145   Если (FinishCurrentFrame == 0)
148     Вызывает Viewport->WaitForFrameEventCompletion()
149     Вызывает Viewport->IssueFrameEvent()
151   Иначе
151     Если (FinishCurrentFrame > 0)
154       Вызывает Viewport->IssueFrameEvent()
155       Вызывает Viewport->WaitForFrameEventCompletion()
157     Иначе
157       Если (FinishCurrentFrame < 0)
164 Вызывает EndFrameTick()
166 Вызывает CheckForGLErrors()
```

<a id="sym-1508780"></a>

## FOpenGLDynamicRHI::RHIGetViewportBackBuffer

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 170 · function

```
FTextureRHIRef FOpenGLDynamicRHI::RHIGetViewportBackBuffer(FRHIViewport * ViewportRHI)
```

AST · строки 170–174

```
172 Объявляет — FOpenGLViewport* Viewport = ResourceCast(ViewportRHI);
173 Возвращает Viewport->GetBackBuffer()
```

<a id="sym-1508781"></a>

## FOpenGLViewport::FOpenGLViewport

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 177 · function

```
FOpenGLViewport::FOpenGLViewport(FOpenGLDynamicRHI * InOpenGLRHI,void * InWindowHandle,uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen,EPixelFormat PreferredPixelFormat)
```

AST с фрагментами · строки 177–230

```
178 Инициализирует — : OpenGLRHI(InOpenGLRHI) , OpenGLContext(NULL) , SizeX(0) , SizeY(0) , bIsFullscreen(false) , PixelFormat(PreferredPixelFormat) , bIsValid(true) , WindowHandle(InWindowHandle)
187 Вызывает check(OpenGLRHI)
188 Ветка препроцессора — #if !PLATFORM_ANDROID
189   Вызывает check(InWindowHandle)
191 Вызывает check(IsInGameThread())
194 Вызывает PlatformGlGetError()
196 Записывает в OpenGLContext значение PlatformCreateOpenGLContext(OpenGLRHI->PlatformDevice, WindowHandle)
198 Ветка препроцессора — #if PLATFORM_ANDROID
199   Если (!FAndroidMisc::UseNewWindowBehavior())
201     Записывает в WindowHandle значение nullptr
202     Записывает в OpenGLSurfaceContext значение AndroidEGL::GetInstance()->FindSurfaceContextFromWindow(nullptr)
203     Ветка препроцессора — #if DO_CHECK
204       Объявляет — FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer();
206       Вызывает check(Viewports.Get().IsEmpty())
209   Фрагмент с неоднозначным синтаксисом — else
212 Вызывает check(WindowHandle)
213 Записывает в OpenGLSurfaceContext значение PlatformCreateOpenGLSurfaceContext(OpenGLContext, WindowHandle)
216 Вызывает Resize(InSizeX, InSizeY, bInIsFullscreen)
219 Объявляет — FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer();
220 Вызывает Viewports.Get().Add(this)
223 Вызывает ENQUEUE_RENDER_COMMAND(CreateFrameSyncEvent)([this](FRHICommandListImmediate& RHICmdList) { RHICmdList.EnqueueLambda([this](FRHICommandListImmediate&) { FrameSyncEvent = MakeUnique<FOpenGLEventQuery>(); }); })
```

<a id="sym-1508782"></a>

## FOpenGLViewport::FOpenGLViewport::__anon6378c4980302

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 224 · function

```
FOpenGLViewport::FOpenGLViewport::__anon6378c4980302(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 224–229

```
223 Захват лямбды — [this]
225 Вызывает RHICmdList.EnqueueLambda([this](FRHICommandListImmediate&) { FrameSyncEvent = MakeUnique<FOpenGLEventQuery>(); })
```

<a id="sym-1508783"></a>

## FOpenGLViewport::FOpenGLViewport::__anon6378c4980302::__anon6378c4980402

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 226 · function

```
FOpenGLViewport::FOpenGLViewport::__anon6378c4980302::__anon6378c4980402(FRHICommandListImmediate&)
```

Лямбда AST · строки 226–228

```
225 Захват лямбды — [this]
227 Записывает в FrameSyncEvent значение MakeUnique<FOpenGLEventQuery>()
```

<a id="sym-1508784"></a>

## FOpenGLViewport::~FOpenGLViewport

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 232 · function

```
FOpenGLViewport::~FOpenGLViewport()
```

AST · строки 232–255

```
234 Вызывает VERIFY_GL_SCOPE()
237 Объявляет — FOpenGLDynamicRHI::FGLViewportContainer Viewports = FOpenGLDynamicRHI::Get().GetViewportContainer();
238 Вызывает Viewports.Get().Remove(this)
241 Если (bIsFullscreen)
243   Вызывает PlatformRestoreDesktopDisplayMode()
247 Вызывает BackBuffer.SafeRelease()
248 Вызывает check(!IsValidRef(BackBuffer))
250 Записывает в FrameSyncEvent значение nullptr
251 Вызывает PlatformDestroyOpenGLSurfaceContext(OpenGLRHI->PlatformDevice, OpenGLContext, OpenGLSurfaceContext)
252 Вызывает PlatformDestroyOpenGLContext(OpenGLRHI->PlatformDevice, OpenGLContext)
254 Записывает в OpenGLContext значение NULL
```

<a id="sym-1508785"></a>

## FOpenGLViewport::WaitForFrameEventCompletion

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 257 · function

```
void FOpenGLViewport::WaitForFrameEventCompletion()
```

AST · строки 257–261

```
259 Вызывает VERIFY_GL_SCOPE()
260 Вызывает FrameSyncEvent->WaitForCompletion()
```

<a id="sym-1508786"></a>

## FOpenGLViewport::IssueFrameEvent

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 263 · function

```
void FOpenGLViewport::IssueFrameEvent()
```

AST · строки 263–267

```
265 Вызывает VERIFY_GL_SCOPE()
266 Вызывает FrameSyncEvent->IssueEvent()
```

<a id="sym-1508787"></a>

## FOpenGLViewport::Resize

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 269 · function

```
void FOpenGLViewport::Resize(uint32 InSizeX,uint32 InSizeY,bool bInIsFullscreen)
```

AST · строки 269–309

```
271 Вызывает check(IsInGameThread())
272 Если ((InSizeX == SizeX) && (InSizeY == SizeY) && (bInIsFullscreen == bIsFullscreen))
274   Завершает вызов без значения
277 Записывает в SizeX значение InSizeX
278 Записывает в SizeY значение InSizeY
279 Объявляет — bool bWasFullscreen = bIsFullscreen;
280 Записывает в bIsFullscreen значение bInIsFullscreen
282 Вызывает ENQUEUE_RENDER_COMMAND(ResizeViewport)([this, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen](FRHICommandListImmediate& RHICmdList) { if (IsValidRef(CustomPresent)) { CustomPresent->OnBackBufferResize(); } BackBuffer.SafeRelease(); // when the rest of the engine releases it, its framebuffers will be released too (those the engine knows about) BackBuffer = PlatformCreateBuiltinBackBuffer(OpenGLRHI, OpenGLSurfaceContext, InSizeX, InSizeY); if (!BackBuffer) { const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FOpenGLViewport"), InSizeX, InSizeY, PixelFormat) .SetClearValue(FClearValueBinding::Transparent) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ResolveTargetable) .DetermineInititialState(); BackBuffer = new FOpenGLTexture(Desc); BackBuffer->Initialize(RHICmdList); } RHICmdList.EnqueueLambda([this, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen](FRHICommandListImmediate&) { PlatformResizeGLContext(OpenGLRHI->PlatformDevice, OpenGLContext, OpenGLSurfaceContext, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen, BackBuffer->Target, BackBuffer->GetResource()); }); })
```

<a id="sym-1508788"></a>

## FOpenGLViewport::Resize::__anon6378c4980502

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 283 · function

```
FOpenGLViewport::Resize::__anon6378c4980502(FRHICommandListImmediate& RHICmdList)
```

Лямбда AST · строки 283–308

```
282 Захват лямбды — [this, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen]
284 Если (IsValidRef(CustomPresent))
286   Вызывает CustomPresent->OnBackBufferResize()
289 Вызывает BackBuffer.SafeRelease()
291 Записывает в BackBuffer значение PlatformCreateBuiltinBackBuffer(OpenGLRHI, OpenGLSurfaceContext, InSizeX, InSizeY)
292 Если (!BackBuffer)
294   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("FOpenGLViewport"), InSizeX, InSizeY, PixelFormat) .SetClearValue(FClearValueBinding::Transparent) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::ResolveTargetable) .DetermineInititialState();
300   Записывает в BackBuffer значение new FOpenGLTexture(Desc)
301   Вызывает BackBuffer->Initialize(RHICmdList)
304 Вызывает RHICmdList.EnqueueLambda([this, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen](FRHICommandListImmediate&) { PlatformResizeGLContext(OpenGLRHI->PlatformDevice, OpenGLContext, OpenGLSurfaceContext, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen, BackBuffer->Target, BackBuffer->GetResource()); })
```

<a id="sym-1508789"></a>

## FOpenGLViewport::Resize::__anon6378c4980502::__anon6378c4980602

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 305 · function

```
FOpenGLViewport::Resize::__anon6378c4980502::__anon6378c4980602(FRHICommandListImmediate&)
```

Лямбда AST · строки 305–307

```
304 Захват лямбды — [this, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen]
306 Вызывает PlatformResizeGLContext(OpenGLRHI->PlatformDevice, OpenGLContext, OpenGLSurfaceContext, InSizeX, InSizeY, bInIsFullscreen, bWasFullscreen, BackBuffer->Target, BackBuffer->GetResource())
```

<a id="sym-1508790"></a>

## FOpenGLViewport::GetNativeWindow

Source/Runtime/OpenGLDrv/Private/OpenGLViewport.cpp, строка 311 · function

```
void * FOpenGLViewport::GetNativeWindow(void ** AddParam) const
```

Возвращает результат PlatformGetWindow с аргументами OpenGLContext, AddParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 311–314

```
313 Возвращает PlatformGetWindow(OpenGLContext, AddParam)
```

<a id="sym-1508791"></a>

## FWindowsOpenGL::InitDebugContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 21 · function

```
void FWindowsOpenGL::InitDebugContext()
```

AST · строки 21–25

```
23 Объявляет — extern bool GRunningUnderRenderDoc;
24 Записывает в bDebugContext значение glIsEnabled(GL_DEBUG_OUTPUT) != GL_FALSE || GRunningUnderRenderDoc
```

<a id="sym-1508792"></a>

## FWindowsOpenGL::LabelObject

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 27 · function

```
void FWindowsOpenGL::LabelObject(GLenum Type,GLuint Object,const ANSICHAR * Name)
```

AST · строки 27–33

```
29 Если (glObjectLabel && bDebugContext)
31   Вызывает glObjectLabel(Type, Object, -1, Name)
```

<a id="sym-1508793"></a>

## FWindowsOpenGL::PushGroupMarker

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 35 · function

```
void FWindowsOpenGL::PushGroupMarker(const ANSICHAR * Name)
```

AST · строки 35–41

```
37 Если (glPushDebugGroup && bDebugContext)
39   Вызывает glPushDebugGroup(GL_DEBUG_SOURCE_APPLICATION, 1, FCStringAnsi::Strlen(Name), Name)
```

<a id="sym-1508794"></a>

## FWindowsOpenGL::PopGroupMarker

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 43 · function

```
void FWindowsOpenGL::PopGroupMarker()
```

AST · строки 43–49

```
45 Если (glPopDebugGroup && bDebugContext)
47   Вызывает glPopDebugGroup()
```

<a id="sym-1508795"></a>

## FWindowsOpenGL::TexStorage2D

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 51 · function

```
bool FWindowsOpenGL::TexStorage2D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLenum Format,GLenum Type,ETextureCreateFlags Flags)
```

AST · строки 51–62

```
53 Если (glTexStorage2D != NULL)
55   Вызывает glTexStorage2D(Target, Levels, InternalFormat, Width, Height)
56   Возвращает true
58 Иначе
60   Возвращает false
```

<a id="sym-1508796"></a>

## FWindowsOpenGL::TexStorage2DMultisample

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 64 · function

```
bool FWindowsOpenGL::TexStorage2DMultisample(GLenum Target,GLsizei Samples,GLint InternalFormat,GLsizei Width,GLsizei Height,GLboolean FixedSampleLocations)
```

AST · строки 64–75

```
66 Если (glTexStorage2DMultisample != NULL)
68   Вызывает glTexStorage2DMultisample(Target, Samples, InternalFormat, Width, Height, FixedSampleLocations)
69   Возвращает true
71 Иначе
73   Возвращает false
```

<a id="sym-1508797"></a>

## FWindowsOpenGL::TexStorage3D

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 77 · function

```
void FWindowsOpenGL::TexStorage3D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLenum Type)
```

AST · строки 77–103

```
79 Если (glTexStorage3D)
81   Вызывает glTexStorage3D(Target, Levels, InternalFormat, Width, Height, Depth)
83 Иначе
85   Объявляет — const bool bArrayTexture = Target == GL_TEXTURE_2D_ARRAY || Target == GL_TEXTURE_CUBE_MAP_ARRAY;
87   Цикл — for (uint32 MipIndex = 0; MipIndex < uint32(Levels); MipIndex++)
89     Вызывает glTexImage3D( Target, MipIndex, InternalFormat, FMath::Max<uint32>(1, (Width >> MipIndex)), FMath::Max<uint32>(1, (Height >> MipIndex)), (bArrayTexture) ? Depth : FMath::Max<uint32>(1, (Depth >> MipIndex)), 0, Format, Type, NULL )
```

<a id="sym-1508798"></a>

## FWindowsOpenGL::CopyImageSubData

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 105 · function

```
void FWindowsOpenGL::CopyImageSubData(GLuint SrcName,GLenum SrcTarget,GLint SrcLevel,GLint SrcX,GLint SrcY,GLint SrcZ,GLuint DstName,GLenum DstTarget,GLint DstLevel,GLint DstX,GLint DstY,GLint DstZ,GLsizei Width,GLsizei Height,GLsizei Depth)
```

Передаёт управление glCopyImageSubData с аргументами SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth. Сам вызов записан как отдельная инструкция.

AST · строки 105–108

```
107 Вызывает glCopyImageSubData(SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth)
```

<a id="sym-1508799"></a>

## FWindowsOpenGL::SupportsBufferStorage

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 110 · function

```
bool FWindowsOpenGL::SupportsBufferStorage()
```

Результат определяет оператор != для левого операнда glBufferStorage и правого операнда NULL.

AST · строки 110–113

```
112 Возвращает glBufferStorage != NULL
```

<a id="sym-1508800"></a>

## FWindowsOpenGL::SupportsDepthBoundsTest

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 115 · function

```
bool FWindowsOpenGL::SupportsDepthBoundsTest()
```

Результат определяет оператор != для левого операнда glDepthBoundsEXT и правого операнда NULL.

AST · строки 115–118

```
117 Возвращает glDepthBoundsEXT != NULL
```

<a id="sym-1508801"></a>

## FWindowsOpenGL::BufferStorage

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 120 · function

```
void FWindowsOpenGL::BufferStorage(GLenum Target,GLsizeiptr Size,const void * Data,GLbitfield Flags)
```

Передаёт управление glBufferStorage с аргументами Target, Size, Data, Flags. Сам вызов записан как отдельная инструкция.

AST · строки 120–123

```
122 Вызывает glBufferStorage(Target, Size, Data, Flags)
```

<a id="sym-1508802"></a>

## FWindowsOpenGL::DepthBounds

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 125 · function

```
void FWindowsOpenGL::DepthBounds(GLfloat Min,GLfloat Max)
```

Передаёт управление glDepthBoundsEXT с аргументами Min, Max. Сам вызов записан как отдельная инструкция.

AST · строки 125–128

```
127 Вызывает glDepthBoundsEXT(Min, Max)
```

<a id="sym-1508803"></a>

## FWindowsOpenGL::GetTextureSamplerHandle

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 130 · function

```
GLuint64 FWindowsOpenGL::GetTextureSamplerHandle(GLuint Texture,GLuint Sampler)
```

Возвращает результат glGetTextureSamplerHandleARB с аргументами Texture, Sampler. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 130–133

```
132 Возвращает glGetTextureSamplerHandleARB(Texture, Sampler)
```

<a id="sym-1508804"></a>

## FWindowsOpenGL::GetTextureHandle

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 135 · function

```
GLuint64 FWindowsOpenGL::GetTextureHandle(GLuint Texture)
```

Возвращает результат glGetTextureHandleARB с аргументами Texture. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает glGetTextureHandleARB(Texture)
```

<a id="sym-1508805"></a>

## FWindowsOpenGL::MakeTextureHandleResident

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 140 · function

```
void FWindowsOpenGL::MakeTextureHandleResident(GLuint64 TextureHandle)
```

Передаёт управление glMakeTextureHandleResidentARB с аргументами TextureHandle. Сам вызов записан как отдельная инструкция.

AST · строки 140–143

```
142 Вызывает glMakeTextureHandleResidentARB(TextureHandle)
```

<a id="sym-1508806"></a>

## FWindowsOpenGL::MakeTextureHandleNonResident

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 145 · function

```
void FWindowsOpenGL::MakeTextureHandleNonResident(GLuint64 TextureHandle)
```

Передаёт управление glMakeTextureHandleNonResidentARB с аргументами TextureHandle. Сам вызов записан как отдельная инструкция.

AST · строки 145–148

```
147 Вызывает glMakeTextureHandleNonResidentARB(TextureHandle)
```

<a id="sym-1508807"></a>

## FWindowsOpenGL::UniformHandleui64

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 150 · function

```
void FWindowsOpenGL::UniformHandleui64(GLint Location,GLuint64 Value)
```

Передаёт управление glUniformHandleui64ARB с аргументами Location, Value. Сам вызов записан как отдельная инструкция.

AST · строки 150–153

```
152 Вызывает glUniformHandleui64ARB(Location, Value)
```

<a id="sym-1508808"></a>

## FWindowsOpenGL::SupportsProgramBinary

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 155 · function

```
bool FWindowsOpenGL::SupportsProgramBinary()
```

Результат определяет оператор != для левого операнда glProgramBinary и правого операнда nullptr.

AST · строки 155–158

```
157 Возвращает glProgramBinary != nullptr
```

<a id="sym-1508809"></a>

## FWindowsOpenGL::GetProgramBinary

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 160 · function

```
void FWindowsOpenGL::GetProgramBinary(GLuint Program,GLsizei BufSize,GLsizei * Length,GLenum * BinaryFormat,void * Binary)
```

Передаёт управление glGetProgramBinary с аргументами Program, BufSize, Length, BinaryFormat, Binary. Сам вызов записан как отдельная инструкция.

AST · строки 160–163

```
162 Вызывает glGetProgramBinary(Program, BufSize, Length, BinaryFormat, Binary)
```

<a id="sym-1508810"></a>

## FWindowsOpenGL::ProgramBinary

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 165 · function

```
void FWindowsOpenGL::ProgramBinary(GLuint Program,GLenum BinaryFormat,const void * Binary,GLsizei Length)
```

Передаёт управление glProgramBinary с аргументами Program, BinaryFormat, Binary, Length. Сам вызов записан как отдельная инструкция.

AST · строки 165–168

```
167 Вызывает glProgramBinary(Program, BinaryFormat, Binary, Length)
```

<a id="sym-1508811"></a>

## FWindowsOpenGL::GetShaderPlatform

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 203 · function

```
EShaderPlatform FWindowsOpenGL::GetShaderPlatform()
```

AST · строки 203–206

```
205 Возвращает SP_OPENGL_PCES3_1
```

<a id="sym-1508812"></a>

## FWindowsOpenGL::InitDebugContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 208 · function

```
void FWindowsOpenGL::InitDebugContext()
```

AST · строки 208–211

```
210 Записывает в bDebugContext значение glIsEnabled(GL_DEBUG_OUTPUT) != GL_FALSE
```

<a id="sym-1508813"></a>

## FWindowsOpenGL::LabelObject

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 213 · function

```
void FWindowsOpenGL::LabelObject(GLenum Type,GLuint Object,const ANSICHAR * Name)
```

AST · строки 213–219

```
215 Если (glObjectLabelKHR && bDebugContext)
217   Вызывает glObjectLabelKHR(Type, Object, -1, Name)
```

<a id="sym-1508814"></a>

## FWindowsOpenGL::PushGroupMarker

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 221 · function

```
void FWindowsOpenGL::PushGroupMarker(const ANSICHAR * Name)
```

AST · строки 221–227

```
223 Если (glPushDebugGroupKHR && bDebugContext)
225   Вызывает glPushDebugGroupKHR(GL_DEBUG_SOURCE_APPLICATION, 1, -1, Name)
```

<a id="sym-1508815"></a>

## FWindowsOpenGL::PopGroupMarker

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 229 · function

```
void FWindowsOpenGL::PopGroupMarker()
```

AST · строки 229–235

```
231 Если (glPopDebugGroupKHR && bDebugContext)
233   Вызывает glPopDebugGroupKHR()
```

<a id="sym-1508816"></a>

## FWindowsOpenGL::TexStorage2D

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 237 · function

```
bool FWindowsOpenGL::TexStorage2D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLenum Format,GLenum Type,ETextureCreateFlags Flags)
```

AST · строки 237–248

```
239 Если (glTexStorage2D != NULL)
241   Вызывает glTexStorage2D(Target, Levels, InternalFormat, Width, Height)
242   Возвращает true
244 Иначе
246   Возвращает false
```

<a id="sym-1508817"></a>

## FWindowsOpenGL::TexStorage3D

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 250 · function

```
void FWindowsOpenGL::TexStorage3D(GLenum Target,GLint Levels,GLint InternalFormat,GLsizei Width,GLsizei Height,GLsizei Depth,GLenum Format,GLenum Type)
```

AST · строки 250–276

```
252 Если (glTexStorage3D)
254   Вызывает glTexStorage3D(Target, Levels, InternalFormat, Width, Height, Depth)
256 Иначе
258   Объявляет — const bool bArrayTexture = Target == GL_TEXTURE_2D_ARRAY || Target == GL_TEXTURE_CUBE_MAP_ARRAY;
260   Цикл — for (uint32 MipIndex = 0; MipIndex < uint32(Levels); MipIndex++)
262     Вызывает glTexImage3D( Target, MipIndex, InternalFormat, FMath::Max<uint32>(1, (Width >> MipIndex)), FMath::Max<uint32>(1, (Height >> MipIndex)), (bArrayTexture) ? Depth : FMath::Max<uint32>(1, (Depth >> MipIndex)), 0, Format, Type, NULL )
```

<a id="sym-1508818"></a>

## FWindowsOpenGL::CopyImageSubData

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGL.h, строка 278 · function

```
void FWindowsOpenGL::CopyImageSubData(GLuint SrcName,GLenum SrcTarget,GLint SrcLevel,GLint SrcX,GLint SrcY,GLint SrcZ,GLuint DstName,GLenum DstTarget,GLint DstLevel,GLint DstX,GLint DstY,GLint DstZ,GLsizei Width,GLsizei Height,GLsizei Depth)
```

Передаёт управление glCopyImageSubData с аргументами SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth. Сам вызов записан как отдельная инструкция.

AST · строки 278–281

```
280 Вызывает glCopyImageSubData(SrcName, SrcTarget, SrcLevel, SrcX, SrcY, SrcZ, DstName, DstTarget, DstLevel, DstX, DstY, DstZ, Width, Height, Depth)
```

<a id="sym-1508819"></a>

## ENUM_GL_ENTRYPOINTS_ALL

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLFunctions.cpp, строка 6 · prototype

```
ENUM_GL_ENTRYPOINTS_ALL(DEFINE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-510)

<a id="sym-1508820"></a>

## ENUM_GL_ENTRYPOINTS_ALL

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLFunctions.h, строка 391 · prototype

```
ENUM_GL_ENTRYPOINTS_ALL(DECLARE_GL_ENTRYPOINTS)
```

[Одноимённые определения макроса](macros.md#macro-510)

<a id="sym-1508821"></a>

## ContextMakeCurrent

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 18 · function

```
void ContextMakeCurrent(HDC DC,HGLRC RC)
```

AST · строки 18–26

```
20 Объявляет — BOOL Result = wglMakeCurrent(DC, RC);
21 Если (!Result)
23   Записывает в Result значение wglMakeCurrent(nullptr, nullptr)
25 Вызывает check(Result)
```

<a id="sym-1508822"></a>

## GetCurrentContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 28 · function

```
HGLRC GetCurrentContext()
```

Возвращает результат wglGetCurrentContext без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 28–31

```
30 Возвращает wglGetCurrentContext()
```

<a id="sym-1508823"></a>

## FScopeContext::FScopeContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 55 · function

```
FScopeContext::FScopeContext(FPlatformOpenGLContext * Context)
```

AST · строки 55–71

```
57 Вызывает check(Context)
58 Записывает в PrevDC значение wglGetCurrentDC()
59 Записывает в PrevContext значение GetCurrentContext()
60 Записывает в bSameDC значение (PrevDC == Context->DeviceContext)
61 Записывает в bSameDCAndContext значение (PrevContext == Context->OpenGLContext) && bSameDC
62 Если (!bSameDCAndContext)
69   Вызывает ContextMakeCurrent(Context->DeviceContext, Context->OpenGLContext)
```

<a id="sym-1508824"></a>

## FScopeContext::~FScopeContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 73 · function

```
FScopeContext::~FScopeContext(void)
```

AST · строки 73–87

```
75 Если (!bSameDCAndContext)
78   Если (PrevContext)
80     Вызывает ContextMakeCurrent(PrevDC, PrevContext)
82   Иначе
84     Вызывает ContextMakeCurrent(NULL, NULL)
```

<a id="sym-1508825"></a>

## FScopeContext::ContextWasAlreadyActive

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 89 · function

```
bool FScopeContext::ContextWasAlreadyActive() const
```

AST · строки 89–92

```
91 Возвращает bSameDCAndContext
```

<a id="sym-1508826"></a>

## FScopeContext::ContextsShareSameDC

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 94 · function

```
bool FScopeContext::ContextsShareSameDC() const
```

AST · строки 94–97

```
96 Возвращает bSameDC
```

<a id="sym-1508827"></a>

## PlatformDummyGLWndproc

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 109 · function

```
LRESULT CALLBACK PlatformDummyGLWndproc(HWND hWnd,uint32 Message,WPARAM wParam,LPARAM lParam)
```

Возвращает результат DefWindowProc с аргументами hWnd, Message, wParam, lParam. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 109–112

```
111 Возвращает DefWindowProc(hWnd, Message, wParam, lParam)
```

<a id="sym-1508828"></a>

## PlatformInitPixelFormatForDevice

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 117 · function

```
void PlatformInitPixelFormatForDevice(HDC DeviceContext,bool bTryIsDummyContext)
```

AST · строки 117–143

```
120 Объявляет — PIXELFORMATDESCRIPTOR PixelFormatDesc;
121 Вызывает FMemory::Memzero(PixelFormatDesc)
122 Записывает в PixelFormatDesc.nSize значение sizeof(PIXELFORMATDESCRIPTOR)
123 Записывает в PixelFormatDesc.nVersion значение 1
124 Записывает в PixelFormatDesc.dwFlags значение PFD_DRAW_TO_WINDOW | PFD_SUPPORT_OPENGL | PFD_DOUBLEBUFFER
125 Записывает в PixelFormatDesc.iPixelType значение PFD_TYPE_RGBA
126 Записывает в PixelFormatDesc.cColorBits значение 32
127 Записывает в PixelFormatDesc.cDepthBits значение 0
128 Записывает в PixelFormatDesc.cStencilBits значение 0
129 Записывает в PixelFormatDesc.iLayerType значение PFD_MAIN_PLANE
131 Объявляет — static bool bRequestedQuadBufferStereo = FParse::Param(FCommandLine::Get(), TEXT("quad_buffer_stereo"));
132 Если (bRequestedQuadBufferStereo)
134   Записывает в PixelFormatDesc.dwFlags значение PixelFormatDesc.dwFlags | PFD_STEREO
138 Объявляет — int32 PixelFormat = ChoosePixelFormat(DeviceContext, &PixelFormatDesc);
139 Если (!PixelFormat || !SetPixelFormat(DeviceContext, PixelFormat, &PixelFormatDesc))
141   Вызывает UE_LOGF(LogRHI, Fatal, "Failed to set pixel format for device context.")
```

<a id="sym-1508829"></a>

## PlatformCreateDummyGLWindow

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 148 · function

```
void PlatformCreateDummyGLWindow(FPlatformOpenGLContext * OutContext)
```

AST · строки 148–194

```
150 Объявляет — const TCHAR* WindowClassName = TEXT("DummyGLWindow");
153 Объявляет — static bool bInitializedWindowClass = false;
154 Если (!bInitializedWindowClass)
156   Объявляет — WNDCLASS wc;
158   Записывает в bInitializedWindowClass значение true
159   Вызывает FMemory::Memzero(wc)
160   Записывает в wc.style значение CS_OWNDC
161   Записывает в wc.lpfnWndProc значение PlatformDummyGLWndproc
162   Записывает в wc.cbClsExtra значение 0
163   Записывает в wc.cbWndExtra значение 0
164   Записывает в wc.hInstance значение NULL
165   Записывает в wc.hIcon значение NULL
166   Записывает в wc.hCursor значение NULL
167   Записывает в wc.hbrBackground значение (HBRUSH)(COLOR_MENUTEXT)
168   Записывает в wc.lpszMenuName значение NULL
169   Записывает в wc.lpszClassName значение WindowClassName
170   Объявляет — ATOM ClassAtom = ::RegisterClass(&wc);
171   Вызывает check(ClassAtom)
174 Объявляет — int32 WinX = 0;
175 Объявляет — int32 WinY = 0;
176 Вызывает FParse::Value(FCommandLine::Get(), TEXT("WinX="), WinX)
177 Вызывает FParse::Value(FCommandLine::Get(), TEXT("WinY="), WinY)
180 Записывает в OutContext->WindowHandle значение CreateWindowEx( WS_EX_WINDOWEDGE, WindowClassName, NULL, WS_POPUP, WinX, WinY, 1, 1, NULL, NULL, NULL, NULL)
187 Вызывает check(OutContext->WindowHandle)
188 Записывает в OutContext->bReleaseWindowOnDestroy значение true
191 Записывает в OutContext->DeviceContext значение GetDC(OutContext->WindowHandle)
192 Вызывает check(OutContext->DeviceContext)
193 Вызывает PlatformInitPixelFormatForDevice(OutContext->DeviceContext, true)
```

<a id="sym-1508830"></a>

## GetOpenGLVersionForCoreProfile

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 200 · function

```
void GetOpenGLVersionForCoreProfile(int & OutMajorVersion,int & OutMinorVersion)
```

AST · строки 200–205

```
203 Записывает в OutMajorVersion значение 4
204 Записывает в OutMinorVersion значение 3
```

<a id="sym-1508831"></a>

## PlatformOpenGLDebugCtx

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 210 · function

```
bool PlatformOpenGLDebugCtx()
```

Возвращает результат IsOGLDebugOutputEnabled без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 210–213

```
212 Возвращает IsOGLDebugOutputEnabled()
```

<a id="sym-1508832"></a>

## PlatformCreateOpenGLContextCore

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 219 · function

```
void PlatformCreateOpenGLContextCore(FPlatformOpenGLContext * OutContext,int MajorVersion,int MinorVersion,HGLRC InParentContext)
```

AST · строки 219–256

```
221 Вызывает check(wglCreateContextAttribsARB)
222 Вызывает check(OutContext)
223 Вызывает check(OutContext->DeviceContext)
225 Записывает в OutContext->SyncInterval значение -1
226 Записывает в OutContext->ViewportFramebuffer значение 0
228 Объявляет — int DebugFlag = 0;
230 Если (PlatformOpenGLDebugCtx())
232   Записывает в DebugFlag значение WGL_CONTEXT_DEBUG_BIT_ARB
235 Ветка препроцессора — #if !EMULATE_ES31
236   Объявляет — int AttribList[] = { WGL_CONTEXT_MAJOR_VERSION_ARB, MajorVersion, WGL_CONTEXT_MINOR_VERSION_ARB, MinorVersion, WGL_CONTEXT_FLAGS_ARB, WGL_CONTEXT_FORWARD_COMPATIBLE_BIT_ARB | DebugFlag, WGL_CONTEXT_PROFILE_MASK_ARB, WGL_CONTEXT_CORE_PROFILE_BIT_ARB, 0 };
244   Ветка препроцессора — #else
245     Объявляет — int AttribList[] = { WGL_CONTEXT_MAJOR_VERSION_ARB, 3, WGL_CONTEXT_MINOR_VERSION_ARB, 1, WGL_CONTEXT_FLAGS_ARB, DebugFlag, WGL_CONTEXT_PROFILE_MASK_ARB, WGL_CONTEXT_ES2_PROFILE_BIT_EXT, 0 };
255 Записывает в OutContext->OpenGLContext значение wglCreateContextAttribsARB(OutContext->DeviceContext, InParentContext, AttribList)
```

<a id="sym-1508833"></a>

## PlatformReleaseOpenGLContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 258 · prototype

```
void PlatformReleaseOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508842)

<a id="sym-1508834"></a>

## FPlatformOpenGLDevice::FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 272 · function

```
FPlatformOpenGLDevice::FPlatformOpenGLDevice()
```

AST · строки 272–299

```
273 Инициализирует — : TargetDirty(true)
275 Вызывает check(!Singleton)
276 Записывает в Singleton значение this
278 Объявляет — extern void InitDebugContext();
279 Записывает в ContextUsageGuard значение new FCriticalSection
281 Объявляет — int MajorVersion = 0;
282 Объявляет — int MinorVersion = 0;
283 Вызывает GetOpenGLVersionForCoreProfile(MajorVersion, MinorVersion)
286 Записывает в GRunningUnderRenderDoc значение glIsEnabled(GL_DEBUG_TOOL_EXT) != GL_FALSE
288 Вызывает PlatformCreateDummyGLWindow(&RenderingContext)
289 Вызывает PlatformCreateOpenGLContextCore(&RenderingContext, MajorVersion, MinorVersion, nullptr)
290 Вызывает ContextMakeCurrent(RenderingContext.DeviceContext, RenderingContext.OpenGLContext)
292 Вызывает check(RenderingContext.OpenGLContext)
294 Вызывает InitDebugContext()
295 Вызывает glGenVertexArrays(1, &RenderingContext.VertexArrayObject)
296 Вызывает glBindVertexArray(RenderingContext.VertexArrayObject)
297 Вызывает InitDefaultGLContextState()
298 Вызывает glGenFramebuffers(1, &RenderingContext.ViewportFramebuffer)
```

<a id="sym-1508835"></a>

## FPlatformOpenGLDevice::~FPlatformOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 301 · function

```
FPlatformOpenGLDevice::~FPlatformOpenGLDevice()
```

AST · строки 301–312

```
303 Вызывает check(ViewportContexts.Num() == 0)
305 Вызывает ContextMakeCurrent(NULL, NULL)
306 Вызывает PlatformReleaseOpenGLContext(this, &RenderingContext)
308 Операция — delete ContextUsageGuard
310 Вызывает check(Singleton == this)
311 Записывает в Singleton значение nullptr
```

<a id="sym-1508836"></a>

## PlatformCreateOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 317 · function

```
FPlatformOpenGLDevice * PlatformCreateOpenGLDevice()
```

AST · строки 317–320

```
319 Возвращает new FPlatformOpenGLDevice
```

<a id="sym-1508837"></a>

## PlatformCanEnableGPUCapture

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 322 · function

```
bool PlatformCanEnableGPUCapture()
```

AST · строки 322–325

```
324 Возвращает GRunningUnderRenderDoc
```

<a id="sym-1508838"></a>

## PlatformDestroyOpenGLDevice

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 327 · function

```
void PlatformDestroyOpenGLDevice(FPlatformOpenGLDevice * Device)
```

AST · строки 327–330

```
329 Операция — delete Device
```

<a id="sym-1508839"></a>

## PlatformCreateOpenGLContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 335 · function

```
FPlatformOpenGLContext * PlatformCreateOpenGLContext(FPlatformOpenGLDevice * Device,void * InWindowHandle)
```

AST · строки 335–362

```
337 Вызывает check(InWindowHandle)
339 Записывает в Device->TargetDirty значение true
341 Объявляет — FPlatformOpenGLContext* Context = new FPlatformOpenGLContext;
342 Записывает в Context->WindowHandle значение (HWND)InWindowHandle
343 Записывает в Context->bReleaseWindowOnDestroy значение false
344 Записывает в Context->DeviceContext значение GetDC(Context->WindowHandle)
345 Вызывает check(Context->DeviceContext)
346 Вызывает PlatformInitPixelFormatForDevice(Context->DeviceContext, false)
348 Объявляет — int MajorVersion = 0;
349 Объявляет — int MinorVersion = 0;
350 Вызывает GetOpenGLVersionForCoreProfile(MajorVersion, MinorVersion)
352 Вызывает PlatformCreateOpenGLContextCore(Context, MajorVersion, MinorVersion, Device->RenderingContext.OpenGLContext)
353 Вызывает check(Context->OpenGLContext)
355 Объявляет — FScopeContext Scope(Context);
356 Вызывает InitDefaultGLContextState()
357 Вызывает glGenFramebuffers(1, &Context->ViewportFramebuffer)
360 Вызывает Device->ViewportContexts.Add(Context)
361 Возвращает Context
```

<a id="sym-1508840"></a>

## PlatformCreateOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 364 · function

```
FPlatformOpenGLSurfaceContext * PlatformCreateOpenGLSurfaceContext(FPlatformOpenGLContext * SourceContext,void * InWindowHandle)
```

Возвращает пустой указатель при каждом вызове этой реализации.

AST · строки 364–367

```
366 Возвращает nullptr
```

<a id="sym-1508841"></a>

## PlatformDestroyOpenGLSurfaceContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 369 · function

```
void PlatformDestroyOpenGLSurfaceContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,FPlatformOpenGLSurfaceContext * SurfaceContext)
```

AST · строки 369–371

```
370 Пустое тело функции.
```

<a id="sym-1508842"></a>

## PlatformReleaseOpenGLContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 376 · function

```
void PlatformReleaseOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

AST · строки 376–431

```
378 Вызывает check(Context && Context->OpenGLContext)
380 Вызывает Device->ViewportContexts.RemoveSingle(Context)
381 Записывает в Device->TargetDirty значение true
383 Объявляет — bool bActiveContextWillBeReleased = false;
384 Объявляет — bool bSharedDC = false;
387 Объявляет — FScopeLock ScopeLock(Device->ContextUsageGuard);
389 Объявляет — FScopeContext ScopeContext(Context);
391 Записывает в bActiveContextWillBeReleased значение ScopeContext.ContextWasAlreadyActive()
392 Записывает в bSharedDC значение ScopeContext.ContextsShareSameDC()
394 Вызывает glBindVertexArray(0)
395 Вызывает glDeleteVertexArrays(1, &Context->VertexArrayObject)
397 Если (Context->ViewportFramebuffer)
399   Вызывает glDeleteFramebuffers(1, &Context->ViewportFramebuffer)
400   Записывает в Context->ViewportFramebuffer значение 0
404 Вызывает wglDeleteContext(Context->OpenGLContext)
405 Записывает в Context->OpenGLContext значение NULL
408 Вызывает check(Context->DeviceContext)
410 Если (bActiveContextWillBeReleased)
412   Вызывает wglMakeCurrent(NULL, NULL)
414 Вызывает ReleaseDC(Context->WindowHandle, Context->DeviceContext)
415 Записывает в Context->DeviceContext значение NULL
417 Если (PlatformOpenGLThreadHasRenderingContext() && bSharedDC)
421   Вызывает ContextMakeCurrent(Device->RenderingContext.DeviceContext, Device->RenderingContext.OpenGLContext)
424 Вызывает check(Context->WindowHandle)
426 Если (Context->bReleaseWindowOnDestroy)
428   Вызывает DestroyWindow(Context->WindowHandle)
430 Записывает в Context->WindowHandle значение NULL
```

<a id="sym-1508843"></a>

## PlatformDestroyOpenGLContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 436 · function

```
void PlatformDestroyOpenGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context)
```

AST · строки 436–440

```
438 Вызывает PlatformReleaseOpenGLContext(Device, Context)
439 Операция — delete Context
```

<a id="sym-1508844"></a>

## PlatformBlitToViewport

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 446 · function

```
bool PlatformBlitToViewport(IRHICommandContext & RHICmdContext,FPlatformOpenGLDevice * Device,FOpenGLViewport & Viewport,uint32 BackbufferSizeX,uint32 BackbufferSizeY,bool bPresent,bool bLockToVsync)
```

AST · строки 446–532

```
448 Объявляет — int32 SyncInterval = RHIGetSyncInterval();
450 Объявляет — FPlatformOpenGLContext* const Context = Viewport.GetGLContext();
452 Вызывает check(Context && Context->DeviceContext)
454 Если (FOpenGL::IsAndroidGLESCompatibilityModeEnabled())
456   Вызывает glDisable(GL_FRAMEBUFFER_SRGB)
458   Объявляет — int32 RealSyncInterval = bLockToVsync ? SyncInterval : 0;
459   Если (wglSwapIntervalEXT_ProcAddress && Context->SyncInterval != RealSyncInterval)
461     Вызывает wglSwapIntervalEXT_ProcAddress(RealSyncInterval)
462     Записывает в Context->SyncInterval значение RealSyncInterval
465   Вызывает ::SwapBuffers(Context->DeviceContext)
466   Возвращает true
469 Объявляет — FScopeLock ScopeLock(Device->ContextUsageGuard);
471 Объявляет — FPlatformOpenGLContext TempContext = *Context;
472 Если (Device->ViewportContexts.Num() == 1)
474   Записывает в TempContext.OpenGLContext значение Device->RenderingContext.OpenGLContext
475   Записывает в TempContext.ViewportFramebuffer значение Device->RenderingContext.ViewportFramebuffer
477 Объявляет — FScopeContext ScopeContext(&TempContext);
479 Объявляет — GLuint vfb = TempContext.ViewportFramebuffer;
480 Если (Viewport.GetCustomPresent())
482   Записывает в Device->TargetDirty значение false
483   Вызывает glDisable(GL_FRAMEBUFFER_SRGB)
484   Объявляет — bool bShouldPresent = Viewport.GetCustomPresent()->Present(&Viewport, RHICmdContext, SyncInterval);
485   Вызывает glEnable(GL_FRAMEBUFFER_SRGB)
486   Если (!bShouldPresent)
488     Возвращает false
490   Иначе
492     Записывает в Device->TargetDirty значение true
496 Если (Device->ViewportContexts.Num() == 1 && Device->TargetDirty)
498   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, TempContext.ViewportFramebuffer)
499   Вызывает glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, Context->BackBufferTarget, Context->BackBufferResource, 0)
501   Вызывает FOpenGL::CheckFrameBuffer()
502   Записывает в Device->TargetDirty значение false
505 Вызывает glDisable(GL_FRAMEBUFFER_SRGB)
506 Вызывает glBindFramebuffer(GL_DRAW_FRAMEBUFFER, 0)
507 Вызывает FOpenGL::DrawBuffer(GL_BACK)
508 Вызывает glBindFramebuffer(GL_READ_FRAMEBUFFER, TempContext.ViewportFramebuffer)
509 Вызывает glReadBuffer(GL_COLOR_ATTACHMENT0)
511 Вызывает glBlitFramebuffer( 0, 0, BackbufferSizeX, BackbufferSizeY, 0, BackbufferSizeY, BackbufferSizeX, 0, GL_COLOR_BUFFER_BIT, GL_NEAREST )
517 Вызывает glEnable(GL_FRAMEBUFFER_SRGB)
519 Если (bPresent)
521   Объявляет — int32 RealSyncInterval = bLockToVsync ? SyncInterval : 0;
522   Если (wglSwapIntervalEXT_ProcAddress && Context->SyncInterval != RealSyncInterval)
524     Вызывает wglSwapIntervalEXT_ProcAddress(RealSyncInterval)
525     Записывает в Context->SyncInterval значение RealSyncInterval
528   Вызывает ::SwapBuffers(Context->DeviceContext)
531 Возвращает true
```

<a id="sym-1508845"></a>

## PlatformRenderingContextSetup

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 534 · function

```
void PlatformRenderingContextSetup(FPlatformOpenGLDevice * Device)
```

AST · строки 534–552

```
536 Вызывает check(Device && Device->RenderingContext.DeviceContext && Device->RenderingContext.OpenGLContext)
538 Если (GetCurrentContext())
540   Вызывает glFlush()
543 Если (Device->ViewportContexts.Num() == 1)
546   Вызывает ContextMakeCurrent(Device->ViewportContexts[0]->DeviceContext, Device->RenderingContext.OpenGLContext)
548 Иначе
550   Вызывает ContextMakeCurrent(Device->RenderingContext.DeviceContext, Device->RenderingContext.OpenGLContext)
```

<a id="sym-1508846"></a>

## PlatformNULLContextSetup

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 554 · function

```
void PlatformNULLContextSetup()
```

AST · строки 554–561

```
556 Если (wglGetCurrentDC())
559   Вызывает ContextMakeCurrent(NULL, NULL)
```

<a id="sym-1508847"></a>

## PlatformResizeGLContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 566 · function

```
void PlatformResizeGLContext(FPlatformOpenGLDevice * Device,FPlatformOpenGLContext * Context,FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY,bool bFullscreen,bool bWasFullscreen,GLenum BackBufferTarget,GLuint BackBufferResource)
```

AST · строки 566–626

```
568 Объявляет — FScopeLock ScopeLock(Device->ContextUsageGuard);
570 Объявляет — uint32 WindowStyle = WS_CAPTION | WS_SYSMENU;
571 Объявляет — uint32 WindowStyleEx = 0;
572 Объявляет — HWND InsertAfter = HWND_NOTOPMOST;
574 Если (bFullscreen)
577   Объявляет — HMONITOR hMonitor = MonitorFromWindow(Context->WindowHandle, MONITOR_DEFAULTTONEAREST);
578   Объявляет — MONITORINFOEX MonitorInfo;
579   Вызывает memset(&MonitorInfo, 0, sizeof(MONITORINFOEX))
580   Записывает в MonitorInfo.cbSize значение sizeof(MONITORINFOEX)
581   Вызывает GetMonitorInfo(hMonitor, &MonitorInfo)
583   Объявляет — DEVMODE Mode;
584   Записывает в Mode.dmSize значение sizeof(DEVMODE)
585   Записывает в Mode.dmBitsPerPel значение 32
586   Записывает в Mode.dmPelsWidth значение SizeX
587   Записывает в Mode.dmPelsHeight значение SizeY
588   Записывает в Mode.dmFields значение DM_BITSPERPEL | DM_PELSWIDTH | DM_PELSHEIGHT
591   Вызывает ChangeDisplaySettingsEx(MonitorInfo.szDevice, &Mode, NULL, CDS_FULLSCREEN, NULL)
593   Записывает в WindowStyle значение WS_POPUP
594   Записывает в WindowStyleEx значение WS_EX_APPWINDOW | WS_EX_TOPMOST
595   Записывает в InsertAfter значение HWND_TOPMOST
597 Иначе
597   Если (bWasFullscreen)
599     Вызывает ChangeDisplaySettings(NULL, 0)
602 Записывает в Device->TargetDirty значение true
603 Записывает в Context->BackBufferResource значение BackBufferResource
604 Записывает в Context->BackBufferTarget значение BackBufferTarget
609 Если (!FOpenGL::IsAndroidGLESCompatibilityModeEnabled())
611   Объявляет — FScopeContext ScopeContext(Context);
613   Вызывает glBindFramebuffer(GL_FRAMEBUFFER, Context->ViewportFramebuffer)
614   Вызывает glFramebufferTexture2D(GL_FRAMEBUFFER, GL_COLOR_ATTACHMENT0, BackBufferTarget, BackBufferResource, 0)
615   Ветка препроцессора — #if UE_BUILD_DEBUG
616     Вызывает glReadBuffer(GL_COLOR_ATTACHMENT0)
617     Вызывает FOpenGL::DrawBuffer(GL_COLOR_ATTACHMENT0)
619   Вызывает FOpenGL::CheckFrameBuffer()
621   Вызывает glViewport(0, 0, SizeX, SizeY)
622   Объявляет — static GLfloat ZeroColor[4] = { 0.0f, 0.0f, 0.0f, 0.0f };
623   Вызывает glClearBufferfv(GL_COLOR, 0, ZeroColor)
```

<a id="sym-1508848"></a>

## PlatformGetSupportedResolution

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 628 · function

```
void PlatformGetSupportedResolution(uint32 & Width,uint32 & Height)
```

AST · строки 628–651

```
630 Объявляет — uint32 InitializedMode = false;
631 Объявляет — uint32 BestWidth = 0;
632 Объявляет — uint32 BestHeight = 0;
633 Объявляет — uint32 ModeIndex = 0;
634 Объявляет — DEVMODE DisplayMode;
635 Вызывает FMemory::Memzero(&DisplayMode, sizeof(DEVMODE))
637 Цикл с условием — while (EnumDisplaySettings(NULL, ModeIndex++, &DisplayMode))
639   Объявляет — bool IsEqualOrBetterWidth = FMath::Abs((int32)DisplayMode.dmPelsWidth - (int32)Width) <= FMath::Abs((int32)BestWidth - (int32)Width);
640   Объявляет — bool IsEqualOrBetterHeight = FMath::Abs((int32)DisplayMode.dmPelsHeight - (int32)Height) <= FMath::Abs((int32)BestHeight - (int32)Height);
641   Если (!InitializedMode || (IsEqualOrBetterWidth && IsEqualOrBetterHeight))
643     Записывает в BestWidth значение DisplayMode.dmPelsWidth
644     Записывает в BestHeight значение DisplayMode.dmPelsHeight
645     Записывает в InitializedMode значение true
648 Вызывает check(InitializedMode)
649 Записывает в Width значение BestWidth
650 Записывает в Height значение BestHeight
```

<a id="sym-1508849"></a>

## PlatformGetAvailableResolutions

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 653 · function

```
bool PlatformGetAvailableResolutions(FScreenResolutionArray & Resolutions,bool bIgnoreRefreshRate)
```

AST · строки 653–727

```
655 Объявляет — int32 MinAllowableResolutionX = 0;
656 Объявляет — int32 MinAllowableResolutionY = 0;
657 Объявляет — int32 MaxAllowableResolutionX = 10480;
658 Объявляет — int32 MaxAllowableResolutionY = 10480;
659 Объявляет — int32 MinAllowableRefreshRate = 0;
660 Объявляет — int32 MaxAllowableRefreshRate = 10480;
662 Если (MaxAllowableResolutionX == 0)
664   Записывает в MaxAllowableResolutionX значение 10480
666 Если (MaxAllowableResolutionY == 0)
668   Записывает в MaxAllowableResolutionY значение 10480
670 Если (MaxAllowableRefreshRate == 0)
672   Записывает в MaxAllowableRefreshRate значение 10480
675 Объявляет — uint32 ModeIndex = 0;
676 Объявляет — DEVMODE DisplayMode;
677 Вызывает FMemory::Memzero(&DisplayMode, sizeof(DEVMODE))
679 Цикл с условием — while (EnumDisplaySettings(NULL, ModeIndex++, &DisplayMode))
681   Если (((int32)DisplayMode.dmPelsWidth >= MinAllowableResolutionX) && ((int32)DisplayMode.dmPelsWidth <= MaxAllowableResolutionX) && ((int32)DisplayMode.dmPelsHeight >= MinAllowableResolutionY) && ((int32)DisplayMode.dmPelsHeight <= MaxAllowableResolutionY) )
687     Объявляет — bool bAddIt = true;
688     Если (bIgnoreRefreshRate == false)
690       Если (((int32)DisplayMode.dmDisplayFrequency < MinAllowableRefreshRate) || ((int32)DisplayMode.dmDisplayFrequency > MaxAllowableRefreshRate) )
694         Переходит к следующей итерации — continue;
697     Иначе
700       Цикл — for (int32 CheckIndex = 0; CheckIndex < Resolutions.Num(); CheckIndex++)
702         Объявляет — FScreenResolutionRHI& CheckResolution = Resolutions[CheckIndex];
703         Если ((CheckResolution.Width == DisplayMode.dmPelsWidth) && (CheckResolution.Height == DisplayMode.dmPelsHeight))
707           Записывает в bAddIt значение false
708           Выходит из ближайшего цикла или switch — break;
713     Если (bAddIt)
716       Объявляет — int32 Temp2Index = Resolutions.AddZeroed();
717       Объявляет — FScreenResolutionRHI& ScreenResolution = Resolutions[Temp2Index];
719       Записывает в ScreenResolution.Width значение DisplayMode.dmPelsWidth
720       Записывает в ScreenResolution.Height значение DisplayMode.dmPelsHeight
721       Записывает в ScreenResolution.RefreshRate значение DisplayMode.dmDisplayFrequency
726 Возвращает true
```

<a id="sym-1508850"></a>

## PlatformRestoreDesktopDisplayMode

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 729 · function

```
void PlatformRestoreDesktopDisplayMode()
```

Передаёт управление ChangeDisplaySettings с аргументами NULL, 0. Сам вызов записан как отдельная инструкция.

AST · строки 729–732

```
731 Вызывает ChangeDisplaySettings(NULL, 0)
```

<a id="sym-1508851"></a>

## PlatformInitOpenGL

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 734 · function

```
bool PlatformInitOpenGL()
```

AST с фрагментами · строки 734–815

```
736 Объявляет — static bool bInitialized = false;
737 Объявляет — static bool bOpenGLSupported = false;
738 Если (!bInitialized)
740   Объявляет — PRAGMA_DISABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // Create a dummy context so that wglCreateContextAttribsARB can be initialized. FPlatformOpenGLContext DummyContext;
744   Вызывает PlatformCreateDummyGLWindow(&DummyContext)
745   Записывает в DummyContext.OpenGLContext значение wglCreateContext(DummyContext.DeviceContext)
746   Вызывает check(DummyContext.OpenGLContext)
747   Вызывает ContextMakeCurrent(DummyContext.DeviceContext, DummyContext.OpenGLContext)
748   Записывает в wglCreateContextAttribsARB значение (PFNWGLCREATECONTEXTATTRIBSARBPROC)wglGetProcAddress("wglCreateContextAttribsARB")
749   Если (wglCreateContextAttribsARB)
751     Объявляет — int MajorVersion = 0;
752     Объявляет — int MinorVersion = 0;
754     Вызывает ContextMakeCurrent(NULL, NULL)
755     Вызывает wglDeleteContext(DummyContext.OpenGLContext)
756     Вызывает GetOpenGLVersionForCoreProfile(MajorVersion, MinorVersion)
757     Вызывает PlatformCreateOpenGLContextCore(&DummyContext, MajorVersion, MinorVersion, NULL)
758     Если (DummyContext.OpenGLContext)
760       Записывает в bOpenGLSupported значение true
761       Вызывает ContextMakeCurrent(DummyContext.DeviceContext, DummyContext.OpenGLContext)
763     Иначе
765       Вызывает UE_LOGF(LogRHI, Error, "OpenGL %d.%d not supported by driver", MajorVersion, MinorVersion)
769   Если (bOpenGLSupported)
772     Объявляет — void* OpenGLDLL = FPlatformProcess::GetDllHandle(TEXT("opengl32.dll"));
773     Если (!OpenGLDLL)
775       Вызывает UE_LOGF(LogRHI, Fatal, "Couldn't load opengl32.dll")
779     Операция — #define GET_GL_ENTRYPOINTS_DLL(Type,Func) Func = (Type)FPlatformProcess::GetDllExport(OpenGLDLL,TEXT(#Func));
780     Вызывает ENUM_GL_ENTRYPOINTS_DLL(GET_GL_ENTRYPOINTS_DLL)
781     Операция — #undef GET_GL_ENTRYPOINTS_DLL
784     Вызывает FPlatformProcess::FreeDllHandle(OpenGLDLL)
787     Операция — #define GET_GL_ENTRYPOINTS(Type,Func) Func = (Type)wglGetProcAddress(#Func);
788     Вызывает ENUM_GL_ENTRYPOINTS(GET_GL_ENTRYPOINTS)
789     Вызывает ENUM_GL_ENTRYPOINTS_OPTIONAL(GET_GL_ENTRYPOINTS)
790     Операция — #undef GET_GL_ENTRYPOINTS
792     Объявляет — PRAGMA_ENABLE_CAST_FUNCTION_TYPE_MISMATCH_WARNINGS // Check that all of the entry points have been initialized. bool bFoundAllEntryPoints = true;
796     Операция — #define CHECK_GL_ENTRYPOINTS(Type,Func) if (Func == NULL) { bFoundAllEntryPoints = false; UE_LOGF(LogRHI, Warning, "Failed to find entry point for %ls", TEXT(#Func)); }
797     Вызывает ENUM_GL_ENTRYPOINTS_DLL(CHECK_GL_ENTRYPOINTS)
798     Вызывает ENUM_GL_ENTRYPOINTS(CHECK_GL_ENTRYPOINTS)
799     Операция — #undef CHECK_GL_ENTRYPOINTS
800     Вызывает checkf(bFoundAllEntryPoints, TEXT("Failed to find all OpenGL entry points."))
804   Если (DummyContext.OpenGLContext)
806     Вызывает ContextMakeCurrent(NULL, NULL)
807     Вызывает wglDeleteContext(DummyContext.OpenGLContext)
809   Вызывает ReleaseDC(DummyContext.WindowHandle, DummyContext.DeviceContext)
810   Вызывает check(DummyContext.bReleaseWindowOnDestroy)
811   Вызывает DestroyWindow(DummyContext.WindowHandle)
814 Возвращает bOpenGLSupported
```

<a id="sym-1508852"></a>

## PlatformGlGetError

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 817 · function

```
int32 PlatformGlGetError()
```

Возвращает результат glGetError без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 817–820

```
819 Возвращает glGetError()
```

<a id="sym-1508853"></a>

## PlatformOpenGLThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 822 · function

```
bool PlatformOpenGLThreadHasRenderingContext()
```

AST · строки 822–825

```
824 Возвращает GetCurrentContext() == FPlatformOpenGLDevice::Singleton->RenderingContext.OpenGLContext
```

<a id="sym-1508854"></a>

## PlatformCreateBuiltinBackBuffer

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 829 · function

```
FOpenGLTexture * PlatformCreateBuiltinBackBuffer(FOpenGLDynamicRHI * OpenGLRHI,FPlatformOpenGLSurfaceContext * SurfaceContext,uint32 SizeX,uint32 SizeY)
```

AST · строки 829–845

```
831 Если (FOpenGL::IsAndroidGLESCompatibilityModeEnabled())
833   Объявляет — const FRHITextureCreateDesc Desc = FRHITextureCreateDesc::Create2D(TEXT("PlatformCreateBuiltinBackBuffer"), SizeX, SizeY, PF_B8G8R8A8) .SetClearValue(FClearValueBinding::Transparent) .SetFlags(ETextureCreateFlags::RenderTargetable | ETextureCreateFlags::Presentable | ETextureCreateFlags::ResolveTargetable) .DetermineInititialState();
839   Объявляет — FOpenGLTexture* Texture = new FOpenGLTexture(Desc);
840   Вызывает Texture->Initialize(FRHICommandListImmediate::Get())
841   Возвращает Texture
844 Возвращает nullptr
```

<a id="sym-1508855"></a>

## PlatformGetWindow

Source/Runtime/OpenGLDrv/Private/Windows/WindowsOpenGLPlatform.cpp, строка 847 · function

```
void * PlatformGetWindow(FPlatformOpenGLContext * Context,void ** AddParam)
```

AST · строки 847–852

```
849 Вызывает check(Context && Context->WindowHandle)
851 Возвращает (void*)&Context->WindowHandle
```

<a id="sym-1508856"></a>

## IOpenGLDynamicRHI::GetInterfaceType

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 10 · function

```
ERHIInterfaceType IOpenGLDynamicRHI::GetInterfaceType() const
```

AST · строки 10–10

```
10 Возвращает ERHIInterfaceType::OpenGL
```

<a id="sym-1508857"></a>

## IOpenGLDynamicRHI::RHIGetGLMajorVersion

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 12 · prototype

```
int32 IOpenGLDynamicRHI::RHIGetGLMajorVersion() const
```

Явное объявление · строки 12–12

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508858"></a>

## IOpenGLDynamicRHI::RHIGetGLMinorVersion

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 13 · prototype

```
int32 IOpenGLDynamicRHI::RHIGetGLMinorVersion() const
```

Явное объявление · строки 13–13

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508859"></a>

## IOpenGLDynamicRHI::RHISupportsFramebufferSRGBEnable

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 15 · prototype

```
bool IOpenGLDynamicRHI::RHISupportsFramebufferSRGBEnable() const
```

Явное объявление · строки 15–15

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508860"></a>

## IOpenGLDynamicRHI::RHICreateTexture2DFromResource

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 17 · prototype

```
FTextureRHIRef IOpenGLDynamicRHI::RHICreateTexture2DFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags Flags)
```

Явное объявление · строки 17–17

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508861"></a>

## IOpenGLDynamicRHI::RHICreateTexture2DArrayFromResource

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 18 · prototype

```
FTextureRHIRef IOpenGLDynamicRHI::RHICreateTexture2DArrayFromResource(EPixelFormat Format,uint32 SizeX,uint32 SizeY,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags Flags)
```

Явное объявление · строки 18–18

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508862"></a>

## IOpenGLDynamicRHI::RHICreateTextureCubeFromResource

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 19 · prototype

```
FTextureRHIRef IOpenGLDynamicRHI::RHICreateTextureCubeFromResource(EPixelFormat Format,uint32 Size,bool bArray,uint32 ArraySize,uint32 NumMips,uint32 NumSamples,uint32 NumSamplesTileMem,const FClearValueBinding & ClearValueBinding,GLuint Resource,ETextureCreateFlags Flags)
```

Явное объявление · строки 19–19

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508863"></a>

## IOpenGLDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 21 · prototype

```
FTextureRHIRef IOpenGLDynamicRHI::RHICreateTexture2DFromAndroidHardwareBuffer(FRHICommandListBase & RHICmdList,AHardwareBuffer * HardwareBuffer)
```

Явное объявление · строки 21–21

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508864"></a>

## IOpenGLDynamicRHI::RHIGetResource

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 24 · prototype

```
GLuint IOpenGLDynamicRHI::RHIGetResource(FRHITexture * InTexture) const
```

Явное объявление · строки 24–24

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508865"></a>

## IOpenGLDynamicRHI::RHIIsValidTexture

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 25 · prototype

```
bool IOpenGLDynamicRHI::RHIIsValidTexture(GLuint InTexture) const
```

Явное объявление · строки 25–25

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508866"></a>

## IOpenGLDynamicRHI::RHISetExternalGPUTime

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 26 · prototype

```
void IOpenGLDynamicRHI::RHISetExternalGPUTime(uint64 InExternalGPUTime)
```

Явное объявление · строки 26–26

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508867"></a>

## IOpenGLDynamicRHI::RHIGenerateMips

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 28 · prototype

```
void IOpenGLDynamicRHI::RHIGenerateMips(FRHITexture * Texture)
```

Явное объявление · строки 28–28

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508868"></a>

## IOpenGLDynamicRHI::RHIGetEGLDisplay

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 31 · prototype

```
EGLDisplay IOpenGLDynamicRHI::RHIGetEGLDisplay() const
```

Явное объявление · строки 31–31

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508869"></a>

## IOpenGLDynamicRHI::RHIGetEGLSurface

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 32 · prototype

```
EGLSurface IOpenGLDynamicRHI::RHIGetEGLSurface() const
```

Явное объявление · строки 32–32

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508870"></a>

## IOpenGLDynamicRHI::RHIGetEGLConfig

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 33 · prototype

```
EGLConfig IOpenGLDynamicRHI::RHIGetEGLConfig() const
```

Явное объявление · строки 33–33

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508871"></a>

## IOpenGLDynamicRHI::RHIGetEGLContext

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 34 · prototype

```
EGLContext IOpenGLDynamicRHI::RHIGetEGLContext() const
```

Явное объявление · строки 34–34

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508872"></a>

## IOpenGLDynamicRHI::RHIGetEGLNativeWindow

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 35 · prototype

```
ANativeWindow * IOpenGLDynamicRHI::RHIGetEGLNativeWindow() const
```

Явное объявление · строки 35–35

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508873"></a>

## IOpenGLDynamicRHI::RHIEGLSupportsNoErrorContext

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 36 · prototype

```
bool IOpenGLDynamicRHI::RHIEGLSupportsNoErrorContext() const
```

Явное объявление · строки 36–36

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508874"></a>

## IOpenGLDynamicRHI::RHIInitEGLInstanceGLES2

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 38 · prototype

```
void IOpenGLDynamicRHI::RHIInitEGLInstanceGLES2()
```

Явное объявление · строки 38–38

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508875"></a>

## IOpenGLDynamicRHI::RHIInitEGLBackBuffer

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 39 · prototype

```
void IOpenGLDynamicRHI::RHIInitEGLBackBuffer()
```

Явное объявление · строки 39–39

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508876"></a>

## IOpenGLDynamicRHI::RHIEGLSetCurrentRenderingContext

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 40 · prototype

```
void IOpenGLDynamicRHI::RHIEGLSetCurrentRenderingContext()
```

Явное объявление · строки 40–40

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508877"></a>

## IOpenGLDynamicRHI::RHIEGLTerminateContext

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 41 · prototype

```
void IOpenGLDynamicRHI::RHIEGLTerminateContext()
```

Явное объявление · строки 41–41

```
Объявлена чисто виртуальной (= 0). Конкретный вызов через виртуальную диспетчеризацию зависит от типа экземпляра.
```

<a id="sym-1508878"></a>

## GetIOpenGLDynamicRHI

Source/Runtime/OpenGLDrv/Public/IOpenGLDynamicRHI.h, строка 45 · function

```
IOpenGLDynamicRHI * GetIOpenGLDynamicRHI()
```

AST · строки 45–49

```
47 Вызывает check(GDynamicRHI->GetInterfaceType() == ERHIInterfaceType::OpenGL)
48 Возвращает GetDynamicRHI<IOpenGLDynamicRHI>()
```

<a id="sym-1508879"></a>

## operator ==

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 34 · function

```
bool operator ==(const FOpenGLShaderVarying & A,const FOpenGLShaderVarying & B)
```

AST · строки 34–41

```
36 Если (&A != &B)
38   Возвращает (A.Location == B.Location) && (A.Varying.Num() == B.Varying.Num()) && (FMemory::Memcmp(A.Varying.GetData(), B.Varying.GetData(), A.Varying.Num() * sizeof(ANSICHAR)) == 0)
40 Возвращает true
```

<a id="sym-1508880"></a>

## GetTypeHash

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 43 · function

```
uint32 GetTypeHash(const FOpenGLShaderVarying & Var)
```

AST · строки 43–48

```
45 Объявляет — uint32 Hash = GetTypeHash(Var.Location);
46 Обновляет Hash операцией ^= с FCrc::MemCrc32(Var.Varying.GetData(), Var.Varying.Num() * sizeof(ANSICHAR))
47 Возвращает Hash
```

<a id="sym-1508881"></a>

## operator <<

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 51 · function

```
FArchive & operator <<(FArchive & Ar,FOpenGLShaderVarying & Var)
```

Границы Ctags · строки 51–56

```
53 Операция — Ar << Var.Varying
54 Операция — Ar << Var.Location
55 Возвращает Ar
```

<a id="sym-1508882"></a>

## FOpenGLShaderBindings::Serialize

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 76 · prototype

```
FArchive & FOpenGLShaderBindings::Serialize(FArchive & Ar,FShaderResourceTable & ShaderResourceTable)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508883)

<a id="sym-1508883"></a>

## FOpenGLShaderBindings::Serialize

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 79 · function

```
FArchive & FOpenGLShaderBindings::Serialize(FArchive & Ar,FShaderResourceTable & ShaderResourceTable)
```

Границы Ctags · строки 79–115

```
81 Операция — Ar << PackedUniformBuffers
82 Операция — Ar << PackedGlobalArrays
83 Операция — Ar << InputVaryings
84 Операция — Ar << OutputVaryings
85 Операция — Ar << ShaderResourceTable
86 Операция — Ar << InOutMask
87 Операция — Ar << NumSamplers
88 Операция — Ar << NumUniformBuffers
89 Операция — Ar << NumUAVs
90 Операция — Ar << bFlattenUB
92 Если (Ar.IsLoading())
96   Объявляет — FSHA1 HashState;
97   Объявляет — auto HashVarying = [](FSHA1& InHashState, const TArray<FOpenGLShaderVarying>& InInputVaryings) { for (const FOpenGLShaderVarying& Varying : InInputVaryings) { InHashState.Update((const uint8*)&Varying.Location, sizeof(Varying.Location)); InHashState.Update((const uint8*)Varying.Varying.GetData(), Varying.Varying.Num() * sizeof(ANSICHAR)); } };
105   Вызывает HashVarying(HashState, InputVaryings)
106   Вызывает HashVarying(HashState, OutputVaryings)
107   Вызывает HashState.Final()
108   Вызывает HashState.GetHash(&VaryingHash.Hash[0])
110   Вызывает InputVaryings.Empty()
111   Вызывает OutputVaryings.Empty()
114 Возвращает Ar
```

<a id="sym-1508884"></a>

## FOpenGLShaderBindings::Serialize::__anon0b9b3bf30202

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 98 · function

```
FOpenGLShaderBindings::Serialize::__anon0b9b3bf30202(FSHA1& InHashState, const TArray<FOpenGLShaderVarying>& InInputVaryings)
```

Лямбда AST · строки 98–104

```
97 Захват лямбды — []
99 Перебор — for (const FOpenGLShaderVarying& Varying : InInputVaryings)
101   Вызывает InHashState.Update((const uint8*)&Varying.Location, sizeof(Varying.Location))
102   Вызывает InHashState.Update((const uint8*)Varying.Varying.GetData(), Varying.Varying.Num() * sizeof(ANSICHAR))
```

<a id="sym-1508885"></a>

## FOpenGLCodeHeader::Serialize

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 128 · prototype

```
FArchive & FOpenGLCodeHeader::Serialize(FArchive & Ar,FShaderResourceTable & SRT)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508886)

<a id="sym-1508886"></a>

## FOpenGLCodeHeader::Serialize

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 131 · function

```
FArchive & FOpenGLCodeHeader::Serialize(FArchive & Ar,FShaderResourceTable & SRT)
```

Границы Ctags · строки 131–157

```
133 Операция — Ar << GlslMarker
134 Операция — Ar << FrequencyMarker
135 Вызывает Bindings.Serialize(Ar, SRT)
136 Операция — Ar << ShaderName
137 Объявляет — int32 NumInfos = UniformBuffersCopyInfo.Num();
138 Операция — Ar << NumInfos
139 Если (Ar.IsSaving())
141   Цикл — for (int32 Index = 0; Index < NumInfos; ++Index)
143     Операция — Ar << UniformBuffersCopyInfo[Index]
146 Иначе
146   Если (Ar.IsLoading())
148     Вызывает UniformBuffersCopyInfo.Empty(NumInfos)
149     Цикл — for (int32 Index = 0; Index < NumInfos; ++Index)
151       Объявляет — CrossCompiler::FUniformBufferCopyInfo Info;
152       Операция — Ar << Info
153       Вызывает UniformBuffersCopyInfo.Add(Info)
156 Возвращает Ar
```

<a id="sym-1508887"></a>

## FOpenGLCompiledShaderKey::FOpenGLCompiledShaderKey

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 164 · prototype

```
FOpenGLCompiledShaderKey::FOpenGLCompiledShaderKey()
```

Явное объявление · строки 164–164

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1508888"></a>

## FOpenGLCompiledShaderKey::FOpenGLCompiledShaderKey

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 165 · function

```
FOpenGLCompiledShaderKey::FOpenGLCompiledShaderKey(GLenum InTypeEnum,uint32 InCodeSize,uint32 InCodeCRC)
```

AST · строки 165–174

```
170 Инициализирует — : TypeEnum(InTypeEnum) , CodeSize(InCodeSize) , CodeCRC(InCodeCRC)
173 Пустое тело функции.
```

<a id="sym-1508889"></a>

## operator ==

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 176 · function

```
bool operator ==(const FOpenGLCompiledShaderKey & A,const FOpenGLCompiledShaderKey & B)
```

AST · строки 176–179

```
178 Возвращает A.TypeEnum == B.TypeEnum && A.CodeSize == B.CodeSize && A.CodeCRC == B.CodeCRC
```

<a id="sym-1508890"></a>

## GetTypeHash

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 181 · function

```
uint32 GetTypeHash(const FOpenGLCompiledShaderKey & Key)
```

AST · строки 181–184

```
183 Возвращает GetTypeHash(Key.TypeEnum) ^ GetTypeHash(Key.CodeSize) ^ GetTypeHash(Key.CodeCRC)
```

<a id="sym-1508891"></a>

## FOpenGLCompiledShaderKey::GetCodeCRC

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 186 · function

```
uint32 FOpenGLCompiledShaderKey::GetCodeCRC() const
```

AST · строки 186–186

```
186 Возвращает CodeCRC
```

<a id="sym-1508892"></a>

## FOpenGLShader::FOpenGLShader

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 218 · prototype

```
FOpenGLShader::FOpenGLShader(TArrayView<const uint8> Code,GLenum TypeEnum,FShaderResourceTable & SRT,FRHIShader * RHIShader)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508420)

<a id="sym-1508893"></a>

## FOpenGLShader::~FOpenGLShader

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 220 · prototype

```
FOpenGLShader::~FOpenGLShader()
```

Явное объявление · строки 220–220

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1508894"></a>

## FOpenGLShader::Compile

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 223 · prototype

```
void FOpenGLShader::Compile(GLenum TypeEnum)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508417)

<a id="sym-1508895"></a>

## FOpenGLVertexShader::FOpenGLVertexShader

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 231 · prototype

```
FOpenGLVertexShader::FOpenGLVertexShader(TArrayView<const uint8> Code)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508421)

<a id="sym-1508896"></a>

## FOpenGLVertexShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 233 · prototype

```
void FOpenGLVertexShader::ConditionalyCompile()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508422)

<a id="sym-1508897"></a>

## FOpenGLPixelShader::FOpenGLPixelShader

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 241 · prototype

```
FOpenGLPixelShader::FOpenGLPixelShader(TArrayView<const uint8> Code)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508423)

<a id="sym-1508898"></a>

## FOpenGLPixelShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 243 · prototype

```
void FOpenGLPixelShader::ConditionalyCompile()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508424)

<a id="sym-1508899"></a>

## FOpenGLGeometryShader::FOpenGLGeometryShader

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 251 · prototype

```
FOpenGLGeometryShader::FOpenGLGeometryShader(TArrayView<const uint8> Code)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508425)

<a id="sym-1508900"></a>

## FOpenGLGeometryShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 253 · prototype

```
void FOpenGLGeometryShader::ConditionalyCompile()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508426)

<a id="sym-1508901"></a>

## FOpenGLComputeShader::FOpenGLComputeShader

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 261 · prototype

```
FOpenGLComputeShader::FOpenGLComputeShader(TArrayView<const uint8> Code)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508427)

<a id="sym-1508902"></a>

## FOpenGLComputeShader::ConditionalyCompile

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 263 · prototype

```
void FOpenGLComputeShader::ConditionalyCompile()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508428)

<a id="sym-1508903"></a>

## FOpenGLComputeShader::NeedsTextureStage

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 265 · prototype

```
bool FOpenGLComputeShader::NeedsTextureStage(int32 TextureStageIndex)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508522)

<a id="sym-1508904"></a>

## FOpenGLComputeShader::MaxTextureStageUsed

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 266 · prototype

```
int32 FOpenGLComputeShader::MaxTextureStageUsed()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508523)

<a id="sym-1508905"></a>

## FOpenGLComputeShader::GetTextureNeeds

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 267 · prototype

```
const TBitArray<> & FOpenGLComputeShader::GetTextureNeeds(int32 & OutMaxTextureStageUsed)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508524)

<a id="sym-1508906"></a>

## FOpenGLComputeShader::GetUAVNeeds

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 268 · prototype

```
const TBitArray<> & FOpenGLComputeShader::GetUAVNeeds(int32 & OutMaxUAVUnitUsed) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508525)

<a id="sym-1508907"></a>

## FOpenGLComputeShader::NeedsUAVStage

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 269 · prototype

```
bool FOpenGLComputeShader::NeedsUAVStage(int32 UAVStageIndex) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508526)

<a id="sym-1508908"></a>

## FOpenGLShaderParameterCache::FOpenGLShaderParameterCache

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 281 · prototype

```
FOpenGLShaderParameterCache::FOpenGLShaderParameterCache()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508528)

Комментарий исходника

```
Constructor.
```

<a id="sym-1508909"></a>

## FOpenGLShaderParameterCache::~FOpenGLShaderParameterCache

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 284 · prototype

```
FOpenGLShaderParameterCache::~FOpenGLShaderParameterCache()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508530)

Комментарий исходника

```
Destructor.
```

<a id="sym-1508910"></a>

## FOpenGLShaderParameterCache::InitializeResources

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 286 · prototype

```
void FOpenGLShaderParameterCache::InitializeResources(int32 UniformArraySize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508529)

<a id="sym-1508911"></a>

## FOpenGLShaderParameterCache::MarkAllDirty

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 291 · prototype

```
void FOpenGLShaderParameterCache::MarkAllDirty()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508531)

Комментарий исходника

```
Marks all uniform arrays as dirty.
```

<a id="sym-1508912"></a>

## FOpenGLShaderParameterCache::Set

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 296 · prototype

```
void FOpenGLShaderParameterCache::Set(uint32 BufferIndex,uint32 ByteOffset,uint32 NumBytes,const void * NewValues)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508532)

Комментарий исходника

```
Sets values directly into the packed uniform array
```

<a id="sym-1508913"></a>

## FOpenGLShaderParameterCache::CommitPackedGlobals

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 302 · prototype

```
void FOpenGLShaderParameterCache::CommitPackedGlobals(const FOpenGLLinkedProgram * LinkedProgram,CrossCompiler::EShaderStage Stage)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508533)

Комментарий исходника

```
Commit shader parameters to the currently bound program.
@param ParameterTable - Information on the bound uniform arrays for the program.
```

<a id="sym-1508914"></a>

## FOpenGLShaderParameterCache::CommitPackedUniformBuffers

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 304 · prototype

```
void FOpenGLShaderParameterCache::CommitPackedUniformBuffers(FOpenGLLinkedProgram * LinkedProgram,CrossCompiler::EShaderStage Stage,FRHIUniformBuffer ** UniformBuffers,const TArray<CrossCompiler::FUniformBufferCopyInfo> & UniformBuffersCopyInfo)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508534)

<a id="sym-1508915"></a>

## FOpenGLShaderParameterCache::FRange::MarkDirtyRange

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 316 · prototype

```
void FOpenGLShaderParameterCache::FRange::MarkDirtyRange(uint32 NewStartVector,uint32 NewNumVectors)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508396)

<a id="sym-1508916"></a>

## FOpenGLProgramKey::FOpenGLProgramKey

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 332 · prototype

```
FOpenGLProgramKey::FOpenGLProgramKey()
```

Явное объявление · строки 332–332

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1508917"></a>

## FOpenGLProgramKey::FOpenGLProgramKey

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 333 · prototype

```
FOpenGLProgramKey::FOpenGLProgramKey(FRHIComputeShader * ComputeShaderRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508506)

<a id="sym-1508918"></a>

## FOpenGLProgramKey::FOpenGLProgramKey

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 334 · prototype

```
FOpenGLProgramKey::FOpenGLProgramKey(FRHIVertexShader * VertexShaderRHI,FRHIPixelShader * PixelShaderRHI,FRHIGeometryShader * GeometryShaderRHI)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508505)

<a id="sym-1508919"></a>

## operator ==

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 336 · function

```
bool operator ==(const FOpenGLProgramKey & A,const FOpenGLProgramKey & B)
```

AST · строки 336–344

```
338 Объявляет — bool bHashMatch = true;
339 Цикл — for (uint32 i = 0; i < CrossCompiler::NUM_SHADER_STAGES && bHashMatch; ++i)
341   Записывает в bHashMatch значение A.ShaderHashes[i] == B.ShaderHashes[i]
343 Возвращает bHashMatch
```

<a id="sym-1508920"></a>

## operator !=

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 346 · function

```
bool operator !=(const FOpenGLProgramKey & A,const FOpenGLProgramKey & B)
```

AST · строки 346–349

```
348 Возвращает !(A==B)
```

<a id="sym-1508921"></a>

## GetTypeHash

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 351 · function

```
uint32 GetTypeHash(const FOpenGLProgramKey & Key)
```

AST · строки 351–354

```
353 Возвращает FCrc::MemCrc32(Key.ShaderHashes, sizeof(Key.ShaderHashes))
```

<a id="sym-1508922"></a>

## operator <<

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 356 · function

```
FArchive & operator <<(FArchive & Ar,FOpenGLProgramKey & HashSet)
```

Границы Ctags · строки 356–363

```
358 Цикл — for (int32 Stage = 0; Stage < CrossCompiler::NUM_SHADER_STAGES; Stage++)
360   Операция — Ar << HashSet.ShaderHashes[Stage]
362 Возвращает Ar
```

<a id="sym-1508923"></a>

## FOpenGLProgramKey::ToString

Source/Runtime/OpenGLDrv/Public/OpenGLShaderResources.h, строка 365 · function

```
FString FOpenGLProgramKey::ToString() const
```

AST · строки 365–384

```
367 Объявляет — FString retme;
368 Если (ShaderHashes[CrossCompiler::SHADER_STAGE_VERTEX] != FShaderHash())
370   Записывает в retme значение TEXT("Program V_") + ShaderHashes[CrossCompiler::SHADER_STAGE_VERTEX].ToString()
371   Обновляет retme операцией += с TEXT("_P_") + ShaderHashes[CrossCompiler::SHADER_STAGE_PIXEL].ToString()
372   Возвращает retme
374 Иначе
374   Если (ShaderHashes[CrossCompiler::SHADER_STAGE_COMPUTE] != FShaderHash())
376     Записывает в retme значение TEXT("Program C_") + ShaderHashes[CrossCompiler::SHADER_STAGE_COMPUTE].ToString()
377     Возвращает retme
379   Иначе
381     Записывает в retme значение TEXT("Program with unset key")
382     Возвращает retme
```

<a id="sym-1508924"></a>

## IsOGLDebugOutputEnabled

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 23 · function

```
bool IsOGLDebugOutputEnabled()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 23–23

```
23 Возвращает false
```

<a id="sym-1508925"></a>

## GetOGLDebugOutputLevel

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 24 · function

```
int32 GetOGLDebugOutputLevel()
```

AST · строки 24–24

```
24 Возвращает 0
```

<a id="sym-1508926"></a>

## IsOGLDebugOutputEnabled

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 26 · prototype

```
bool IsOGLDebugOutputEnabled()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508924)

<a id="sym-1508927"></a>

## GetOGLDebugOutputLevel

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 27 · prototype

```
int32 GetOGLDebugOutputLevel()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508925)

<a id="sym-1508928"></a>

## SetOpenGLResourceName

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 47 · prototype

```
void SetOpenGLResourceName(FOpenGLTexture * Texture,const ANSICHAR * Name)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508715)

<a id="sym-1508929"></a>

## SetOpenGLResourceName

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 48 · prototype

```
void SetOpenGLResourceName(FOpenGLTexture * Texture,const TCHAR * Name)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508716)

<a id="sym-1508930"></a>

## GetOpenGLCubeFace

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 55 · prototype

```
GLenum GetOpenGLCubeFace(ECubeFace Face)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508720)

Комментарий исходника

```
Convert from ECubeFace to GLenum type
@param Face - ECubeFace type to convert
@return OpenGL cube face enum value
```

<a id="sym-1508931"></a>

## PlatformOpenGLThreadHasRenderingContext

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 57 · prototype

```
bool PlatformOpenGLThreadHasRenderingContext()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508853)

<a id="sym-1508932"></a>

## PlatformGlGetError

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 70 · prototype

```
int32 PlatformGlGetError()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508852)

<a id="sym-1508933"></a>

## VerifyOpenGLResult

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 72 · prototype

```
void VerifyOpenGLResult(GLenum ErrorCode,const TCHAR * Msg1,const TCHAR * Msg2,const TCHAR * Filename,uint32 Line)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508719)

<a id="sym-1508934"></a>

## FOpenGLErrorScope::FOpenGLErrorScope

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 81 · function

```
FOpenGLErrorScope::FOpenGLErrorScope(const char * InFunctionName,const TCHAR * InFilename,const uint32 InLine)
```

AST · строки 81–93

```
85 Инициализирует — : FunctionName(InFunctionName) , Filename(InFilename) , Line(InLine)
89 Ветка препроцессора — #if ENABLE_VERIFY_GL_TRACE
90   Вызывает UE_LOGF(LogRHI, Log, "log before %ls(%d): %ls", InFilename, InLine, ANSI_TO_TCHAR(InFunctionName))
92 Вызывает CheckForErrors(0)
```

<a id="sym-1508935"></a>

## FOpenGLErrorScope::~FOpenGLErrorScope

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 95 · function

```
FOpenGLErrorScope::~FOpenGLErrorScope()
```

AST · строки 95–103

```
97 Ветка препроцессора — #if ENABLE_VERIFY_GL_TRACE
98   Вызывает UE_LOGF(LogRHI, Log, "log after  %ls(%d): %ls", Filename, Line, ANSI_TO_TCHAR(FunctionName))
102 Вызывает CheckForErrors(1)
```

<a id="sym-1508936"></a>

## FOpenGLErrorScope::CheckForErrors

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 105 · function

```
void FOpenGLErrorScope::CheckForErrors(int32 BeforeOrAfter)
```

AST · строки 105–115

```
107 Вызывает check(PlatformOpenGLThreadHasRenderingContext())
109 Объявляет — GLenum ErrorCode = PlatformGlGetError();
110 Если (ErrorCode != GL_NO_ERROR)
112   Объявляет — const TCHAR* PrefixStrings[] = { TEXT("Before "), TEXT("During ") };
113   Вызывает VerifyOpenGLResult(ErrorCode,PrefixStrings[BeforeOrAfter], ANSI_TO_TCHAR(FunctionName),Filename,Line)
```

<a id="sym-1508937"></a>

## FRHICommandGLCommandString::TStr

Source/Runtime/OpenGLDrv/Public/OpenGLUtil.h, строка 138 · function

```
const TCHAR * FRHICommandGLCommandString::TStr()
```

Возвращает результат TEXT с аргументами "FRHICommandGLCommand". Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 138–138

```
138 Возвращает TEXT("FRHICommandGLCommand")
```

<a id="sym-1508938"></a>

## DEFINE_LOG_CATEGORY_STATIC

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 15 · prototype

```
THIRD_PARTY_INCLUDES_START THIRD_PARTY_INCLUDES_END DEFINE_LOG_CATEGORY_STATIC(LogOpusAudioDecoder,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-424)

<a id="sym-1508939"></a>

## FOpusDecoderWrapper::FOpusDecoderWrapper

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 44 · function

```
FOpusDecoderWrapper::FOpusDecoderWrapper(uint32 SampleRate,uint8 NumChannels)
```

AST · строки 44–55

```
46 Вызывает check(NumChannels <= 8)
47 Объявляет — const UnrealChannelLayout& Layout = UnrealMappings[NumChannels-1];
48 Ветка препроцессора — #if USE_UE_MEM_ALLOC
49   Объявляет — int32 DecSize = opus_multistream_decoder_get_size(Layout.NumStreams, Layout.NumCoupledStreams);
50   Записывает в Decoder значение (OpusMSDecoder*)FMemory::Malloc(DecSize)
51   Записывает в DecError значение opus_multistream_decoder_init(Decoder, SampleRate, NumChannels, Layout.NumStreams, Layout.NumCoupledStreams, Layout.Mapping)
52   Ветка препроцессора — #else
53     Записывает в Decoder значение opus_multistream_decoder_create(SampleRate, NumChannels, Layout.NumStreams, Layout.NumCoupledStreams, Layout.Mapping, &DecError)
```

<a id="sym-1508940"></a>

## FOpusDecoderWrapper::~FOpusDecoderWrapper

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 57 · function

```
FOpusDecoderWrapper::~FOpusDecoderWrapper()
```

AST · строки 57–64

```
59 Ветка препроцессора — #if USE_UE_MEM_ALLOC
60   Вызывает FMemory::Free(Decoder)
61   Ветка препроцессора — #else
62     Вызывает opus_multistream_decoder_destroy(Decoder)
```

<a id="sym-1508941"></a>

## FOpusDecoderWrapper::Decode

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 66 · function

```
int32 FOpusDecoderWrapper::Decode(const uint8 * FrameData,uint16 FrameSize,int16 * OutPCMData,int32 SampleSize)
```

Возвращает результат opus_multistream_decode с аргументами Decoder, FrameData, FrameSize, OutPCMData, SampleSize, 0. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 66–69

```
68 Возвращает opus_multistream_decode(Decoder, FrameData, FrameSize, OutPCMData, SampleSize, 0)
```

<a id="sym-1508942"></a>

## FOpusDecoderWrapper::WasInitialisedSuccessfully

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 71 · function

```
bool FOpusDecoderWrapper::WasInitialisedSuccessfully() const
```

Результат определяет оператор == для левого операнда DecError и правого операнда OPUS_OK.

AST · строки 71–74

```
73 Возвращает DecError == OPUS_OK
```

<a id="sym-1508943"></a>

## FOpusAudioInfo::FOpusAudioInfo

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 84 · function

```
FOpusAudioInfo::FOpusAudioInfo()
```

AST · строки 84–87

```
85 Инициализирует — : OpusDecoderWrapper(nullptr)
86 Пустое тело функции.
```

<a id="sym-1508944"></a>

## FOpusAudioInfo::~FOpusAudioInfo

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 89 · function

```
FOpusAudioInfo::~FOpusAudioInfo()
```

AST · строки 89–96

```
91 Если (OpusDecoderWrapper != nullptr)
93   Операция — delete OpusDecoderWrapper
94   Записывает в OpusDecoderWrapper значение nullptr
```

<a id="sym-1508945"></a>

## FOpusAudioInfo::ParseHeader

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 99 · function

```
bool FOpusAudioInfo::ParseHeader(FHeader & OutHeader,uint32 & OutNumRead,const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize)
```

AST · строки 99–130

```
101 Записывает в OutNumRead значение 0
103 Если ((int32)InSrcBufferDataSize < FHeader::HeaderSize())
105   Возвращает false
108 Объявляет — auto Read = [&InSrcBufferData, &OutNumRead](void* To, int32 NumBytes) -> void { FMemory::Memcpy(To, InSrcBufferData, NumBytes); InSrcBufferData += NumBytes; OutNumRead += NumBytes; };
115 Вызывает Read(OutHeader.Identifier, 8)
116 Если (FMemory::Memcmp(OutHeader.Identifier, FHeader::OPUS_ID, 8))
118   Возвращает false
120 Вызывает Read(&OutHeader.Version, sizeof(uint8))
121 Вызывает Read(&OutHeader.NumChannels, sizeof(uint8))
122 Вызывает Read(&OutHeader.SampleRate, sizeof(uint32))
123 Вызывает Read(&OutHeader.EncodedSampleRate, sizeof(uint32))
124 Вызывает Read(&OutHeader.ActiveSampleCount, sizeof(uint64))
125 Вызывает Read(&OutHeader.NumEncodedFrames, sizeof(uint32))
126 Вызывает Read(&OutHeader.NumPreSkipSamples, sizeof(int32))
127 Вызывает Read(&OutHeader.NumSilentSamplesAtBeginning, sizeof(int32))
128 Вызывает Read(&OutHeader.NumSilentSamplesAtEnd, sizeof(int32))
129 Возвращает true
```

<a id="sym-1508946"></a>

## FOpusAudioInfo::ParseHeader::__anon220426ab0102

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 109 · function

```
void FOpusAudioInfo::ParseHeader::__anon220426ab0102(void* To, int32 NumBytes)
```

Лямбда AST · строки 109–113

```
108 Захват лямбды — [&InSrcBufferData, &OutNumRead]
110 Вызывает FMemory::Memcpy(To, InSrcBufferData, NumBytes)
111 Обновляет InSrcBufferData операцией += с NumBytes
112 Обновляет OutNumRead операцией += с NumBytes
```

<a id="sym-1508947"></a>

## FOpusAudioInfo::ParseHeader

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 132 · function

```
bool FOpusAudioInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,struct FSoundQualityInfo * QualityInfo)
```

AST · строки 132–161

```
134 Записывает в SrcBufferData значение InSrcBufferData
135 Записывает в SrcBufferDataSize значение InSrcBufferDataSize
136 Записывает в SrcBufferOffset значение 0
137 Записывает в CurrentSampleCount значение 0
139 Вызывает Header.Reset()
140 Если (!ParseHeader(Header, SrcBufferOffset, InSrcBufferData, InSrcBufferDataSize))
142   Возвращает false
146 Записывает в AudioDataOffset значение SrcBufferOffset
148 Записывает в TrueSampleCount значение (uint32)Header.ActiveSampleCount * Header.NumChannels
149 Записывает в NumChannels значение Header.NumChannels
152 Если (QualityInfo)
154   Записывает в QualityInfo->SampleRate значение Header.SampleRate
155   Записывает в QualityInfo->NumChannels значение Header.NumChannels
156   Записывает в QualityInfo->SampleDataSize значение (uint32)Header.ActiveSampleCount * QualityInfo->NumChannels * sizeof(int16)
157   Записывает в QualityInfo->Duration значение (float)((double)Header.ActiveSampleCount / QualityInfo->SampleRate)
160 Возвращает true
```

<a id="sym-1508948"></a>

## FOpusAudioInfo::CreateDecoder

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 163 · function

```
bool FOpusAudioInfo::CreateDecoder()
```

AST · строки 163–177

```
165 Вызывает check(OpusDecoderWrapper == nullptr)
166 Записывает в OpusDecoderWrapper значение new FOpusDecoderWrapper(Header.EncodedSampleRate, NumChannels)
167 Если (!OpusDecoderWrapper->WasInitialisedSuccessfully())
169   Операция — delete OpusDecoderWrapper
170   Записывает в OpusDecoderWrapper значение nullptr
171   Возвращает false
174 Записывает в NumRemainingSamplesToSkip значение Header.NumSilentSamplesAtBeginning + Header.NumPreSkipSamples
175 Вызывает PreviousDecodedUnusedSamples.Empty()
176 Возвращает true
```

<a id="sym-1508949"></a>

## FOpusAudioInfo::GetFrameSize

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 179 · function

```
int32 FOpusAudioInfo::GetFrameSize()
```

AST · строки 179–186

```
183 Объявляет — uint16 FrameSize = 0;
184 Вызывает Read(&FrameSize, sizeof(uint16))
185 Возвращает (int32)FrameSize
```

<a id="sym-1508950"></a>

## FOpusAudioInfo::GetMaxFrameSizeSamples

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 188 · function

```
uint32 FOpusAudioInfo::GetMaxFrameSizeSamples() const
```

AST · строки 188–194

```
191 Объявляет — const int32 OPUS_MAX_FRAME_SIZE_MS = 20;
193 Возвращает Header.EncodedSampleRate * OPUS_MAX_FRAME_SIZE_MS * 2 / 1000
```

<a id="sym-1508951"></a>

## FOpusAudioInfo::Decode

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 196 · function

```
FDecodeResult FOpusAudioInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

AST · строки 196–330

```
198 Объявляет — FDecodeResult Result;
200 Если (OpusDecoderWrapper)
202   Объявляет — const int32 kFrameBytes = NumChannels * sizeof(int16);
203   Объявляет — int32 OutputSizeToGo = OutputPCMDataSize;
204   Объявляет — int32 CompressedSizeToGo = CompressedDataSize;
205   Объявляет — const uint8* InputDataPtr = CompressedData;
206   Объявляет — uint8* OutputDataPtr = OutPCMData;
208   Записывает в Result.NumAudioFramesProduced значение 0
209   Цикл с условием — while(OutputSizeToGo > 0)
212     Если (PreviousDecodedUnusedSamples.Num())
214       Вызывает check(NumRemainingSamplesToSkip == 0)
215       Объявляет — int32 MaxToCopyOut = OutputSizeToGo >= PreviousDecodedUnusedSamples.Num() ? PreviousDecodedUnusedSamples.Num() : OutputSizeToGo;
216       Вызывает FMemory::Memcpy(OutputDataPtr, PreviousDecodedUnusedSamples.GetData(), MaxToCopyOut)
217       Вызывает PreviousDecodedUnusedSamples.RemoveAt(0, MaxToCopyOut)
218       Обновляет OutputSizeToGo операцией -= с MaxToCopyOut
219       Обновляет OutputDataPtr операцией += с MaxToCopyOut
221       Обновляет Result.NumAudioFramesProduced операцией += с MaxToCopyOut / kFrameBytes
222       Если (OutputSizeToGo == 0 || PreviousDecodedUnusedSamples.Num())
224         Записывает в Result.NumCompressedBytesConsumed значение InputDataPtr - CompressedData
225         Записывает в Result.NumPcmBytesProduced значение Result.NumAudioFramesProduced * kFrameBytes
226         Возвращает Result
230     Если (CompressedSizeToGo <= 0)
232       Выходит из ближайшего цикла или switch — break;
236     Объявляет — const int32 AvailableSampleOutputSize = OutputSizeToGo / kFrameBytes;
238     Объявляет — int32 ChunkToDecodeSize = 0;
239     Объявляет — int32 ActualChunkSize = 0;
241     Объявляет — const uint8* ChunkToDecodePtr = InputDataPtr;
242     Если (!bIsStreaming)
245       Записывает в ChunkToDecodeSize значение (int32)InputDataPtr[0] + ((int32)InputDataPtr[1] << 8)
246       Записывает в ActualChunkSize значение ChunkToDecodeSize + 2
247       Обновляет ChunkToDecodePtr операцией += с 2
249     Иначе
253       Записывает в ChunkToDecodeSize значение CompressedDataSize
254       Записывает в ActualChunkSize значение ChunkToDecodeSize
258     Объявляет — int32 NumDecodedFrames = OpusDecoderWrapper->Decode(ChunkToDecodePtr, ChunkToDecodeSize, (int16*)OutputDataPtr, AvailableSampleOutputSize);
259     Если (NumDecodedFrames >= 0)
261       Обновляет CompressedSizeToGo операцией -= с ActualChunkSize
262       Обновляет InputDataPtr операцией += с ActualChunkSize
263       Если (NumRemainingSamplesToSkip)
265         Если (NumRemainingSamplesToSkip >= NumDecodedFrames)
267           Обновляет NumRemainingSamplesToSkip операцией -= с NumDecodedFrames
268           Записывает в NumDecodedFrames значение 0
270         Иначе
272           Объявляет — uint8* FirstUsable = OutputDataPtr + NumRemainingSamplesToSkip * kFrameBytes;
273           Объявляет — int32 UsableSize = (NumDecodedFrames - NumRemainingSamplesToSkip) * kFrameBytes;
274           Вызывает FMemory::Memmove(OutputDataPtr, FirstUsable, UsableSize)
275           Обновляет NumDecodedFrames операцией -= с NumRemainingSamplesToSkip
276           Записывает в NumRemainingSamplesToSkip значение 0
279       Обновляет Result.NumAudioFramesProduced операцией += с NumDecodedFrames
280       Обновляет OutputSizeToGo операцией -= с NumDecodedFrames * kFrameBytes
281       Обновляет OutputDataPtr операцией += с NumDecodedFrames * kFrameBytes
284     Иначе
284       Если (NumDecodedFrames == OPUS_BUFFER_TOO_SMALL)
286         Объявляет — int32 NumSampleSpaceNeeded = GetMaxFrameSizeSamples();
287         Объявляет — int32 NumPrevBefore = PreviousDecodedUnusedSamples.Num();
288         Вызывает PreviousDecodedUnusedSamples.AddUninitialized(NumSampleSpaceNeeded * kFrameBytes)
289         Объявляет — uint8* TempPtr = PreviousDecodedUnusedSamples.GetData() + NumPrevBefore;
290         Записывает в NumDecodedFrames значение OpusDecoderWrapper->Decode(ChunkToDecodePtr, ChunkToDecodeSize, (int16*)TempPtr, NumSampleSpaceNeeded)
291         Если (NumDecodedFrames >= 0)
293           Объявляет — int32 NumPrevNow = NumDecodedFrames * kFrameBytes;
294           Вызывает PreviousDecodedUnusedSamples.SetNum(NumPrevNow)
295           Обновляет CompressedSizeToGo операцией -= с ActualChunkSize
296           Обновляет InputDataPtr операцией += с ActualChunkSize
297           Если (NumRemainingSamplesToSkip)
299             Объявляет — const int32 NumBytesToSkip = NumRemainingSamplesToSkip * kFrameBytes;
300             Если (NumBytesToSkip >= NumPrevNow)
302               Вызывает PreviousDecodedUnusedSamples.SetNum(0, EAllowShrinking::No)
303               Обновляет NumRemainingSamplesToSkip операцией -= с NumPrevNow / kFrameBytes
305             Иначе
307               Вызывает PreviousDecodedUnusedSamples.RemoveAt(0, NumBytesToSkip)
308               Записывает в NumRemainingSamplesToSkip значение 0
311           Переходит к следующей итерации — continue;
313         Иначе
315           Вызывает UE_LOGF(LogOpusAudioDecoder, Error, "opus_multistream_decode() returned %d while decoding into temporary buffer", NumDecodedFrames)
316           Возвращает FDecodeResult()
319       Иначе
322         Вызывает UE_LOGF(LogOpusAudioDecoder, Error, "opus_multistream_decode() returned %d", NumDecodedFrames)
323         Возвращает FDecodeResult()
326   Записывает в Result.NumCompressedBytesConsumed значение InputDataPtr - CompressedData
327   Записывает в Result.NumPcmBytesProduced значение Result.NumAudioFramesProduced * kFrameBytes
329 Возвращает Result
```

<a id="sym-1508952"></a>

## FOpusAudioInfo::PrepareToLoop

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 332 · function

```
void FOpusAudioInfo::PrepareToLoop()
```

AST · строки 332–337

```
334 Вызывает IStreamedCompressedInfo::PrepareToLoop()
335 Записывает в NumRemainingSamplesToSkip значение Header.NumSilentSamplesAtBeginning + Header.NumPreSkipSamples
336 Вызывает PreviousDecodedUnusedSamples.Empty()
```

<a id="sym-1508953"></a>

## FOpusAudioInfo::SeekToTime

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 339 · function

```
void FOpusAudioInfo::SeekToTime(const float InSeekTime)
```

AST · строки 339–355

```
341 Если (GetStreamingSoundWaveData().IsValid())
343   Вызывает IStreamedCompressedInfo::SeekToTime(InSeekTime)
345 Иначе
345   Если (SrcBufferData && SrcBufferDataSize)
347     Объявляет — uint32 SeekFrameNum = 0;
348     Если (InSeekTime > 0.0f)
350       Записывает в SeekFrameNum значение (uint32)(InSeekTime * Header.SampleRate)
353     Вызывает SeekToFrame(SeekFrameNum)
```

<a id="sym-1508954"></a>

## FOpusAudioInfo::SeekToFrame

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 357 · function

```
void FOpusAudioInfo::SeekToFrame(const uint32 InSeekFrame)
```

AST · строки 357–397

```
359 Объявляет — int32 NumSamplesToSkipInChunk = 0;
360 Если (GetStreamingSoundWaveData().IsValid())
362   Вызывает IStreamedCompressedInfo::SeekToFrame(InSeekFrame)
364 Иначе
364   Если (SrcBufferData && SrcBufferDataSize)
366     Объявляет — uint32 SeekSampleNum = InSeekFrame * NumChannels;
367     Объявляет — const uint8* ChunkPtr = SrcBufferData + AudioDataOffset;
368     Объявляет — const uint8* const EndPtr = SrcBufferData + SrcBufferDataSize;
369     Объявляет — uint32 CurrentChunkSampleNum = 0;
370     Цикл с условием — while (ChunkPtr < EndPtr)
372       Объявляет — uint32 ChunkSize = (uint32)ChunkPtr[0] + ((uint32)ChunkPtr[1] << 8);
373       Объявляет — int32 ExpectedFrames = opus_packet_get_nb_frames(ChunkPtr + 2, ChunkSize);
374       Объявляет — int32 ExpectedFrameSize = opus_packet_get_samples_per_frame(ChunkPtr + 2, Header.EncodedSampleRate);
375       Объявляет — int32 NumExpectedTotal = ExpectedFrames * ExpectedFrameSize * NumChannels;
377       Если (SeekSampleNum >= CurrentChunkSampleNum && SeekSampleNum < CurrentChunkSampleNum + NumExpectedTotal)
379         Записывает в CurrentSampleCount значение CurrentChunkSampleNum
380         Записывает в SrcBufferOffset значение ChunkPtr - SrcBufferData
381         Записывает в NumSamplesToSkipInChunk значение SeekSampleNum - CurrentChunkSampleNum
382         Выходит из ближайшего цикла или switch — break;
384       Обновляет CurrentChunkSampleNum операцией += с NumExpectedTotal
385       Обновляет ChunkPtr операцией += с ChunkSize + 2
388     Если (ChunkPtr >= EndPtr)
390       Записывает в CurrentSampleCount значение SeekSampleNum
391       Записывает в SrcBufferOffset значение SrcBufferDataSize
395 Записывает в NumRemainingSamplesToSkip значение Header.NumSilentSamplesAtBeginning + Header.NumPreSkipSamples + NumSamplesToSkipInChunk
396 Вызывает PreviousDecodedUnusedSamples.Empty()
```

<a id="sym-1508955"></a>

## FOpusAudioDecoderModule::StartupModule

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 404 · function

```
void FOpusAudioDecoderModule::StartupModule()
```

AST · строки 404–407

```
406 Записывает в Factory значение MakeUnique<FSimpleAudioInfoFactory>([] { return new FOpusAudioInfo(); }, Audio::NAME_OPUS)
```

<a id="sym-1508956"></a>

## FOpusAudioDecoderModule::StartupModule::__anon220426ab0202

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 406 · function

```
FOpusAudioDecoderModule::StartupModule::__anon220426ab0202
```

Лямбда AST · строки 406–406

```
406 Захват лямбды — []
406 Возвращает new FOpusAudioInfo()
```

<a id="sym-1508957"></a>

## FOpusAudioDecoderModule::ShutdownModule

Source/Runtime/OpusAudioDecoder/Module/Private/OpusAudioInfo.cpp, строка 409 · function

```
void FOpusAudioDecoderModule::ShutdownModule()
```

AST · строки 409–409

```
409 Пустое тело функции.
```

<a id="sym-1508958"></a>

## FOpusAudioInfo::FOpusAudioInfo

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 21 · prototype

```
FOpusAudioInfo::FOpusAudioInfo()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508943)

<a id="sym-1508959"></a>

## FOpusAudioInfo::~FOpusAudioInfo

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 22 · prototype

```
FOpusAudioInfo::~FOpusAudioInfo()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508944)

<a id="sym-1508960"></a>

## FOpusAudioInfo::ParseHeader

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 24 · prototype

```
bool FOpusAudioInfo::ParseHeader(const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize,FSoundQualityInfo * QualityInfo)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508947)

Комментарий исходника

```
~ Begin IStreamedCompressedInfo Interface
```

<a id="sym-1508961"></a>

## FOpusAudioInfo::GetFrameSize

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 25 · prototype

```
int32 FOpusAudioInfo::GetFrameSize()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508949)

<a id="sym-1508962"></a>

## FOpusAudioInfo::GetMaxFrameSizeSamples

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 26 · prototype

```
uint32 FOpusAudioInfo::GetMaxFrameSizeSamples() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508950)

<a id="sym-1508963"></a>

## FOpusAudioInfo::CreateDecoder

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 27 · prototype

```
bool FOpusAudioInfo::CreateDecoder()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508948)

<a id="sym-1508964"></a>

## FOpusAudioInfo::Decode

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 28 · prototype

```
FDecodeResult FOpusAudioInfo::Decode(const uint8 * CompressedData,const int32 CompressedDataSize,uint8 * OutPCMData,const int32 OutputPCMDataSize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508951)

<a id="sym-1508965"></a>

## FOpusAudioInfo::PrepareToLoop

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 29 · prototype

```
void FOpusAudioInfo::PrepareToLoop()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508952)

<a id="sym-1508966"></a>

## FOpusAudioInfo::SeekToTime

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 30 · prototype

```
void FOpusAudioInfo::SeekToTime(const float SeekTime)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508953)

<a id="sym-1508967"></a>

## FOpusAudioInfo::SeekToFrame

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 31 · prototype

```
void FOpusAudioInfo::SeekToFrame(const uint32 SeekFrame)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508954)

<a id="sym-1508968"></a>

## FOpusAudioInfo::FHeader::Reset

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 46 · function

```
void FOpusAudioInfo::FHeader::Reset()
```

AST · строки 46–58

```
48 Вызывает FMemory::Memzero(Identifier)
49 Записывает в Version значение 0
50 Записывает в NumChannels значение 0
51 Записывает в SampleRate значение 0
52 Записывает в EncodedSampleRate значение 0
53 Записывает в ActiveSampleCount значение 0
54 Записывает в NumEncodedFrames значение 0
55 Записывает в NumPreSkipSamples значение 0
56 Записывает в NumSilentSamplesAtBeginning значение 0
57 Записывает в NumSilentSamplesAtEnd значение 0
```

<a id="sym-1508969"></a>

## FOpusAudioInfo::FHeader::HeaderSize

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 61 · function

```
int32 FOpusAudioInfo::FHeader::HeaderSize()
```

AST · строки 61–74

```
63 Возвращает sizeof(char)*8 // Identifier + sizeof(uint8) // Version + sizeof(uint8) // NumChannels + sizeof(uint32) // SampleRate + sizeof(uint32) // EncodedSampleRate + sizeof(uint64) // ActiveSampleCount + sizeof(uint32) // NumEncodedFrames + sizeof(int32) // NumPreSkipSamples + sizeof(int32) // NumSilentSamplesAtBeginning + sizeof(int32)
```

<a id="sym-1508970"></a>

## FOpusAudioInfo::ParseHeader

Source/Runtime/OpusAudioDecoder/Module/Public/Decoders/OpusAudioInfo.h, строка 76 · prototype

```
bool FOpusAudioInfo::ParseHeader(FHeader & OutHeader,uint32 & OutNumRead,const uint8 * InSrcBufferData,uint32 InSrcBufferDataSize)
```

[Разбор связанной реализации](symbols-1509.md#sym-1508945)

<a id="sym-1508971"></a>

## UBasicOverlays::PostInitProperties

Source/Runtime/Overlay/Private/Assets/BasicOverlays.cpp, строка 12 · function

```
void UBasicOverlays::PostInitProperties()
```

AST · строки 12–22

```
14 Ветка препроцессора — #if WITH_EDITORONLY_DATA
15   Если (!HasAnyFlags(RF_ClassDefaultObject))
17     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
21 Вызывает Super::PostInitProperties()
```

<a id="sym-1508972"></a>

## UBasicOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Private/Assets/BasicOverlays.cpp, строка 24 · function

```
void UBasicOverlays::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 24–29

```
26 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
27 Вызывает Super::GetAssetRegistryTags(OutTags)
28 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1508973"></a>

## UBasicOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Private/Assets/BasicOverlays.cpp, строка 31 · function

```
void UBasicOverlays::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 31–41

```
33 Ветка препроцессора — #if WITH_EDITORONLY_DATA
34   Если (AssetImportData)
36     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
40 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1508974"></a>

## UBasicOverlays::GetAllOverlays

Source/Runtime/Overlay/Private/Assets/BasicOverlays.cpp, строка 43 · function

```
TArray<FOverlayItem> UBasicOverlays::GetAllOverlays() const
```

AST · строки 43–46

```
45 Возвращает Overlays
```

<a id="sym-1508975"></a>

## UBasicOverlays::GetOverlaysForTime

Source/Runtime/Overlay/Private/Assets/BasicOverlays.cpp, строка 48 · function

```
void UBasicOverlays::GetOverlaysForTime(const FTimespan & Time,TArray<FOverlayItem> & OutOverlays) const
```

AST · строки 48–59

```
50 Вызывает OutOverlays.Empty()
52 Перебор — for (const FOverlayItem& Overlay : Overlays)
54   Если (Overlay.StartTime <= Time && Time < Overlay.EndTime)
56     Вызывает OutOverlays.Add(Overlay)
```

<a id="sym-1508976"></a>

## ULocalizedOverlays::PostInitProperties

Source/Runtime/Overlay/Private/Assets/LocalizedOverlays.cpp, строка 16 · function

```
void ULocalizedOverlays::PostInitProperties()
```

AST · строки 16–26

```
18 Ветка препроцессора — #if WITH_EDITORONLY_DATA
19   Если (!HasAnyFlags(RF_ClassDefaultObject))
21     Записывает в AssetImportData значение NewObject<UAssetImportData>(this, TEXT("AssetImportData"))
25 Вызывает Super::PostInitProperties()
```

<a id="sym-1508977"></a>

## ULocalizedOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Private/Assets/LocalizedOverlays.cpp, строка 28 · function

```
void ULocalizedOverlays::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

AST · строки 28–33

```
30 Операция — PRAGMA_DISABLE_DEPRECATION_WARNINGS
31 Вызывает Super::GetAssetRegistryTags(OutTags)
32 Операция — PRAGMA_ENABLE_DEPRECATION_WARNINGS
```

<a id="sym-1508978"></a>

## ULocalizedOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Private/Assets/LocalizedOverlays.cpp, строка 35 · function

```
void ULocalizedOverlays::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

AST · строки 35–45

```
37 Ветка препроцессора — #if WITH_EDITORONLY_DATA
38   Если (AssetImportData)
40     Вызывает Context.AddTag(FAssetRegistryTag(SourceFileTagName(), AssetImportData->GetSourceData().ToJson(), FAssetRegistryTag::TT_Hidden))
44 Вызывает Super::GetAssetRegistryTags(Context)
```

<a id="sym-1508979"></a>

## ULocalizedOverlays::GetCurrentLocaleOverlays

Source/Runtime/Overlay/Private/Assets/LocalizedOverlays.cpp, строка 47 · function

```
UBasicOverlays * ULocalizedOverlays::GetCurrentLocaleOverlays() const
```

AST · строки 47–66

```
49 Объявляет — UBasicOverlays* OverlaysToUse = DefaultOverlays;
52 Объявляет — FInternationalization& Internationalization = FInternationalization::Get();
54 Объявляет — const TArray<FString> PrioritizedCultureNames = Internationalization.GetPrioritizedCultureNames(Internationalization.GetCurrentCulture()->GetName());
56 Перебор — for (const FString& CultureName : PrioritizedCultureNames)
58   Если (LocaleToOverlaysMap.Contains(CultureName))
60     Записывает в OverlaysToUse значение *LocaleToOverlaysMap.Find(CultureName)
61     Выходит из ближайшего цикла или switch — break;
65 Возвращает OverlaysToUse
```

<a id="sym-1508980"></a>

## ULocalizedOverlays::GetAllOverlays

Source/Runtime/Overlay/Private/Assets/LocalizedOverlays.cpp, строка 68 · function

```
TArray<FOverlayItem> ULocalizedOverlays::GetAllOverlays() const
```

AST · строки 68–73

```
70 Объявляет — UBasicOverlays* OverlaysToUse = GetCurrentLocaleOverlays();
72 Возвращает (OverlaysToUse != nullptr) ? OverlaysToUse->GetAllOverlays() : TArray<FOverlayItem>()
```

<a id="sym-1508981"></a>

## ULocalizedOverlays::GetOverlaysForTime

Source/Runtime/Overlay/Private/Assets/LocalizedOverlays.cpp, строка 75 · function

```
void ULocalizedOverlays::GetOverlaysForTime(const FTimespan & Time,TArray<FOverlayItem> & OutOverlays) const
```

AST · строки 75–85

```
77 Вызывает OutOverlays.Empty()
79 Объявляет — UBasicOverlays* OverlaysToUse = GetCurrentLocaleOverlays();
81 Если (OverlaysToUse != nullptr)
83   Вызывает OverlaysToUse->GetOverlaysForTime(Time, OutOverlays)
```

<a id="sym-1508982"></a>

## FOverlaysImporter::FOverlaysImporter

Source/Runtime/Overlay/Private/Factories/OverlaysImporter.cpp, строка 8 · function

```
FOverlaysImporter::FOverlaysImporter()
```

AST · строки 8–11

```
9 Инициализирует — : FileType(EOverlaysFileType::Unknown)
10 Пустое тело функции.
```

<a id="sym-1508983"></a>

## FOverlaysImporter::~FOverlaysImporter

Source/Runtime/Overlay/Private/Factories/OverlaysImporter.cpp, строка 13 · function

```
FOverlaysImporter::~FOverlaysImporter()
```

AST · строки 13–15

```
14 Пустое тело функции.
```

<a id="sym-1508984"></a>

## FOverlaysImporter::OpenFile

Source/Runtime/Overlay/Private/Factories/OverlaysImporter.cpp, строка 17 · function

```
bool FOverlaysImporter::OpenFile(const FString & FilePath)
```

AST · строки 17–50

```
19 Вызывает Reset()
20 Объявляет — bool bValidFile = false;
21 Записывает в Filename значение FilePath
24 Если (FPaths::GetExtension(Filename) == TEXT("srt"))
26   Вызывает FFileHelper::LoadFileToString(FileContents, *Filename)
29   Вызывает FileContents.TrimStartInline()
32   Объявляет — int32 IndexOfNewLine = INDEX_NONE;
33   Объявляет — FString FirstLine = FileContents.Left(FileContents.FindChar(TEXT('\n'), IndexOfNewLine)).TrimStartAndEnd();
35   Записывает в bValidFile значение IndexOfNewLine != INDEX_NONE && FirstLine == TEXT("1")
37   Если (bValidFile)
39     Записывает в FileType значение EOverlaysFileType::SubRipSubtitles
43 Если (!bValidFile)
46   Вызывает Reset()
49 Возвращает bValidFile
```

<a id="sym-1508985"></a>

## FOverlaysImporter::Reset

Source/Runtime/Overlay/Private/Factories/OverlaysImporter.cpp, строка 52 · function

```
void FOverlaysImporter::Reset()
```

AST · строки 52–57

```
54 Вызывает Filename.Empty()
55 Вызывает FileContents.Empty()
56 Записывает в FileType значение EOverlaysFileType::Unknown
```

<a id="sym-1508986"></a>

## FOverlaysImporter::ImportBasic

Source/Runtime/Overlay/Private/Factories/OverlaysImporter.cpp, строка 59 · function

```
bool FOverlaysImporter::ImportBasic(TArray<FOverlayItem> & OutOverlays) const
```

AST · строки 59–82

```
61 Объявляет — bool bImported = false;
63 Вызывает OutOverlays.Empty()
65 Выбор ветви — switch (FileType)
67   Ветка EOverlaysFileType::SubRipSubtitles
69     Записывает в bImported значение ParseSubRipSubtitles(OutOverlays)
71     Выходит из ближайшего цикла или switch — break;
73   Ветка EOverlaysFileType::Unknown
74   Ветка default
76     Записывает в bImported значение false
78     Выходит из ближайшего цикла или switch — break;
81 Возвращает bImported
```

<a id="sym-1508987"></a>

## FOverlaysImporter::ParseSubRipSubtitles

Source/Runtime/Overlay/Private/Factories/OverlaysImporter.cpp, строка 84 · function

```
bool FOverlaysImporter::ParseSubRipSubtitles(TArray<FOverlayItem> & OutSubtitles) const
```

AST · строки 84–162

```
87 Объявляет — TArray<FString> Lines;
88 Вызывает FileContents.ParseIntoArrayLines(Lines, false)
90 Объявляет — int32 LineIndex = 0;
92 Цикл с условием — while (LineIndex < Lines.Num())
95   Объявляет — FString ExpectedSubtitleIndex = FString::FromInt(OutSubtitles.Num() + 1);
96   Вызывает Lines[LineIndex].TrimStartAndEndInline()
97   Объявляет — FString TrimmedIndexLine = Lines[LineIndex++];
99   Если (ExpectedSubtitleIndex != TrimmedIndexLine)
102     Вызывает ensureMsgf(false, TEXT("Failed to parse %s - subtitle indices are not sequential or the file is malformed."), *Filename)
103     Выходит из ближайшего цикла или switch — break;
106   Объявляет — FOverlayItem CurrentSubtitle;
110   Объявляет — TArray<FString> Timespans;
111   Вызывает Lines[LineIndex++].ParseIntoArray(Timespans, TEXT("-->"))
113   Если (Timespans.Num() != 2)
115     Вызывает ensureMsgf(false, TEXT("Failed to parse %s - subtitle %s does not have a defined start and end time"), *Filename, *ExpectedSubtitleIndex)
116     Выходит из ближайшего цикла или switch — break;
120   Вызывает Timespans[0].TrimStartAndEndInline()
121   Вызывает Timespans[1].TrimStartAndEndInline()
123   Если (!FTimespan::Parse(Timespans[0], CurrentSubtitle.StartTime) || !FTimespan::Parse(Timespans[1], CurrentSubtitle.EndTime))
125     Вызывает ensureMsgf(false, TEXT("Failed to parse %s - times are malformed for subtitle %s"), *Filename, *ExpectedSubtitleIndex)
126     Выходит из ближайшего цикла или switch — break;
130   Цикл с условием — while (LineIndex < Lines.Num())
132     Вызывает Lines[LineIndex].TrimStartInline()
133     Если (Lines[LineIndex].IsEmpty())
135       Выходит из ближайшего цикла или switch — break;
138     Если (!CurrentSubtitle.Text.IsEmpty())
140       Вызывает CurrentSubtitle.Text.Append(TEXT("\n"))
143     Вызывает CurrentSubtitle.Text.Append(Lines[LineIndex++])
147   Вызывает OutSubtitles.Add(CurrentSubtitle)
150   Цикл с условием — while (LineIndex < Lines.Num())
152     Вызывает Lines[LineIndex].TrimStartInline()
153     Если (!Lines[LineIndex].IsEmpty())
155       Выходит из ближайшего цикла или switch — break;
157     Операция — ++LineIndex
161 Возвращает LineIndex == Lines.Num()
```

<a id="sym-1508988"></a>

## DEFINE_LOG_CATEGORY

Source/Runtime/Overlay/Private/OverlayModule.cpp, строка 8 · prototype

```
DEFINE_LOG_CATEGORY(LogOverlay)
```

[Одноимённые определения макроса](macros.md#macro-422)

<a id="sym-1508989"></a>

## FOverlayModule::StartupModule

Source/Runtime/Overlay/Private/OverlayModule.cpp, строка 20 · function

```
void FOverlayModule::StartupModule()
```

AST · строки 20–26

```
22 Ветка препроцессора — #if WITH_EDITOR
24   Вызывает FModuleManager::Get().LoadModule(TEXT("OverlayEditor"))
```

<a id="sym-1508990"></a>

## FOverlayModule::ShutdownModule

Source/Runtime/Overlay/Private/OverlayModule.cpp, строка 28 · function

```
void FOverlayModule::ShutdownModule()
```

AST · строки 28–28

```
28 Пустое тело функции.
```

<a id="sym-1508991"></a>

## FOverlayModule::SupportsDynamicReloading

Source/Runtime/Overlay/Private/OverlayModule.cpp, строка 30 · function

```
bool FOverlayModule::SupportsDynamicReloading()
```

Каждый обычный вызов этой реализации возвращает false.

AST · строки 30–33

```
32 Возвращает false
```

<a id="sym-1508992"></a>

## IMPLEMENT_MODULE

Source/Runtime/Overlay/Private/OverlayModule.cpp, строка 38 · prototype

```
IMPLEMENT_MODULE(FOverlayModule,Overlay)
```

[Одноимённые определения макроса](macros.md#macro-656)

<a id="sym-1508993"></a>

## DECLARE_LOG_CATEGORY_EXTERN

Source/Runtime/Overlay/Private/OverlayPrivate.h, строка 8 · prototype

```
DECLARE_LOG_CATEGORY_EXTERN(LogOverlay,Log,All)
```

[Одноимённые определения макроса](macros.md#macro-328)

Комментарий исходника

```
Declares a log category for this module.
```

<a id="sym-1508994"></a>

## UBasicOverlays::GetAllOverlays

Source/Runtime/Overlay/Public/BasicOverlays.h, строка 48 · prototype

```
TArray<FOverlayItem> UBasicOverlays::GetAllOverlays() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508974)

<a id="sym-1508995"></a>

## UBasicOverlays::GetOverlaysForTime

Source/Runtime/Overlay/Public/BasicOverlays.h, строка 49 · prototype

```
void UBasicOverlays::GetOverlaysForTime(const FTimespan & Time,TArray<FOverlayItem> & OutOverlays) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508975)

<a id="sym-1508996"></a>

## UBasicOverlays::PostInitProperties

Source/Runtime/Overlay/Public/BasicOverlays.h, строка 55 · prototype

```
void UBasicOverlays::PostInitProperties()
```

[Разбор связанной реализации](symbols-1509.md#sym-1508971)

<a id="sym-1508997"></a>

## UBasicOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Public/BasicOverlays.h, строка 56 · prototype

```
void UBasicOverlays::GetAssetRegistryTags(FAssetRegistryTagsContext Context) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508973)

<a id="sym-1508998"></a>

## UBasicOverlays::GetAssetRegistryTags

Source/Runtime/Overlay/Public/BasicOverlays.h, строка 58 · prototype

```
void UBasicOverlays::GetAssetRegistryTags(TArray<FAssetRegistryTag> & OutTags) const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508972)

<a id="sym-1508999"></a>

## IOverlayModule::~IOverlayModule

Source/Runtime/Overlay/Public/IOverlayModule.h, строка 15 · prototype

```
IOverlayModule::~IOverlayModule()
```

Явное объявление · строки 15–15

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1509000"></a>

## ULocalizedOverlays::GetAllOverlays

Source/Runtime/Overlay/Public/LocalizedOverlays.h, строка 62 · prototype

```
TArray<FOverlayItem> ULocalizedOverlays::GetAllOverlays() const
```

[Разбор связанной реализации](symbols-1509.md#sym-1508980)

