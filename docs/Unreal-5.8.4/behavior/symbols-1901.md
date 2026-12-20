# Записи 1900001–1901000

[По модулям](README.md) · [Предыдущий том](symbols-1900.md) · [Следующий том](symbols-1902.md)

<a id="sym-1900001"></a>

## SDL_RumbleGamepadTriggers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1565 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RumbleGamepadTriggers(SDL_Gamepad * gamepad,Uint16 left_rumble,Uint16 right_rumble,Uint32 duration_ms)
```

Комментарий исходника

```
Start a rumble effect in the gamepad's triggers.

Each call to this function cancels any previous trigger rumble effect, and
calling it with 0 intensity stops any rumbling.

Note that this is rumbling of the _triggers_ and not the gamepad as a
whole. This is currently only supported on Xbox One gamepads. If you want
the (more common) whole-gamepad rumble, use SDL_RumbleGamepad() instead.

This function requires you to process SDL events or call
SDL_UpdateJoysticks() to update rumble state.

\param gamepad the gamepad to vibrate.
\param left_rumble the intensity of the left trigger rumble motor, from 0
                   to 0xFFFF.
\param right_rumble the intensity of the right trigger rumble motor, from 0
                    to 0xFFFF.
\param duration_ms the duration of the rumble effect, in milliseconds.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_RumbleGamepad
```

<a id="sym-1900002"></a>

## SDL_SetGamepadLED

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1587 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetGamepadLED(SDL_Gamepad * gamepad,Uint8 red,Uint8 green,Uint8 blue)
```

Комментарий исходника

```
Update a gamepad's LED color.

An example of a joystick LED is the light on the back of a PlayStation 4's
DualShock 4 controller.

For gamepads with a single color LED, the maximum of the RGB values will be
used as the LED brightness.

\param gamepad the gamepad to update.
\param red the intensity of the red LED.
\param green the intensity of the green LED.
\param blue the intensity of the blue LED.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900003"></a>

## SDL_SendGamepadEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1602 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SendGamepadEffect(SDL_Gamepad * gamepad,const void * data,int size)
```

Комментарий исходника

```
Send a gamepad specific effect packet.

\param gamepad the gamepad to affect.
\param data the data to send to the gamepad.
\param size the size of the data to send to the gamepad.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900004"></a>

## SDL_CloseGamepad

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1616 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CloseGamepad(SDL_Gamepad * gamepad)
```

Комментарий исходника

```
Close a gamepad previously opened with SDL_OpenGamepad().

\param gamepad a gamepad identifier previously returned by
               SDL_OpenGamepad().

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenGamepad
```

<a id="sym-1900005"></a>

## SDL_GetGamepadAppleSFSymbolsNameForButton

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1632 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadAppleSFSymbolsNameForButton(SDL_Gamepad * gamepad,SDL_GamepadButton button)
```

Комментарий исходника

```
Return the sfSymbolsName for a given button on a gamepad on Apple
platforms.

\param gamepad the gamepad to query.
\param button a button on the gamepad.
\returns the sfSymbolsName or NULL if the name can't be found.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadAppleSFSymbolsNameForAxis
```

<a id="sym-1900006"></a>

## SDL_GetGamepadAppleSFSymbolsNameForAxis

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gamepad.h, строка 1647 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGamepadAppleSFSymbolsNameForAxis(SDL_Gamepad * gamepad,SDL_GamepadAxis axis)
```

Комментарий исходника

```
Return the sfSymbolsName for a given axis on a gamepad on Apple platforms.

\param gamepad the gamepad to query.
\param axis an axis on the gamepad.
\returns the sfSymbolsName or NULL if the name can't be found.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGamepadAppleSFSymbolsNameForButton
```

<a id="sym-1900007"></a>

## SDL_GPUSupportsShaderFormats

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2200 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GPUSupportsShaderFormats(SDL_GPUShaderFormat format_flags,const char * name)
```

Комментарий исходника

```
Checks for GPU runtime support.

\param format_flags a bitflag indicating which shader formats the app is
                    able to provide.
\param name the preferred GPU driver, or NULL to let SDL pick the optimal
            driver.
\returns true if supported, false otherwise.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUDevice
```

<a id="sym-1900008"></a>

## SDL_GPUSupportsProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2214 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GPUSupportsProperties(SDL_PropertiesID props)
```

Комментарий исходника

```
Checks for GPU runtime support.

\param props the properties to use.
\returns true if supported, false otherwise.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUDeviceWithProperties
```

<a id="sym-1900009"></a>

## SDL_CreateGPUDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2243 · prototype

```
SDL_DECLSPEC SDL_GPUDevice * SDLCALL SDL_CreateGPUDevice(SDL_GPUShaderFormat format_flags,bool debug_mode,const char * name)
```

Комментарий исходника

```
Creates a GPU context.

The GPU driver name can be one of the following:

- "vulkan": [Vulkan](CategoryGPU#vulkan)
- "direct3d12": [D3D12](CategoryGPU#d3d12)
- "metal": [Metal](CategoryGPU#metal)
- NULL: let SDL pick the optimal driver

\param format_flags a bitflag indicating which shader formats the app is
                    able to provide.
\param debug_mode enable debug mode properties and validations.
\param name the preferred GPU driver, or NULL to let SDL pick the optimal
            driver.
\returns a GPU context on success or NULL on failure; call SDL_GetError()
         for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUDeviceWithProperties
\sa SDL_GetGPUShaderFormats
\sa SDL_GetGPUDeviceDriver
\sa SDL_DestroyGPUDevice
\sa SDL_GPUSupportsShaderFormats
```

<a id="sym-1900010"></a>

## SDL_CreateGPUDeviceWithProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2360 · prototype

```
SDL_DECLSPEC SDL_GPUDevice * SDLCALL SDL_CreateGPUDeviceWithProperties(SDL_PropertiesID props)
```

Комментарий исходника

```
Creates a GPU context.

These are the supported properties:

- `SDL_PROP_GPU_DEVICE_CREATE_DEBUGMODE_BOOLEAN`: enable debug mode
  properties and validations, defaults to true.
- `SDL_PROP_GPU_DEVICE_CREATE_PREFERLOWPOWER_BOOLEAN`: enable to prefer
  energy efficiency over maximum GPU performance, defaults to false.
- `SDL_PROP_GPU_DEVICE_CREATE_VERBOSE_BOOLEAN`: enable to automatically log
  useful debug information on device creation, defaults to true.
- `SDL_PROP_GPU_DEVICE_CREATE_NAME_STRING`: the name of the GPU driver to
  use, if a specific one is desired.
- `SDL_PROP_GPU_DEVICE_CREATE_FEATURE_CLIP_DISTANCE_BOOLEAN`: Enable Vulkan
  device feature shaderClipDistance. If disabled, clip distances are not
  supported in shader code: gl_ClipDistance[] built-ins of GLSL,
  SV_ClipDistance0/1 semantics of HLSL and [[clip_distance]] attribute of
  Metal. Disabling optional features allows the application to run on some
  older Android devices. Defaults to true.
- `SDL_PROP_GPU_DEVICE_CREATE_FEATURE_DEPTH_CLAMPING_BOOLEAN`: Enable
  Vulkan device feature depthClamp. If disabled, there is no depth clamp
  support and enable_depth_clip in SDL_GPURasterizerState must always be
  set to true. Disabling optional features allows the application to run on
  some older Android devices. Defaults to true.
- `SDL_PROP_GPU_DEVICE_CREATE_FEATURE_INDIRECT_DRAW_FIRST_INSTANCE_BOOLEAN`:
  Enable Vulkan device feature drawIndirectFirstInstance. If disabled, the
  argument first_instance of SDL_GPUIndirectDrawCommand must be set to
  zero. Disabling optional features allows the application to run on some
  older Android devices. Defaults to true.
- `SDL_PROP_GPU_DEVICE_CREATE_FEATURE_ANISOTROPY_BOOLEAN`: Enable Vulkan
  device feature samplerAnisotropy. If disabled, enable_anisotropy of
  SDL_GPUSamplerCreateInfo must be set to false. Disabling optional
  features allows the application to run on some older Android devices.
  Defaults to true.

These are the current shader format properties:

- `SDL_PROP_GPU_DEVICE_CREATE_SHADERS_PRIVATE_BOOLEAN`: The app is able to
  provide shaders for an NDA platform.
- `SDL_PROP_GPU_DEVICE_CREATE_SHADERS_SPIRV_BOOLEAN`: The app is able to
  provide SPIR-V shaders if applicable.
- `SDL_PROP_GPU_DEVICE_CREATE_SHADERS_DXBC_BOOLEAN`: The app is able to
  provide DXBC shaders if applicable
- `SDL_PROP_GPU_DEVICE_CREATE_SHADERS_DXIL_BOOLEAN`: The app is able to
  provide DXIL shaders if applicable.
- `SDL_PROP_GPU_DEVICE_CREATE_SHADERS_MSL_BOOLEAN`: The app is able to
  provide MSL shaders if applicable.
- `SDL_PROP_GPU_DEVICE_CREATE_SHADERS_METALLIB_BOOLEAN`: The app is able to
  provide Metal shader libraries if applicable.

With the D3D12 backend:

- `SDL_PROP_GPU_DEVICE_CREATE_D3D12_SEMANTIC_NAME_STRING`: the prefix to
  use for all vertex semantics, default is "TEXCOORD".
- `SDL_PROP_GPU_DEVICE_CREATE_D3D12_ALLOW_FEWER_RESOURCE_SLOTS_BOOLEAN`: By
  default, Resourcing Binding Tier 2 is required for D3D12 support.
  However, an application can set this property to true to enable Tier 1
  support, if (and only if) the application uses 8 or fewer storage
  resources across all shader stages. As of writing, this property is
  useful for targeting Intel Haswell and Broadwell GPUs; other hardware
  either supports Tier 2 Resource Binding or does not support D3D12 in any
  capacity. Defaults to false.
- `SDL_PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_VERSION_NUMBER`: Certain
  feature checks are only possible on Windows 11 by default. By setting
  this alongside `SDL_PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_PATH_STRING`
  and vendoring D3D12Core.dll from the D3D12 Agility SDK, you can make
  those feature checks possible on older platforms. The version you provide
  must match the one given in the DLL.
- `SDL_PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_PATH_STRING`: Certain
  feature checks are only possible on Windows 11 by default. By setting
  this alongside
  `SDL_PROP_GPU_DEVICE_CREATE_D3D12_AGILITY_SDK_VERSION_NUMBER` and
  vendoring D3D12Core.dll from the D3D12 Agility SDK, you can make those
  feature checks possible on older platforms. The path you provide must be
  relative to the executable path of your app. Be sure not to put the DLL
  in the same directory as the exe; Microsoft strongly advises against
  this!

With the Vulkan backend:

- `SDL_PROP_GPU_DEVICE_CREATE_VULKAN_REQUIRE_HARDWARE_ACCELERATION_BOOLEAN`:
  By default, Vulkan device enumeration includes drivers of all types,
  including software renderers (for example, the Lavapipe Mesa driver).
  This can be useful if your application _requires_ SDL_GPU, but if you can
  provide your own fallback renderer (for example, an OpenGL renderer) this
  property can be set to true. Defaults to false.
- `SDL_PROP_GPU_DEVICE_CREATE_VULKAN_OPTIONS_POINTER`: a pointer to an
  SDL_GPUVulkanOptions structure to be processed during device creation.
  This allows configuring a variety of Vulkan-specific options such as
  increasing the API version and opting into extensions aside from the
  minimal set SDL requires.

With the Metal backend: -
`SDL_PROP_GPU_DEVICE_CREATE_METAL_ALLOW_MACFAMILY1_BOOLEAN`: By default,
macOS support requires what Apple calls "MTLGPUFamilyMac2" hardware or
newer. However, an application can set this property to true to enable
support for "MTLGPUFamilyMac1" hardware, if (and only if) the application
does not write to sRGB textures. (For history's sake: MacFamily1 also does
not support indirect command buffers, MSAA depth resolve, and stencil
resolve/feedback, but these are not exposed features in SDL_GPU.)

\param props the properties to use.
\returns a GPU context on success or NULL on failure; call SDL_GetError()
         for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGPUShaderFormats
\sa SDL_GetGPUDeviceDriver
\sa SDL_DestroyGPUDevice
\sa SDL_GPUSupportsProperties
```

<a id="sym-1900011"></a>

## SDL_DestroyGPUDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2422 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyGPUDevice(SDL_GPUDevice * device)
```

Комментарий исходника

```
Destroys a GPU context previously returned by SDL_CreateGPUDevice.

\param device a GPU Context to destroy.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUDevice
```

<a id="sym-1900012"></a>

## SDL_GetNumGPUDrivers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2433 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumGPUDrivers(void)
```

Комментарий исходника

```
Get the number of GPU drivers compiled into SDL.

\returns the number of built in GPU drivers.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGPUDriver
```

<a id="sym-1900013"></a>

## SDL_GetGPUDriver

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2452 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGPUDriver(int index)
```

Комментарий исходника

```
Get the name of a built in GPU driver.

The GPU drivers are presented in the order in which they are normally
checked during initialization.

The names of drivers are all simple, low-ASCII identifiers, like "vulkan",
"metal" or "direct3d12". These never have Unicode characters, and are not
meant to be proper names.

\param index the index of a GPU driver.
\returns the name of the GPU driver with the given **index**.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumGPUDrivers
```

<a id="sym-1900014"></a>

## SDL_GetGPUDeviceDriver

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2462 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetGPUDeviceDriver(SDL_GPUDevice * device)
```

Комментарий исходника

```
Returns the name of the backend used to create this GPU context.

\param device a GPU context to query.
\returns the name of the device's driver, or NULL on error.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900015"></a>

## SDL_GetGPUShaderFormats

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2473 · prototype

```
SDL_DECLSPEC SDL_GPUShaderFormat SDLCALL SDL_GetGPUShaderFormats(SDL_GPUDevice * device)
```

Комментарий исходника

```
Returns the supported shader formats for this GPU context.

\param device a GPU context to query.
\returns a bitflag indicating which shader formats the driver is able to
         consume.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900016"></a>

## SDL_GetGPUDeviceProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2577 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_GetGPUDeviceProperties(SDL_GPUDevice * device)
```

Комментарий исходника

````
Get the properties associated with a GPU device.

All properties are optional and may differ between GPU backends and SDL
versions.

The following properties are provided by SDL:

`SDL_PROP_GPU_DEVICE_NAME_STRING`: Contains the name of the underlying
device as reported by the system driver. This string has no standardized
format, is highly inconsistent between hardware devices and drivers, and is
able to change at any time. Do not attempt to parse this string as it is
bound to fail at some point in the future when system drivers are updated,
new hardware devices are introduced, or when SDL adds new GPU backends or
modifies existing ones.

Strings that have been found in the wild include:

- GTX 970
- GeForce GTX 970
- NVIDIA GeForce GTX 970
- Microsoft Direct3D12 (NVIDIA GeForce GTX 970)
- NVIDIA Graphics Device
- GeForce GPU
- P106-100
- AMD 15D8:C9
- AMD Custom GPU 0405
- AMD Radeon (TM) Graphics
- ASUS Radeon RX 470 Series
- Intel(R) Arc(tm) A380 Graphics (DG2)
- Virtio-GPU Venus (NVIDIA TITAN V)
- SwiftShader Device (LLVM 16.0.0)
- llvmpipe (LLVM 15.0.4, 256 bits)
- Microsoft Basic Render Driver
- unknown device

The above list shows that the same device can have different formats, the
vendor name may or may not appear in the string, the included vendor name
may not be the vendor of the chipset on the device, some manufacturers
include pseudo-legal marks while others don't, some devices may not use a
marketing name in the string, the device string may be wrapped by the name
of a translation interface, the device may be emulated in software, or the
string may contain generic text that does not identify the device at all.

`SDL_PROP_GPU_DEVICE_DRIVER_NAME_STRING`: Contains the self-reported name
of the underlying system driver.

Strings that have been found in the wild include:

- Intel Corporation
- Intel open-source Mesa driver
- Qualcomm Technologies Inc. Adreno Vulkan Driver
- MoltenVK
- Mali-G715
- venus

`SDL_PROP_GPU_DEVICE_DRIVER_VERSION_STRING`: Contains the self-reported
version of the underlying system driver. This is a relatively short version
string in an unspecified format. If SDL_PROP_GPU_DEVICE_DRIVER_INFO_STRING
is available then that property should be preferred over this one as it may
contain additional information that is useful for identifying the exact
driver version used.

Strings that have been found in the wild include:

- 53.0.0
- 0.405.2463
- 32.0.15.6614

`SDL_PROP_GPU_DEVICE_DRIVER_INFO_STRING`: Contains the detailed version
information of the underlying system driver as reported by the driver. This
is an arbitrary string with no standardized format and it may contain
newlines. This property should be preferred over
SDL_PROP_GPU_DEVICE_DRIVER_VERSION_STRING if it is available as it usually
contains the same information but in a format that is easier to read.

Strings that have been found in the wild include:

- 101.6559
- 1.2.11
- Mesa 21.2.2 (LLVM 12.0.1)
- Mesa 22.2.0-devel (git-f226222 2022-04-14 impish-oibaf-ppa)
- v1.r53p0-00eac0.824c4f31403fb1fbf8ee1042422c2129

This string has also been observed to be a multiline string (which has a
trailing newline):

```
Driver Build: 85da404, I46ff5fc46f, 1606794520
Date: 11/30/20
Compiler Version: EV031.31.04.01
Driver Branch: promo490_3_Google
```

\param device a GPU context to query.
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.4.0.
````

<a id="sym-1900017"></a>

## SDL_CreateGPUComputePipeline

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2632 · prototype

```
SDL_DECLSPEC SDL_GPUComputePipeline * SDLCALL SDL_CreateGPUComputePipeline(SDL_GPUDevice * device,const SDL_GPUComputePipelineCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a pipeline object to be used in a compute workflow.

Shader resource bindings must be authored to follow a particular order
depending on the shader format.

For SPIR-V shaders, use the following resource sets:

- 0: Sampled textures, followed by read-only storage textures, followed by
  read-only storage buffers
- 1: Read-write storage textures, followed by read-write storage buffers
- 2: Uniform buffers

For DXBC and DXIL shaders, use the following register order:

- (t[n], space0): Sampled textures, followed by read-only storage textures,
  followed by read-only storage buffers
- (u[n], space1): Read-write storage textures, followed by read-write
  storage buffers
- (b[n], space2): Uniform buffers

For MSL/metallib, use the following order:

- [[buffer]]: Uniform buffers, followed by read-only storage buffers,
  followed by read-write storage buffers
- [[texture]]: Sampled textures, followed by read-only storage textures,
  followed by read-write storage textures

There are optional properties that can be provided through `props`. These
are the supported properties:

- `SDL_PROP_GPU_COMPUTEPIPELINE_CREATE_NAME_STRING`: a name that can be
  displayed in debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the compute pipeline to
                  create.
\returns a compute pipeline object on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_BindGPUComputePipeline
\sa SDL_ReleaseGPUComputePipeline
```

<a id="sym-1900018"></a>

## SDL_CreateGPUGraphicsPipeline

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2659 · prototype

```
SDL_DECLSPEC SDL_GPUGraphicsPipeline * SDLCALL SDL_CreateGPUGraphicsPipeline(SDL_GPUDevice * device,const SDL_GPUGraphicsPipelineCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a pipeline object to be used in a graphics workflow.

There are optional properties that can be provided through `props`. These
are the supported properties:

- `SDL_PROP_GPU_GRAPHICSPIPELINE_CREATE_NAME_STRING`: a name that can be
  displayed in debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the graphics pipeline to
                  create.
\returns a graphics pipeline object on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
\sa SDL_BindGPUGraphicsPipeline
\sa SDL_ReleaseGPUGraphicsPipeline
```

<a id="sym-1900019"></a>

## SDL_CreateGPUSampler

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2686 · prototype

```
SDL_DECLSPEC SDL_GPUSampler * SDLCALL SDL_CreateGPUSampler(SDL_GPUDevice * device,const SDL_GPUSamplerCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a sampler object to be used when binding textures in a graphics
workflow.

There are optional properties that can be provided through `props`. These
are the supported properties:

- `SDL_PROP_GPU_SAMPLER_CREATE_NAME_STRING`: a name that can be displayed
  in debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the sampler to create.
\returns a sampler object on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_BindGPUVertexSamplers
\sa SDL_BindGPUFragmentSamplers
\sa SDL_ReleaseGPUSampler
```

<a id="sym-1900020"></a>

## SDL_CreateGPUShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2765 · prototype

```
SDL_DECLSPEC SDL_GPUShader * SDLCALL SDL_CreateGPUShader(SDL_GPUDevice * device,const SDL_GPUShaderCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a shader to be used when creating a graphics pipeline.

Shader resource bindings must be authored to follow a particular order
depending on the shader format.

For SPIR-V shaders, use the following resource sets:

For vertex shaders:

- 0: Sampled textures, followed by storage textures, followed by storage
  buffers
- 1: Uniform buffers

For fragment shaders:

- 2: Sampled textures, followed by storage textures, followed by storage
  buffers
- 3: Uniform buffers

For DXBC and DXIL shaders, use the following register order:

For vertex shaders:

- (t[n], space0): Sampled textures, followed by storage textures, followed
  by storage buffers
- (s[n], space0): Samplers with indices corresponding to the sampled
  textures
- (b[n], space1): Uniform buffers

For pixel shaders:

- (t[n], space2): Sampled textures, followed by storage textures, followed
  by storage buffers
- (s[n], space2): Samplers with indices corresponding to the sampled
  textures
- (b[n], space3): Uniform buffers

For MSL/metallib, use the following order:

- [[texture]]: Sampled textures, followed by storage textures
- [[sampler]]: Samplers with indices corresponding to the sampled textures
- [[buffer]]: Uniform buffers, followed by storage buffers. Vertex buffer 0
  is bound at [[buffer(14)]], vertex buffer 1 at [[buffer(15)]], and so on.
  Rather than manually authoring vertex buffer indices, use the
  [[stage_in]] attribute which will automatically use the vertex input
  information from the SDL_GPUGraphicsPipeline.

Shader semantics other than system-value semantics do not matter in D3D12
and for ease of use the SDL implementation assumes that non system-value
semantics will all be TEXCOORD. If you are using HLSL as the shader source
language, your vertex semantics should start at TEXCOORD0 and increment
like so: TEXCOORD1, TEXCOORD2, etc. If you wish to change the semantic
prefix to something other than TEXCOORD you can use
SDL_PROP_GPU_DEVICE_CREATE_D3D12_SEMANTIC_NAME_STRING with
SDL_CreateGPUDeviceWithProperties().

There are optional properties that can be provided through `props`. These
are the supported properties:

- `SDL_PROP_GPU_SHADER_CREATE_NAME_STRING`: a name that can be displayed in
  debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the shader to create.
\returns a shader object on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUGraphicsPipeline
\sa SDL_ReleaseGPUShader
```

<a id="sym-1900021"></a>

## SDL_CreateGPUTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2829 · prototype

```
SDL_DECLSPEC SDL_GPUTexture * SDLCALL SDL_CreateGPUTexture(SDL_GPUDevice * device,const SDL_GPUTextureCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a texture object to be used in graphics or compute workflows.

The contents of this texture are undefined until data is written to the
texture, either via SDL_UploadToGPUTexture or by performing a render or
compute pass with this texture as a target.

Note that certain combinations of usage flags are invalid. For example, a
texture cannot have both the SAMPLER and GRAPHICS_STORAGE_READ flags.

If you request a sample count higher than the hardware supports, the
implementation will automatically fall back to the highest available sample
count.

There are optional properties that can be provided through
SDL_GPUTextureCreateInfo's `props`. These are the supported properties:

- `SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_R_FLOAT`: (Direct3D 12 only) if
  the texture usage is SDL_GPU_TEXTUREUSAGE_COLOR_TARGET, clear the texture
  to a color with this red intensity. Defaults to zero.
- `SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_G_FLOAT`: (Direct3D 12 only) if
  the texture usage is SDL_GPU_TEXTUREUSAGE_COLOR_TARGET, clear the texture
  to a color with this green intensity. Defaults to zero.
- `SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_B_FLOAT`: (Direct3D 12 only) if
  the texture usage is SDL_GPU_TEXTUREUSAGE_COLOR_TARGET, clear the texture
  to a color with this blue intensity. Defaults to zero.
- `SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_A_FLOAT`: (Direct3D 12 only) if
  the texture usage is SDL_GPU_TEXTUREUSAGE_COLOR_TARGET, clear the texture
  to a color with this alpha intensity. Defaults to zero.
- `SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_DEPTH_FLOAT`: (Direct3D 12 only)
  if the texture usage is SDL_GPU_TEXTUREUSAGE_DEPTH_STENCIL_TARGET, clear
  the texture to a depth of this value. Defaults to zero.
- `SDL_PROP_GPU_TEXTURE_CREATE_D3D12_CLEAR_STENCIL_NUMBER`: (Direct3D 12
  only) if the texture usage is SDL_GPU_TEXTUREUSAGE_DEPTH_STENCIL_TARGET,
  clear the texture to a stencil of this Uint8 value. Defaults to zero.
- `SDL_PROP_GPU_TEXTURE_CREATE_NAME_STRING`: a name that can be displayed
  in debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the texture to create.
\returns a texture object on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_UploadToGPUTexture
\sa SDL_DownloadFromGPUTexture
\sa SDL_BeginGPURenderPass
\sa SDL_BeginGPUComputePass
\sa SDL_BindGPUVertexSamplers
\sa SDL_BindGPUVertexStorageTextures
\sa SDL_BindGPUFragmentSamplers
\sa SDL_BindGPUFragmentStorageTextures
\sa SDL_BindGPUComputeStorageTextures
\sa SDL_BlitGPUTexture
\sa SDL_ReleaseGPUTexture
\sa SDL_GPUTextureSupportsFormat
```

<a id="sym-1900022"></a>

## SDL_CreateGPUBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2885 · prototype

```
SDL_DECLSPEC SDL_GPUBuffer * SDLCALL SDL_CreateGPUBuffer(SDL_GPUDevice * device,const SDL_GPUBufferCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a buffer object to be used in graphics or compute workflows.

The contents of this buffer are undefined until data is written to the
buffer.

Note that certain combinations of usage flags are invalid. For example, a
buffer cannot have both the VERTEX and INDEX flags.

If you use a STORAGE flag, the data in the buffer must respect std140
layout conventions. In practical terms this means you must ensure that vec3
and vec4 fields are 16-byte aligned.

For better understanding of underlying concepts and memory management with
SDL GPU API, you may refer
[this blog post](https://moonside.games/posts/sdl-gpu-concepts-cycling/)
.

There are optional properties that can be provided through `props`. These
are the supported properties:

- `SDL_PROP_GPU_BUFFER_CREATE_NAME_STRING`: a name that can be displayed in
  debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the buffer to create.
\returns a buffer object on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_UploadToGPUBuffer
\sa SDL_DownloadFromGPUBuffer
\sa SDL_CopyGPUBufferToBuffer
\sa SDL_BindGPUVertexBuffers
\sa SDL_BindGPUIndexBuffer
\sa SDL_BindGPUVertexStorageBuffers
\sa SDL_BindGPUFragmentStorageBuffers
\sa SDL_DrawGPUPrimitivesIndirect
\sa SDL_DrawGPUIndexedPrimitivesIndirect
\sa SDL_BindGPUComputeStorageBuffers
\sa SDL_DispatchGPUComputeIndirect
\sa SDL_ReleaseGPUBuffer
```

<a id="sym-1900023"></a>

## SDL_CreateGPUTransferBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2918 · prototype

```
SDL_DECLSPEC SDL_GPUTransferBuffer * SDLCALL SDL_CreateGPUTransferBuffer(SDL_GPUDevice * device,const SDL_GPUTransferBufferCreateInfo * createinfo)
```

Комментарий исходника

```
Creates a transfer buffer to be used when uploading to or downloading from
graphics resources.

Download buffers can be particularly expensive to create, so it is good
practice to reuse them if data will be downloaded regularly.

There are optional properties that can be provided through `props`. These
are the supported properties:

- `SDL_PROP_GPU_TRANSFERBUFFER_CREATE_NAME_STRING`: a name that can be
  displayed in debugging tools.

\param device a GPU Context.
\param createinfo a struct describing the state of the transfer buffer to
                  create.
\returns a transfer buffer on success, or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_UploadToGPUBuffer
\sa SDL_DownloadFromGPUBuffer
\sa SDL_UploadToGPUTexture
\sa SDL_DownloadFromGPUTexture
\sa SDL_ReleaseGPUTransferBuffer
```

<a id="sym-1900024"></a>

## SDL_SetGPUBufferName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2943 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGPUBufferName(SDL_GPUDevice * device,SDL_GPUBuffer * buffer,const char * text)
```

Комментарий исходника

```
Sets an arbitrary string constant to label a buffer.

You should use SDL_PROP_GPU_BUFFER_CREATE_NAME_STRING with
SDL_CreateGPUBuffer instead of this function to avoid thread safety issues.

\param device a GPU Context.
\param buffer a buffer to attach the name to.
\param text a UTF-8 string constant to mark as the name of the buffer.

\threadsafety This function is not thread safe, you must make sure the
              buffer is not simultaneously used by any other thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUBuffer
```

<a id="sym-1900025"></a>

## SDL_SetGPUTextureName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2966 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGPUTextureName(SDL_GPUDevice * device,SDL_GPUTexture * texture,const char * text)
```

Комментарий исходника

```
Sets an arbitrary string constant to label a texture.

You should use SDL_PROP_GPU_TEXTURE_CREATE_NAME_STRING with
SDL_CreateGPUTexture instead of this function to avoid thread safety
issues.

\param device a GPU Context.
\param texture a texture to attach the name to.
\param text a UTF-8 string constant to mark as the name of the texture.

\threadsafety This function is not thread safe, you must make sure the
              texture is not simultaneously used by any other thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUTexture
```

<a id="sym-1900026"></a>

## SDL_InsertGPUDebugLabel

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 2987 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_InsertGPUDebugLabel(SDL_GPUCommandBuffer * command_buffer,const char * text)
```

Комментарий исходника

```
Inserts an arbitrary string label into the command buffer callstream.

Useful for debugging.

On Direct3D 12, using SDL_InsertGPUDebugLabel requires
WinPixEventRuntime.dll to be in your PATH or in the same directory as your
executable. See
[here](https://devblogs.microsoft.com/pix/winpixeventruntime/)
for instructions on how to obtain it.

\param command_buffer a command buffer.
\param text a UTF-8 string constant to insert as the label.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900027"></a>

## SDL_PushGPUDebugGroup

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3017 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_PushGPUDebugGroup(SDL_GPUCommandBuffer * command_buffer,const char * name)
```

Комментарий исходника

```
Begins a debug group with an arbitrary name.

Used for denoting groups of calls when viewing the command buffer
callstream in a graphics debugging tool.

Each call to SDL_PushGPUDebugGroup must have a corresponding call to
SDL_PopGPUDebugGroup.

On Direct3D 12, using SDL_PushGPUDebugGroup requires WinPixEventRuntime.dll
to be in your PATH or in the same directory as your executable. See
[here](https://devblogs.microsoft.com/pix/winpixeventruntime/)
for instructions on how to obtain it.

On some backends (e.g. Metal), pushing a debug group during a
render/blit/compute pass will create a group that is scoped to the native
pass rather than the command buffer. For best results, if you push a debug
group during a pass, always pop it in the same pass.

\param command_buffer a command buffer.
\param name a UTF-8 string constant that names the group.

\since This function is available since SDL 3.2.0.

\sa SDL_PopGPUDebugGroup
```

<a id="sym-1900028"></a>

## SDL_PopGPUDebugGroup

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3035 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_PopGPUDebugGroup(SDL_GPUCommandBuffer * command_buffer)
```

Комментарий исходника

```
Ends the most-recently pushed debug group.

On Direct3D 12, using SDL_PopGPUDebugGroup requires WinPixEventRuntime.dll
to be in your PATH or in the same directory as your executable. See
[here](https://devblogs.microsoft.com/pix/winpixeventruntime/)
for instructions on how to obtain it.

\param command_buffer a command buffer.

\since This function is available since SDL 3.2.0.

\sa SDL_PushGPUDebugGroup
```

<a id="sym-1900029"></a>

## SDL_ReleaseGPUTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3050 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUTexture(SDL_GPUDevice * device,SDL_GPUTexture * texture)
```

Комментарий исходника

```
Frees the given texture as soon as it is safe to do so.

You must not reference the texture after calling this function.

\param device a GPU context.
\param texture a texture to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900030"></a>

## SDL_ReleaseGPUSampler

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3064 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUSampler(SDL_GPUDevice * device,SDL_GPUSampler * sampler)
```

Комментарий исходника

```
Frees the given sampler as soon as it is safe to do so.

You must not reference the sampler after calling this function.

\param device a GPU context.
\param sampler a sampler to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900031"></a>

## SDL_ReleaseGPUBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3078 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUBuffer(SDL_GPUDevice * device,SDL_GPUBuffer * buffer)
```

Комментарий исходника

```
Frees the given buffer as soon as it is safe to do so.

You must not reference the buffer after calling this function.

\param device a GPU context.
\param buffer a buffer to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900032"></a>

## SDL_ReleaseGPUTransferBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3092 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUTransferBuffer(SDL_GPUDevice * device,SDL_GPUTransferBuffer * transfer_buffer)
```

Комментарий исходника

```
Frees the given transfer buffer as soon as it is safe to do so.

You must not reference the transfer buffer after calling this function.

\param device a GPU context.
\param transfer_buffer a transfer buffer to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900033"></a>

## SDL_ReleaseGPUComputePipeline

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3106 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUComputePipeline(SDL_GPUDevice * device,SDL_GPUComputePipeline * compute_pipeline)
```

Комментарий исходника

```
Frees the given compute pipeline as soon as it is safe to do so.

You must not reference the compute pipeline after calling this function.

\param device a GPU context.
\param compute_pipeline a compute pipeline to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900034"></a>

## SDL_ReleaseGPUShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3120 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUShader(SDL_GPUDevice * device,SDL_GPUShader * shader)
```

Комментарий исходника

```
Frees the given shader as soon as it is safe to do so.

You must not reference the shader after calling this function.

\param device a GPU context.
\param shader a shader to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900035"></a>

## SDL_ReleaseGPUGraphicsPipeline

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3134 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUGraphicsPipeline(SDL_GPUDevice * device,SDL_GPUGraphicsPipeline * graphics_pipeline)
```

Комментарий исходника

```
Frees the given graphics pipeline as soon as it is safe to do so.

You must not reference the graphics pipeline after calling this function.

\param device a GPU context.
\param graphics_pipeline a graphics pipeline to be destroyed.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900036"></a>

## SDL_AcquireGPUCommandBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3162 · prototype

```
SDL_DECLSPEC SDL_GPUCommandBuffer * SDLCALL SDL_AcquireGPUCommandBuffer(SDL_GPUDevice * device)
```

Комментарий исходника

```
Acquire a command buffer.

This command buffer is managed by the implementation and should not be
freed by the user. The command buffer may only be used on the thread it was
acquired on. The command buffer should be submitted on the thread it was
acquired on.

It is valid to acquire multiple command buffers on the same thread at once.
In fact a common design pattern is to acquire two command buffers per frame
where one is dedicated to render and compute passes and the other is
dedicated to copy passes and other preparatory work such as generating
mipmaps. Interleaving commands between the two command buffers reduces the
total amount of passes overall which improves rendering performance.

\param device a GPU context.
\returns a command buffer, or NULL on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_SubmitGPUCommandBuffer
\sa SDL_SubmitGPUCommandBufferAndAcquireFence
```

<a id="sym-1900037"></a>

## SDL_PushGPUVertexUniformData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3186 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_PushGPUVertexUniformData(SDL_GPUCommandBuffer * command_buffer,Uint32 slot_index,const void * data,Uint32 length)
```

Комментарий исходника

```
Pushes data to a vertex uniform slot on the command buffer.

Subsequent draw calls in this command buffer will use this uniform data.

The data being pushed must respect std140 layout conventions. In practical
terms this means you must ensure that vec3 and vec4 fields are 16-byte
aligned.

For detailed information about accessing uniform data from a shader, please
refer to SDL_CreateGPUShader.

\param command_buffer a command buffer.
\param slot_index the vertex uniform slot to push data to.
\param data client data to write.
\param length the length of the data to write.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900038"></a>

## SDL_PushGPUFragmentUniformData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3208 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_PushGPUFragmentUniformData(SDL_GPUCommandBuffer * command_buffer,Uint32 slot_index,const void * data,Uint32 length)
```

Комментарий исходника

```
Pushes data to a fragment uniform slot on the command buffer.

Subsequent draw calls in this command buffer will use this uniform data.

The data being pushed must respect std140 layout conventions. In practical
terms this means you must ensure that vec3 and vec4 fields are 16-byte
aligned.

\param command_buffer a command buffer.
\param slot_index the fragment uniform slot to push data to.
\param data client data to write.
\param length the length of the data to write.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900039"></a>

## SDL_PushGPUComputeUniformData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3230 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_PushGPUComputeUniformData(SDL_GPUCommandBuffer * command_buffer,Uint32 slot_index,const void * data,Uint32 length)
```

Комментарий исходника

```
Pushes data to a uniform slot on the command buffer.

Subsequent draw calls in this command buffer will use this uniform data.

The data being pushed must respect std140 layout conventions. In practical
terms this means you must ensure that vec3 and vec4 fields are 16-byte
aligned.

\param command_buffer a command buffer.
\param slot_index the uniform slot to push data to.
\param data client data to write.
\param length the length of the data to write.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900040"></a>

## SDL_BeginGPURenderPass

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3271 · prototype

```
SDL_DECLSPEC SDL_GPURenderPass * SDLCALL SDL_BeginGPURenderPass(SDL_GPUCommandBuffer * command_buffer,const SDL_GPUColorTargetInfo * color_target_infos,Uint32 num_color_targets,const SDL_GPUDepthStencilTargetInfo * depth_stencil_target_info)
```

Комментарий исходника

```
Begins a render pass on a command buffer.

A render pass consists of a set of texture subresources (or depth slices in
the 3D texture case) which will be rendered to during the render pass,
along with corresponding clear values and load/store operations. All
operations related to graphics pipelines must take place inside of a render
pass. A default viewport and scissor state are automatically set when this
is called. You cannot begin another render pass, or begin a compute pass or
copy pass until you have ended the render pass.

Using SDL_GPU_LOADOP_LOAD before any contents have been written to the
texture subresource will result in undefined behavior. SDL_GPU_LOADOP_CLEAR
will set the contents of the texture subresource to a single value before
any rendering is performed. It's fine to do an empty render pass using
SDL_GPU_STOREOP_STORE to clear a texture, but in general it's better to
think of clearing not as an independent operation but as something that's
done as the beginning of a render pass.

\param command_buffer a command buffer.
\param color_target_infos an array of texture subresources with
                          corresponding clear values and load/store ops.
\param num_color_targets the number of color targets in the
                         color_target_infos array.
\param depth_stencil_target_info a texture subresource with corresponding
                                 clear value and load/store ops, may be
                                 NULL.
\returns a render pass handle.

\since This function is available since SDL 3.2.0.

\sa SDL_EndGPURenderPass
```

<a id="sym-1900041"></a>

## SDL_BindGPUGraphicsPipeline

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3287 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUGraphicsPipeline(SDL_GPURenderPass * render_pass,SDL_GPUGraphicsPipeline * graphics_pipeline)
```

Комментарий исходника

```
Binds a graphics pipeline on a render pass to be used in rendering.

A graphics pipeline must be bound before making any draw calls.

\param render_pass a render pass handle.
\param graphics_pipeline the graphics pipeline to bind.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900042"></a>

## SDL_SetGPUViewport

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3299 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGPUViewport(SDL_GPURenderPass * render_pass,const SDL_GPUViewport * viewport)
```

Комментарий исходника

```
Sets the current viewport state on a command buffer.

\param render_pass a render pass handle.
\param viewport the viewport to set.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900043"></a>

## SDL_SetGPUScissor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3311 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGPUScissor(SDL_GPURenderPass * render_pass,const SDL_Rect * scissor)
```

Комментарий исходника

```
Sets the current scissor state on a command buffer.

\param render_pass a render pass handle.
\param scissor the scissor area to set.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900044"></a>

## SDL_SetGPUBlendConstants

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3326 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGPUBlendConstants(SDL_GPURenderPass * render_pass,SDL_FColor blend_constants)
```

Комментарий исходника

```
Sets the current blend constants on a command buffer.

\param render_pass a render pass handle.
\param blend_constants the blend constant color.

\since This function is available since SDL 3.2.0.

\sa SDL_GPU_BLENDFACTOR_CONSTANT_COLOR
\sa SDL_GPU_BLENDFACTOR_ONE_MINUS_CONSTANT_COLOR
```

<a id="sym-1900045"></a>

## SDL_SetGPUStencilReference

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3338 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetGPUStencilReference(SDL_GPURenderPass * render_pass,Uint8 reference)
```

Комментарий исходника

```
Sets the current stencil reference value on a command buffer.

\param render_pass a render pass handle.
\param reference the stencil reference value to set.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900046"></a>

## SDL_BindGPUVertexBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3354 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUVertexBuffers(SDL_GPURenderPass * render_pass,Uint32 first_slot,const SDL_GPUBufferBinding * bindings,Uint32 num_bindings)
```

Комментарий исходника

```
Binds vertex buffers on a command buffer for use with subsequent draw
calls.

\param render_pass a render pass handle.
\param first_slot the vertex buffer slot to begin binding from.
\param bindings an array of SDL_GPUBufferBinding structs containing vertex
                buffers and offset values.
\param num_bindings the number of bindings in the bindings array.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900047"></a>

## SDL_BindGPUIndexBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3371 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUIndexBuffer(SDL_GPURenderPass * render_pass,const SDL_GPUBufferBinding * binding,SDL_GPUIndexElementSize index_element_size)
```

Комментарий исходника

```
Binds an index buffer on a command buffer for use with subsequent draw
calls.

\param render_pass a render pass handle.
\param binding a pointer to a struct containing an index buffer and offset.
\param index_element_size whether the index values in the buffer are 16- or
                          32-bit.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900048"></a>

## SDL_BindGPUVertexSamplers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3395 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUVertexSamplers(SDL_GPURenderPass * render_pass,Uint32 first_slot,const SDL_GPUTextureSamplerBinding * texture_sampler_bindings,Uint32 num_bindings)
```

Комментарий исходника

```
Binds texture-sampler pairs for use on the vertex shader.

The textures must have been created with SDL_GPU_TEXTUREUSAGE_SAMPLER.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUShader().

\param render_pass a render pass handle.
\param first_slot the vertex sampler slot to begin binding from.
\param texture_sampler_bindings an array of texture-sampler binding
                                structs.
\param num_bindings the number of texture-sampler pairs to bind from the
                    array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
```

<a id="sym-1900049"></a>

## SDL_BindGPUVertexStorageTextures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3419 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUVertexStorageTextures(SDL_GPURenderPass * render_pass,Uint32 first_slot,SDL_GPUTexture * const * storage_textures,Uint32 num_bindings)
```

Комментарий исходника

```
Binds storage textures for use on the vertex shader.

These textures must have been created with
SDL_GPU_TEXTUREUSAGE_GRAPHICS_STORAGE_READ.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUShader().

\param render_pass a render pass handle.
\param first_slot the vertex storage texture slot to begin binding from.
\param storage_textures an array of storage textures.
\param num_bindings the number of storage texture to bind from the array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
```

<a id="sym-1900050"></a>

## SDL_BindGPUVertexStorageBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3443 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUVertexStorageBuffers(SDL_GPURenderPass * render_pass,Uint32 first_slot,SDL_GPUBuffer * const * storage_buffers,Uint32 num_bindings)
```

Комментарий исходника

```
Binds storage buffers for use on the vertex shader.

These buffers must have been created with
SDL_GPU_BUFFERUSAGE_GRAPHICS_STORAGE_READ.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUShader().

\param render_pass a render pass handle.
\param first_slot the vertex storage buffer slot to begin binding from.
\param storage_buffers an array of buffers.
\param num_bindings the number of buffers to bind from the array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
```

<a id="sym-1900051"></a>

## SDL_BindGPUFragmentSamplers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3468 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUFragmentSamplers(SDL_GPURenderPass * render_pass,Uint32 first_slot,const SDL_GPUTextureSamplerBinding * texture_sampler_bindings,Uint32 num_bindings)
```

Комментарий исходника

```
Binds texture-sampler pairs for use on the fragment shader.

The textures must have been created with SDL_GPU_TEXTUREUSAGE_SAMPLER.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUShader().

\param render_pass a render pass handle.
\param first_slot the fragment sampler slot to begin binding from.
\param texture_sampler_bindings an array of texture-sampler binding
                                structs.
\param num_bindings the number of texture-sampler pairs to bind from the
                    array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
```

<a id="sym-1900052"></a>

## SDL_BindGPUFragmentStorageTextures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3492 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUFragmentStorageTextures(SDL_GPURenderPass * render_pass,Uint32 first_slot,SDL_GPUTexture * const * storage_textures,Uint32 num_bindings)
```

Комментарий исходника

```
Binds storage textures for use on the fragment shader.

These textures must have been created with
SDL_GPU_TEXTUREUSAGE_GRAPHICS_STORAGE_READ.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUShader().

\param render_pass a render pass handle.
\param first_slot the fragment storage texture slot to begin binding from.
\param storage_textures an array of storage textures.
\param num_bindings the number of storage textures to bind from the array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
```

<a id="sym-1900053"></a>

## SDL_BindGPUFragmentStorageBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3516 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUFragmentStorageBuffers(SDL_GPURenderPass * render_pass,Uint32 first_slot,SDL_GPUBuffer * const * storage_buffers,Uint32 num_bindings)
```

Комментарий исходника

```
Binds storage buffers for use on the fragment shader.

These buffers must have been created with
SDL_GPU_BUFFERUSAGE_GRAPHICS_STORAGE_READ.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUShader().

\param render_pass a render pass handle.
\param first_slot the fragment storage buffer slot to begin binding from.
\param storage_buffers an array of storage buffers.
\param num_bindings the number of storage buffers to bind from the array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUShader
```

<a id="sym-1900054"></a>

## SDL_DrawGPUIndexedPrimitives

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3547 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DrawGPUIndexedPrimitives(SDL_GPURenderPass * render_pass,Uint32 num_indices,Uint32 num_instances,Uint32 first_index,Sint32 vertex_offset,Uint32 first_instance)
```

Комментарий исходника

```
Draws data using bound graphics state with an index buffer and instancing
enabled.

You must not call this function before binding a graphics pipeline.

Note that the `first_vertex` and `first_instance` parameters are NOT
compatible with built-in vertex/instance ID variables in shaders (for
example, SV_VertexID); GPU APIs and shader languages do not define these
built-in variables consistently, so if your shader depends on them, the
only way to keep behavior consistent and portable is to always pass 0 for
the correlating parameter in the draw calls.

\param render_pass a render pass handle.
\param num_indices the number of indices to draw per instance.
\param num_instances the number of instances to draw.
\param first_index the starting index within the index buffer.
\param vertex_offset value added to vertex index before indexing into the
                     vertex buffer.
\param first_instance the ID of the first instance to draw.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900055"></a>

## SDL_DrawGPUPrimitives

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3575 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DrawGPUPrimitives(SDL_GPURenderPass * render_pass,Uint32 num_vertices,Uint32 num_instances,Uint32 first_vertex,Uint32 first_instance)
```

Комментарий исходника

```
Draws data using bound graphics state.

You must not call this function before binding a graphics pipeline.

Note that the `first_vertex` and `first_instance` parameters are NOT
compatible with built-in vertex/instance ID variables in shaders (for
example, SV_VertexID); GPU APIs and shader languages do not define these
built-in variables consistently, so if your shader depends on them, the
only way to keep behavior consistent and portable is to always pass 0 for
the correlating parameter in the draw calls.

\param render_pass a render pass handle.
\param num_vertices the number of vertices to draw.
\param num_instances the number of instances that will be drawn.
\param first_vertex the index of the first vertex to draw.
\param first_instance the ID of the first instance to draw.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900056"></a>

## SDL_DrawGPUPrimitivesIndirect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3598 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DrawGPUPrimitivesIndirect(SDL_GPURenderPass * render_pass,SDL_GPUBuffer * buffer,Uint32 offset,Uint32 draw_count)
```

Комментарий исходника

```
Draws data using bound graphics state and with draw parameters set from a
buffer.

The buffer must consist of tightly-packed draw parameter sets that each
match the layout of SDL_GPUIndirectDrawCommand. You must not call this
function before binding a graphics pipeline.

\param render_pass a render pass handle.
\param buffer a buffer containing draw parameters.
\param offset the offset to start reading from the draw buffer.
\param draw_count the number of draw parameter sets that should be read
                  from the draw buffer.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900057"></a>

## SDL_DrawGPUIndexedPrimitivesIndirect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3620 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DrawGPUIndexedPrimitivesIndirect(SDL_GPURenderPass * render_pass,SDL_GPUBuffer * buffer,Uint32 offset,Uint32 draw_count)
```

Комментарий исходника

```
Draws data using bound graphics state with an index buffer enabled and with
draw parameters set from a buffer.

The buffer must consist of tightly-packed draw parameter sets that each
match the layout of SDL_GPUIndexedIndirectDrawCommand. You must not call
this function before binding a graphics pipeline.

\param render_pass a render pass handle.
\param buffer a buffer containing draw parameters.
\param offset the offset to start reading from the draw buffer.
\param draw_count the number of draw parameter sets that should be read
                  from the draw buffer.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900058"></a>

## SDL_EndGPURenderPass

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3636 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_EndGPURenderPass(SDL_GPURenderPass * render_pass)
```

Комментарий исходника

```
Ends the given render pass.

All bound graphics state on the render pass command buffer is unset. The
render pass handle is now invalid.

\param render_pass a render pass handle.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900059"></a>

## SDL_BeginGPUComputePass

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3678 · prototype

```
SDL_DECLSPEC SDL_GPUComputePass * SDLCALL SDL_BeginGPUComputePass(SDL_GPUCommandBuffer * command_buffer,const SDL_GPUStorageTextureReadWriteBinding * storage_texture_bindings,Uint32 num_storage_texture_bindings,const SDL_GPUStorageBufferReadWriteBinding * storage_buffer_bindings,Uint32 num_storage_buffer_bindings)
```

Комментарий исходника

```
Begins a compute pass on a command buffer.

A compute pass is defined by a set of texture subresources and buffers that
may be written to by compute pipelines. These textures and buffers must
have been created with the COMPUTE_STORAGE_WRITE bit or the
COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE bit. If you do not create a texture
with COMPUTE_STORAGE_SIMULTANEOUS_READ_WRITE, you must not read from the
texture in the compute pass. All operations related to compute pipelines
must take place inside of a compute pass. You must not begin another
compute pass, or a render pass or copy pass before ending the compute pass.

A VERY IMPORTANT NOTE - Reads and writes in compute passes are NOT
implicitly synchronized. This means you may cause data races by both
reading and writing a resource region in a compute pass, or by writing
multiple times to a resource region. If your compute work depends on
reading the completed output from a previous dispatch, you MUST end the
current compute pass and begin a new one before you can safely access the
data. Otherwise you will receive unexpected results. Reading and writing a
texture in the same compute pass is only supported by specific texture
formats. Make sure you check the format support!

\param command_buffer a command buffer.
\param storage_texture_bindings an array of writeable storage texture
                                binding structs.
\param num_storage_texture_bindings the number of storage textures to bind
                                    from the array.
\param storage_buffer_bindings an array of writeable storage buffer binding
                               structs.
\param num_storage_buffer_bindings the number of storage buffers to bind
                                   from the array.
\returns a compute pass handle.

\since This function is available since SDL 3.2.0.

\sa SDL_EndGPUComputePass
```

<a id="sym-1900060"></a>

## SDL_BindGPUComputePipeline

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3693 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUComputePipeline(SDL_GPUComputePass * compute_pass,SDL_GPUComputePipeline * compute_pipeline)
```

Комментарий исходника

```
Binds a compute pipeline on a command buffer for use in compute dispatch.

\param compute_pass a compute pass handle.
\param compute_pipeline a compute pipeline to bind.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900061"></a>

## SDL_BindGPUComputeSamplers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3716 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUComputeSamplers(SDL_GPUComputePass * compute_pass,Uint32 first_slot,const SDL_GPUTextureSamplerBinding * texture_sampler_bindings,Uint32 num_bindings)
```

Комментарий исходника

```
Binds texture-sampler pairs for use on the compute shader.

The textures must have been created with SDL_GPU_TEXTUREUSAGE_SAMPLER.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUComputePipeline().

\param compute_pass a compute pass handle.
\param first_slot the compute sampler slot to begin binding from.
\param texture_sampler_bindings an array of texture-sampler binding
                                structs.
\param num_bindings the number of texture-sampler bindings to bind from the
                    array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUComputePipeline
```

<a id="sym-1900062"></a>

## SDL_BindGPUComputeStorageTextures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3740 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUComputeStorageTextures(SDL_GPUComputePass * compute_pass,Uint32 first_slot,SDL_GPUTexture * const * storage_textures,Uint32 num_bindings)
```

Комментарий исходника

```
Binds storage textures as readonly for use on the compute pipeline.

These textures must have been created with
SDL_GPU_TEXTUREUSAGE_COMPUTE_STORAGE_READ.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUComputePipeline().

\param compute_pass a compute pass handle.
\param first_slot the compute storage texture slot to begin binding from.
\param storage_textures an array of storage textures.
\param num_bindings the number of storage textures to bind from the array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUComputePipeline
```

<a id="sym-1900063"></a>

## SDL_BindGPUComputeStorageBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3764 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BindGPUComputeStorageBuffers(SDL_GPUComputePass * compute_pass,Uint32 first_slot,SDL_GPUBuffer * const * storage_buffers,Uint32 num_bindings)
```

Комментарий исходника

```
Binds storage buffers as readonly for use on the compute pipeline.

These buffers must have been created with
SDL_GPU_BUFFERUSAGE_COMPUTE_STORAGE_READ.

Be sure your shader is set up according to the requirements documented in
SDL_CreateGPUComputePipeline().

\param compute_pass a compute pass handle.
\param first_slot the compute storage buffer slot to begin binding from.
\param storage_buffers an array of storage buffer binding structs.
\param num_bindings the number of storage buffers to bind from the array.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateGPUComputePipeline
```

<a id="sym-1900064"></a>

## SDL_DispatchGPUCompute

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3790 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DispatchGPUCompute(SDL_GPUComputePass * compute_pass,Uint32 groupcount_x,Uint32 groupcount_y,Uint32 groupcount_z)
```

Комментарий исходника

```
Dispatches compute work.

You must not call this function before binding a compute pipeline.

A VERY IMPORTANT NOTE If you dispatch multiple times in a compute pass, and
the dispatches write to the same resource region as each other, there is no
guarantee of which order the writes will occur. If the write order matters,
you MUST end the compute pass and begin another one.

\param compute_pass a compute pass handle.
\param groupcount_x number of local workgroups to dispatch in the X
                    dimension.
\param groupcount_y number of local workgroups to dispatch in the Y
                    dimension.
\param groupcount_z number of local workgroups to dispatch in the Z
                    dimension.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900065"></a>

## SDL_DispatchGPUComputeIndirect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3814 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DispatchGPUComputeIndirect(SDL_GPUComputePass * compute_pass,SDL_GPUBuffer * buffer,Uint32 offset)
```

Комментарий исходника

```
Dispatches compute work with parameters set from a buffer.

The buffer layout should match the layout of
SDL_GPUIndirectDispatchCommand. You must not call this function before
binding a compute pipeline.

A VERY IMPORTANT NOTE If you dispatch multiple times in a compute pass, and
the dispatches write to the same resource region as each other, there is no
guarantee of which order the writes will occur. If the write order matters,
you MUST end the compute pass and begin another one.

\param compute_pass a compute pass handle.
\param buffer a buffer containing dispatch parameters.
\param offset the offset to start reading from the dispatch buffer.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900066"></a>

## SDL_EndGPUComputePass

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3829 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_EndGPUComputePass(SDL_GPUComputePass * compute_pass)
```

Комментарий исходника

```
Ends the current compute pass.

All bound compute state on the command buffer is unset. The compute pass
handle is now invalid.

\param compute_pass a compute pass handle.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900067"></a>

## SDL_MapGPUTransferBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3849 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_MapGPUTransferBuffer(SDL_GPUDevice * device,SDL_GPUTransferBuffer * transfer_buffer,bool cycle)
```

Комментарий исходника

```
Maps a transfer buffer into application address space.

You must unmap the transfer buffer before encoding upload commands. The
memory is owned by the graphics driver - do NOT call SDL_free() on the
returned pointer.

\param device a GPU context.
\param transfer_buffer a transfer buffer.
\param cycle if true, cycles the transfer buffer if it is already bound.
\returns the address of the mapped transfer buffer memory, or NULL on
         failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900068"></a>

## SDL_UnmapGPUTransferBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3862 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnmapGPUTransferBuffer(SDL_GPUDevice * device,SDL_GPUTransferBuffer * transfer_buffer)
```

Комментарий исходника

```
Unmaps a previously mapped transfer buffer.

\param device a GPU context.
\param transfer_buffer a previously mapped transfer buffer.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900069"></a>

## SDL_BeginGPUCopyPass

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3882 · prototype

```
SDL_DECLSPEC SDL_GPUCopyPass * SDLCALL SDL_BeginGPUCopyPass(SDL_GPUCommandBuffer * command_buffer)
```

Комментарий исходника

```
Begins a copy pass on a command buffer.

All operations related to copying to or from buffers or textures take place
inside a copy pass. You must not begin another copy pass, or a render pass
or compute pass before ending the copy pass.

\param command_buffer a command buffer.
\returns a copy pass handle.

\since This function is available since SDL 3.2.0.

\sa SDL_EndGPUCopyPass
```

<a id="sym-1900070"></a>

## SDL_UploadToGPUTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3902 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UploadToGPUTexture(SDL_GPUCopyPass * copy_pass,const SDL_GPUTextureTransferInfo * source,const SDL_GPUTextureRegion * destination,bool cycle)
```

Комментарий исходника

```
Uploads data from a transfer buffer to a texture.

The upload occurs on the GPU timeline. You may assume that the upload has
finished in subsequent commands.

You must align the data in the transfer buffer to a multiple of the texel
size of the texture format.

\param copy_pass a copy pass handle.
\param source the source transfer buffer with image layout information.
\param destination the destination texture region.
\param cycle if true, cycles the texture if the texture is bound, otherwise
             overwrites the data.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900071"></a>

## SDL_UploadToGPUBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3922 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UploadToGPUBuffer(SDL_GPUCopyPass * copy_pass,const SDL_GPUTransferBufferLocation * source,const SDL_GPUBufferRegion * destination,bool cycle)
```

Комментарий исходника

```
Uploads data from a transfer buffer to a buffer.

The upload occurs on the GPU timeline. You may assume that the upload has
finished in subsequent commands.

\param copy_pass a copy pass handle.
\param source the source transfer buffer with offset.
\param destination the destination buffer with offset and size.
\param cycle if true, cycles the buffer if it is already bound, otherwise
             overwrites the data.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900072"></a>

## SDL_CopyGPUTextureToTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3949 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CopyGPUTextureToTexture(SDL_GPUCopyPass * copy_pass,const SDL_GPUTextureLocation * source,const SDL_GPUTextureLocation * destination,Uint32 w,Uint32 h,Uint32 d,bool cycle)
```

Комментарий исходника

```
Performs a texture-to-texture copy.

This copy occurs on the GPU timeline. You may assume the copy has finished
in subsequent commands.

This function does not support copying between depth and color textures.
For those, copy the texture to a buffer and then to the destination
texture.

\param copy_pass a copy pass handle.
\param source a source texture region.
\param destination a destination texture region.
\param w the width of the region to copy.
\param h the height of the region to copy.
\param d the depth of the region to copy.
\param cycle if true, cycles the destination texture if the destination
             texture is bound, otherwise overwrites the data.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900073"></a>

## SDL_CopyGPUBufferToBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3973 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CopyGPUBufferToBuffer(SDL_GPUCopyPass * copy_pass,const SDL_GPUBufferLocation * source,const SDL_GPUBufferLocation * destination,Uint32 size,bool cycle)
```

Комментарий исходника

```
Performs a buffer-to-buffer copy.

This copy occurs on the GPU timeline. You may assume the copy has finished
in subsequent commands.

\param copy_pass a copy pass handle.
\param source the buffer and offset to copy from.
\param destination the buffer and offset to copy to.
\param size the length of the buffer to copy.
\param cycle if true, cycles the destination buffer if it is already bound,
             otherwise overwrites the data.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900074"></a>

## SDL_DownloadFromGPUTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 3993 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DownloadFromGPUTexture(SDL_GPUCopyPass * copy_pass,const SDL_GPUTextureRegion * source,const SDL_GPUTextureTransferInfo * destination)
```

Комментарий исходника

```
Copies data from a texture to a transfer buffer on the GPU timeline.

This data is not guaranteed to be copied until the command buffer fence is
signaled.

\param copy_pass a copy pass handle.
\param source the source texture region.
\param destination the destination transfer buffer with image layout
                   information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900075"></a>

## SDL_DownloadFromGPUBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4010 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DownloadFromGPUBuffer(SDL_GPUCopyPass * copy_pass,const SDL_GPUBufferRegion * source,const SDL_GPUTransferBufferLocation * destination)
```

Комментарий исходника

```
Copies data from a buffer to a transfer buffer on the GPU timeline.

This data is not guaranteed to be copied until the command buffer fence is
signaled.

\param copy_pass a copy pass handle.
\param source the source buffer with offset and size.
\param destination the destination transfer buffer with offset.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900076"></a>

## SDL_EndGPUCopyPass

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4022 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_EndGPUCopyPass(SDL_GPUCopyPass * copy_pass)
```

Комментарий исходника

```
Ends the current copy pass.

\param copy_pass a copy pass handle.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900077"></a>

## SDL_GenerateMipmapsForGPUTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4035 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GenerateMipmapsForGPUTexture(SDL_GPUCommandBuffer * command_buffer,SDL_GPUTexture * texture)
```

Комментарий исходника

```
Generates mipmaps for the given texture.

This function must not be called inside of any pass.

\param command_buffer a command_buffer.
\param texture a texture with more than 1 mip level.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900078"></a>

## SDL_BlitGPUTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4049 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BlitGPUTexture(SDL_GPUCommandBuffer * command_buffer,const SDL_GPUBlitInfo * info)
```

Комментарий исходника

```
Blits from a source texture region to a destination texture region.

This function must not be called inside of any pass.

\param command_buffer a command buffer.
\param info the blit info struct containing the blit parameters.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900079"></a>

## SDL_WindowSupportsGPUSwapchainComposition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4069 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WindowSupportsGPUSwapchainComposition(SDL_GPUDevice * device,SDL_Window * window,SDL_GPUSwapchainComposition swapchain_composition)
```

Комментарий исходника

```
Determines whether a swapchain composition is supported by the window.

The window must be claimed before calling this function.

\param device a GPU context.
\param window an SDL_Window.
\param swapchain_composition the swapchain composition to check.
\returns true if supported, false if unsupported.

\since This function is available since SDL 3.2.0.

\sa SDL_ClaimWindowForGPUDevice
```

<a id="sym-1900080"></a>

## SDL_WindowSupportsGPUPresentMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4088 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WindowSupportsGPUPresentMode(SDL_GPUDevice * device,SDL_Window * window,SDL_GPUPresentMode present_mode)
```

Комментарий исходника

```
Determines whether a presentation mode is supported by the window.

The window must be claimed before calling this function.

\param device a GPU context.
\param window an SDL_Window.
\param present_mode the presentation mode to check.
\returns true if supported, false if unsupported.

\since This function is available since SDL 3.2.0.

\sa SDL_ClaimWindowForGPUDevice
```

<a id="sym-1900081"></a>

## SDL_ClaimWindowForGPUDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4120 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ClaimWindowForGPUDevice(SDL_GPUDevice * device,SDL_Window * window)
```

Комментарий исходника

```
Claims a window, creating a swapchain structure for it.

This must be called before SDL_AcquireGPUSwapchainTexture is called using
the window. You should only call this function from the thread that created
the window.

The swapchain will be created with SDL_GPU_SWAPCHAINCOMPOSITION_SDR and
SDL_GPU_PRESENTMODE_VSYNC. If you want to have different swapchain
parameters, you must call SDL_SetGPUSwapchainParameters after claiming the
window.

\param device a GPU context.
\param window an SDL_Window.
\returns true on success, or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called from the thread that
              created the window.

\since This function is available since SDL 3.2.0.

\sa SDL_WaitAndAcquireGPUSwapchainTexture
\sa SDL_ReleaseWindowFromGPUDevice
\sa SDL_WindowSupportsGPUPresentMode
\sa SDL_WindowSupportsGPUSwapchainComposition
```

<a id="sym-1900082"></a>

## SDL_ReleaseWindowFromGPUDevice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4134 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseWindowFromGPUDevice(SDL_GPUDevice * device,SDL_Window * window)
```

Комментарий исходника

```
Unclaims a window, destroying its swapchain structure.

\param device a GPU context.
\param window an SDL_Window that has been claimed.

\since This function is available since SDL 3.2.0.

\sa SDL_ClaimWindowForGPUDevice
```

<a id="sym-1900083"></a>

## SDL_SetGPUSwapchainParameters

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4161 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetGPUSwapchainParameters(SDL_GPUDevice * device,SDL_Window * window,SDL_GPUSwapchainComposition swapchain_composition,SDL_GPUPresentMode present_mode)
```

Комментарий исходника

```
Changes the swapchain parameters for the given claimed window.

This function will fail if the requested present mode or swapchain
composition are unsupported by the device. Check if the parameters are
supported via SDL_WindowSupportsGPUPresentMode /
SDL_WindowSupportsGPUSwapchainComposition prior to calling this function.

SDL_GPU_PRESENTMODE_VSYNC with SDL_GPU_SWAPCHAINCOMPOSITION_SDR is always
supported.

\param device a GPU context.
\param window an SDL_Window that has been claimed.
\param swapchain_composition the desired composition of the swapchain.
\param present_mode the desired present mode for the swapchain.
\returns true if successful, false on error; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_WindowSupportsGPUPresentMode
\sa SDL_WindowSupportsGPUSwapchainComposition
```

<a id="sym-1900084"></a>

## SDL_SetGPUAllowedFramesInFlight

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4192 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetGPUAllowedFramesInFlight(SDL_GPUDevice * device,Uint32 allowed_frames_in_flight)
```

Комментарий исходника

```
Configures the maximum allowed number of frames in flight.

The default value when the device is created is 2. This means that after
you have submitted 2 frames for presentation, if the GPU has not finished
working on the first frame, SDL_AcquireGPUSwapchainTexture() will fill the
swapchain texture pointer with NULL, and
SDL_WaitAndAcquireGPUSwapchainTexture() will block.

Higher values increase throughput at the expense of visual latency. Lower
values decrease visual latency at the expense of throughput.

Note that calling this function will stall and flush the command queue to
prevent synchronization issues.

The minimum value of allowed frames in flight is 1, and the maximum is 3.

\param device a GPU context.
\param allowed_frames_in_flight the maximum number of frames that can be
                                pending on the GPU.
\returns true if successful, false on error; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900085"></a>

## SDL_GetGPUSwapchainTextureFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4207 · prototype

```
SDL_DECLSPEC SDL_GPUTextureFormat SDLCALL SDL_GetGPUSwapchainTextureFormat(SDL_GPUDevice * device,SDL_Window * window)
```

Комментарий исходника

```
Obtains the texture format of the swapchain for the given window.

Note that this format can change if the swapchain parameters change.

\param device a GPU context.
\param window an SDL_Window that has been claimed.
\returns the texture format of the swapchain.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900086"></a>

## SDL_AcquireGPUSwapchainTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4259 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_AcquireGPUSwapchainTexture(SDL_GPUCommandBuffer * command_buffer,SDL_Window * window,SDL_GPUTexture ** swapchain_texture,Uint32 * swapchain_texture_width,Uint32 * swapchain_texture_height)
```

Комментарий исходника

```
Acquire a texture to use in presentation.

When a swapchain texture is acquired on a command buffer, it will
automatically be submitted for presentation when the command buffer is
submitted. The swapchain texture should only be referenced by the command
buffer used to acquire it.

This function will fill the swapchain texture handle with NULL if too many
frames are in flight. This is not an error. This NULL pointer should not be
passed back into SDL. Instead, it should be considered as an indication to
wait until the swapchain is available.

If you use this function, it is possible to create a situation where many
command buffers are allocated while the rendering context waits for the GPU
to catch up, which will cause memory usage to grow. You should use
SDL_WaitAndAcquireGPUSwapchainTexture() unless you know what you are doing
with timing.

The swapchain texture is managed by the implementation and must not be
freed by the user. You MUST NOT call this function from any thread other
than the one that created the window.

\param command_buffer a command buffer.
\param window a window that has been claimed.
\param swapchain_texture a pointer filled in with a swapchain texture
                         handle.
\param swapchain_texture_width a pointer filled in with the swapchain
                               texture width, may be NULL.
\param swapchain_texture_height a pointer filled in with the swapchain
                                texture height, may be NULL.
\returns true on success, false on error; call SDL_GetError() for more
         information.

\threadsafety This function should only be called from the thread that
              created the window.

\since This function is available since SDL 3.2.0.

\sa SDL_ClaimWindowForGPUDevice
\sa SDL_SubmitGPUCommandBuffer
\sa SDL_SubmitGPUCommandBufferAndAcquireFence
\sa SDL_CancelGPUCommandBuffer
\sa SDL_GetWindowSizeInPixels
\sa SDL_WaitForGPUSwapchain
\sa SDL_WaitAndAcquireGPUSwapchainTexture
\sa SDL_SetGPUAllowedFramesInFlight
```

<a id="sym-1900087"></a>

## SDL_WaitForGPUSwapchain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4283 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitForGPUSwapchain(SDL_GPUDevice * device,SDL_Window * window)
```

Комментарий исходника

```
Blocks the thread until a swapchain texture is available to be acquired.

\param device a GPU context.
\param window a window that has been claimed.
\returns true on success, false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called from the thread that
              created the window.

\since This function is available since SDL 3.2.0.

\sa SDL_AcquireGPUSwapchainTexture
\sa SDL_WaitAndAcquireGPUSwapchainTexture
\sa SDL_SetGPUAllowedFramesInFlight
```

<a id="sym-1900088"></a>

## SDL_WaitAndAcquireGPUSwapchainTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4329 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitAndAcquireGPUSwapchainTexture(SDL_GPUCommandBuffer * command_buffer,SDL_Window * window,SDL_GPUTexture ** swapchain_texture,Uint32 * swapchain_texture_width,Uint32 * swapchain_texture_height)
```

Комментарий исходника

```
Blocks the thread until a swapchain texture is available to be acquired,
and then acquires it.

When a swapchain texture is acquired on a command buffer, it will
automatically be submitted for presentation when the command buffer is
submitted. The swapchain texture should only be referenced by the command
buffer used to acquire it. It is an error to call
SDL_CancelGPUCommandBuffer() after a swapchain texture is acquired.

This function can fill the swapchain texture handle with NULL in certain
cases, for example if the window is minimized. This is not an error. You
should always make sure to check whether the pointer is NULL before
actually using it.

The swapchain texture is managed by the implementation and must not be
freed by the user. You MUST NOT call this function from any thread other
than the one that created the window.

The swapchain texture is write-only and cannot be used as a sampler or for
another reading operation.

\param command_buffer a command buffer.
\param window a window that has been claimed.
\param swapchain_texture a pointer filled in with a swapchain texture
                         handle.
\param swapchain_texture_width a pointer filled in with the swapchain
                               texture width, may be NULL.
\param swapchain_texture_height a pointer filled in with the swapchain
                                texture height, may be NULL.
\returns true on success, false on error; call SDL_GetError() for more
         information.

\threadsafety This function should only be called from the thread that
              created the window.

\since This function is available since SDL 3.2.0.

\sa SDL_SubmitGPUCommandBuffer
\sa SDL_SubmitGPUCommandBufferAndAcquireFence
\sa SDL_AcquireGPUSwapchainTexture
```

<a id="sym-1900089"></a>

## SDL_SubmitGPUCommandBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4357 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SubmitGPUCommandBuffer(SDL_GPUCommandBuffer * command_buffer)
```

Комментарий исходника

```
Submits a command buffer so its commands can be processed on the GPU.

It is invalid to use the command buffer after this is called.

This must be called from the thread the command buffer was acquired on.

All commands in the submission are guaranteed to begin executing before any
command in a subsequent submission begins executing.

\param command_buffer a command buffer.
\returns true on success, false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_AcquireGPUCommandBuffer
\sa SDL_WaitAndAcquireGPUSwapchainTexture
\sa SDL_AcquireGPUSwapchainTexture
\sa SDL_SubmitGPUCommandBufferAndAcquireFence
```

<a id="sym-1900090"></a>

## SDL_SubmitGPUCommandBufferAndAcquireFence

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4384 · prototype

```
SDL_DECLSPEC SDL_GPUFence * SDLCALL SDL_SubmitGPUCommandBufferAndAcquireFence(SDL_GPUCommandBuffer * command_buffer)
```

Комментарий исходника

```
Submits a command buffer so its commands can be processed on the GPU, and
acquires a fence associated with the command buffer.

You must release this fence when it is no longer needed or it will cause a
leak. It is invalid to use the command buffer after this is called.

This must be called from the thread the command buffer was acquired on.

All commands in the submission are guaranteed to begin executing before any
command in a subsequent submission begins executing.

\param command_buffer a command buffer.
\returns a fence associated with the command buffer, or NULL on failure;
         call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_AcquireGPUCommandBuffer
\sa SDL_WaitAndAcquireGPUSwapchainTexture
\sa SDL_AcquireGPUSwapchainTexture
\sa SDL_SubmitGPUCommandBuffer
\sa SDL_ReleaseGPUFence
```

<a id="sym-1900091"></a>

## SDL_CancelGPUCommandBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4409 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CancelGPUCommandBuffer(SDL_GPUCommandBuffer * command_buffer)
```

Комментарий исходника

```
Cancels a command buffer.

None of the enqueued commands are executed.

It is an error to call this function after a swapchain texture has been
acquired.

This must be called from the thread the command buffer was acquired on.

You must not reference the command buffer after calling this function.

\param command_buffer a command buffer.
\returns true on success, false on error; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_WaitAndAcquireGPUSwapchainTexture
\sa SDL_AcquireGPUCommandBuffer
\sa SDL_AcquireGPUSwapchainTexture
```

<a id="sym-1900092"></a>

## SDL_WaitForGPUIdle

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4423 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitForGPUIdle(SDL_GPUDevice * device)
```

Комментарий исходника

```
Blocks the thread until the GPU is completely idle.

\param device a GPU context.
\returns true on success, false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_WaitForGPUFences
```

<a id="sym-1900093"></a>

## SDL_WaitForGPUFences

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4442 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitForGPUFences(SDL_GPUDevice * device,bool wait_all,SDL_GPUFence * const * fences,Uint32 num_fences)
```

Комментарий исходника

```
Blocks the thread until the given fences are signaled.

\param device a GPU context.
\param wait_all if 0, wait for any fence to be signaled, if 1, wait for all
                fences to be signaled.
\param fences an array of fences to wait on.
\param num_fences the number of fences in the fences array.
\returns true on success, false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_SubmitGPUCommandBufferAndAcquireFence
\sa SDL_WaitForGPUIdle
```

<a id="sym-1900094"></a>

## SDL_QueryGPUFence

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4459 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_QueryGPUFence(SDL_GPUDevice * device,SDL_GPUFence * fence)
```

Комментарий исходника

```
Checks the status of a fence.

\param device a GPU context.
\param fence a fence.
\returns true if the fence is signaled, false if it is not.

\since This function is available since SDL 3.2.0.

\sa SDL_SubmitGPUCommandBufferAndAcquireFence
```

<a id="sym-1900095"></a>

## SDL_ReleaseGPUFence

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4475 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ReleaseGPUFence(SDL_GPUDevice * device,SDL_GPUFence * fence)
```

Комментарий исходника

```
Releases a fence obtained from SDL_SubmitGPUCommandBufferAndAcquireFence.

You must not reference the fence after calling this function.

\param device a GPU context.
\param fence a fence.

\since This function is available since SDL 3.2.0.

\sa SDL_SubmitGPUCommandBufferAndAcquireFence
```

<a id="sym-1900096"></a>

## SDL_GPUTextureFormatTexelBlockSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4491 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_GPUTextureFormatTexelBlockSize(SDL_GPUTextureFormat format)
```

Комментарий исходника

```
Obtains the texel block size for a texture format.

\param format the texture format you want to know the texel size of.
\returns the texel block size of the texture format.

\since This function is available since SDL 3.2.0.

\sa SDL_UploadToGPUTexture
```

<a id="sym-1900097"></a>

## SDL_GPUTextureSupportsFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4506 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GPUTextureSupportsFormat(SDL_GPUDevice * device,SDL_GPUTextureFormat format,SDL_GPUTextureType type,SDL_GPUTextureUsageFlags usage)
```

Комментарий исходника

```
Determines whether a texture format is supported for a given type and
usage.

\param device a GPU context.
\param format the texture format to check.
\param type the type of texture (2D, 3D, Cube).
\param usage a bitmask of all usage scenarios to check.
\returns whether the texture format is supported for this type and usage.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900098"></a>

## SDL_GPUTextureSupportsSampleCount

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4522 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GPUTextureSupportsSampleCount(SDL_GPUDevice * device,SDL_GPUTextureFormat format,SDL_GPUSampleCount sample_count)
```

Комментарий исходника

```
Determines if a sample count for a texture format is supported.

\param device a GPU context.
\param format the texture format to check.
\param sample_count the sample count to check.
\returns whether the sample count is supported for this texture format.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900099"></a>

## SDL_CalculateGPUTextureFormatSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4538 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_CalculateGPUTextureFormatSize(SDL_GPUTextureFormat format,Uint32 width,Uint32 height,Uint32 depth_or_layer_count)
```

Комментарий исходника

```
Calculate the size in bytes of a texture format with dimensions.

\param format a texture format.
\param width width in pixels.
\param height height in pixels.
\param depth_or_layer_count depth for 3D textures or layer count otherwise.
\returns the size of a texture with this format and dimensions.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900100"></a>

## SDL_GetPixelFormatFromGPUTextureFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4553 · prototype

```
SDL_DECLSPEC SDL_PixelFormat SDLCALL SDL_GetPixelFormatFromGPUTextureFormat(SDL_GPUTextureFormat format)
```

Комментарий исходника

```
Get the SDL pixel format corresponding to a GPU texture format.

\param format a texture format.
\returns the corresponding pixel format, or SDL_PIXELFORMAT_UNKNOWN if
         there is no corresponding pixel format.

\since This function is available since SDL 3.4.0.
```

<a id="sym-1900101"></a>

## SDL_GetGPUTextureFormatFromPixelFormat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4565 · prototype

```
SDL_DECLSPEC SDL_GPUTextureFormat SDLCALL SDL_GetGPUTextureFormatFromPixelFormat(SDL_PixelFormat format)
```

Комментарий исходника

```
Get the GPU texture format corresponding to an SDL pixel format.

\param format a pixel format.
\returns the corresponding GPU texture format, or
         SDL_GPU_TEXTUREFORMAT_INVALID if there is no corresponding GPU
         texture format.

\since This function is available since SDL 3.4.0.
```

<a id="sym-1900102"></a>

## SDL_GDKSuspendGPU

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4582 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GDKSuspendGPU(SDL_GPUDevice * device)
```

Комментарий исходника

```
Call this to suspend GPU operation on Xbox when you receive the
SDL_EVENT_DID_ENTER_BACKGROUND event.

Do NOT call any SDL_GPU functions after calling this function! This must
also be called before calling SDL_GDKSuspendComplete.

\param device a GPU context.

\since This function is available since SDL 3.2.0.

\sa SDL_AddEventWatch
```

<a id="sym-1900103"></a>

## SDL_GDKResumeGPU

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_gpu.h, строка 4597 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GDKResumeGPU(SDL_GPUDevice * device)
```

Комментарий исходника

```
Call this to resume GPU operation on Xbox when you receive the
SDL_EVENT_WILL_ENTER_FOREGROUND event.

When resuming, this function MUST be called before calling any other
SDL_GPU functions.

\param device a GPU context.

\since This function is available since SDL 3.2.0.

\sa SDL_AddEventWatch
```

<a id="sym-1900104"></a>

## SDL_GUIDToString

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_guid.h, строка 80 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GUIDToString(SDL_GUID guid,char * pszGUID,int cbGUID)
```

Комментарий исходника

```
Get an ASCII string representation for a given SDL_GUID.

\param guid the SDL_GUID you wish to convert to string.
\param pszGUID buffer in which to write the ASCII string.
\param cbGUID the size of pszGUID, should be at least 33 bytes.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_StringToGUID
```

<a id="sym-1900105"></a>

## SDL_StringToGUID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_guid.h, строка 98 · prototype

```
SDL_DECLSPEC SDL_GUID SDLCALL SDL_StringToGUID(const char * pchGUID)
```

Комментарий исходника

```
Convert a GUID string into a SDL_GUID structure.

Performs no error checking. If this function is given a string containing
an invalid GUID, the function will silently succeed, but the GUID generated
will not be useful.

\param pchGUID string containing an ASCII representation of a GUID.
\returns a SDL_GUID structure.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GUIDToString
```

<a id="sym-1900106"></a>

## SDL_GetHaptics

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 975 · prototype

```
SDL_DECLSPEC SDL_HapticID * SDLCALL SDL_GetHaptics(int * count)
```

Комментарий исходника

```
Get a list of currently connected haptic devices.

\param count a pointer filled in with the number of haptic devices
             returned, may be NULL.
\returns a 0 terminated array of haptic device instance IDs or NULL on
         failure; call SDL_GetError() for more information. This should be
         freed with SDL_free() when it is no longer needed.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenHaptic
```

<a id="sym-1900107"></a>

## SDL_GetHapticNameForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 992 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetHapticNameForID(SDL_HapticID instance_id)
```

Комментарий исходника

```
Get the implementation dependent name of a haptic device.

This can be called before any haptic devices are opened.

\param instance_id the haptic device instance ID.
\returns the name of the selected haptic device. If no name can be found,
         this function returns NULL; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHapticName
\sa SDL_OpenHaptic
```

<a id="sym-1900108"></a>

## SDL_OpenHaptic

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1017 · prototype

```
SDL_DECLSPEC SDL_Haptic * SDLCALL SDL_OpenHaptic(SDL_HapticID instance_id)
```

Комментарий исходника

```
Open a haptic device for use.

The index passed as an argument refers to the N'th haptic device on this
system.

When opening a haptic device, its gain will be set to maximum and
autocenter will be disabled. To modify these values use SDL_SetHapticGain()
and SDL_SetHapticAutocenter().

\param instance_id the haptic device instance ID.
\returns the device identifier or NULL on failure; call SDL_GetError() for
         more information.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseHaptic
\sa SDL_GetHaptics
\sa SDL_OpenHapticFromJoystick
\sa SDL_OpenHapticFromMouse
\sa SDL_SetHapticAutocenter
\sa SDL_SetHapticGain
```

<a id="sym-1900109"></a>

## SDL_GetHapticFromID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1029 · prototype

```
SDL_DECLSPEC SDL_Haptic * SDLCALL SDL_GetHapticFromID(SDL_HapticID instance_id)
```

Комментарий исходника

```
Get the SDL_Haptic associated with an instance ID, if it has been opened.

\param instance_id the instance ID to get the SDL_Haptic for.
\returns an SDL_Haptic on success or NULL on failure or if it hasn't been
         opened yet; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900110"></a>

## SDL_GetHapticID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1040 · prototype

```
SDL_DECLSPEC SDL_HapticID SDLCALL SDL_GetHapticID(SDL_Haptic * haptic)
```

Комментарий исходника

```
Get the instance ID of an opened haptic device.

\param haptic the SDL_Haptic device to query.
\returns the instance ID of the specified haptic device on success or 0 on
         failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900111"></a>

## SDL_GetHapticName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1054 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetHapticName(SDL_Haptic * haptic)
```

Комментарий исходника

```
Get the implementation dependent name of a haptic device.

\param haptic the SDL_Haptic obtained from SDL_OpenJoystick().
\returns the name of the selected haptic device. If no name can be found,
         this function returns NULL; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHapticNameForID
```

<a id="sym-1900112"></a>

## SDL_IsMouseHaptic

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1065 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsMouseHaptic(void)
```

Комментарий исходника

```
Query whether or not the current mouse has haptic capabilities.

\returns true if the mouse is haptic or false if it isn't.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenHapticFromMouse
```

<a id="sym-1900113"></a>

## SDL_OpenHapticFromMouse

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1078 · prototype

```
SDL_DECLSPEC SDL_Haptic * SDLCALL SDL_OpenHapticFromMouse(void)
```

Комментарий исходника

```
Try to open a haptic device from the current mouse.

\returns the haptic device identifier or NULL on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseHaptic
\sa SDL_IsMouseHaptic
```

<a id="sym-1900114"></a>

## SDL_IsJoystickHaptic

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1090 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsJoystickHaptic(SDL_Joystick * joystick)
```

Комментарий исходника

```
Query if a joystick has haptic features.

\param joystick the SDL_Joystick to test for haptic capabilities.
\returns true if the joystick is haptic or false if it isn't.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenHapticFromJoystick
```

<a id="sym-1900115"></a>

## SDL_OpenHapticFromJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1112 · prototype

```
SDL_DECLSPEC SDL_Haptic * SDLCALL SDL_OpenHapticFromJoystick(SDL_Joystick * joystick)
```

Комментарий исходника

```
Open a haptic device for use from a joystick device.

You must still close the haptic device separately. It will not be closed
with the joystick.

When opened from a joystick you should first close the haptic device before
closing the joystick device. If not, on some implementations the haptic
device will also get unallocated and you'll be unable to use force feedback
on that device.

\param joystick the SDL_Joystick to create a haptic device from.
\returns a valid haptic device identifier on success or NULL on failure;
         call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseHaptic
\sa SDL_IsJoystickHaptic
```

<a id="sym-1900116"></a>

## SDL_CloseHaptic

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1123 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CloseHaptic(SDL_Haptic * haptic)
```

Комментарий исходника

```
Close a haptic device previously opened with SDL_OpenHaptic().

\param haptic the SDL_Haptic device to close.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenHaptic
```

<a id="sym-1900117"></a>

## SDL_GetMaxHapticEffects

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1141 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetMaxHapticEffects(SDL_Haptic * haptic)
```

Комментарий исходника

```
Get the number of effects a haptic device can store.

On some platforms this isn't fully supported, and therefore is an
approximation. Always check to see if your created effect was actually
created and do not rely solely on SDL_GetMaxHapticEffects().

\param haptic the SDL_Haptic device to query.
\returns the number of effects the haptic device can store or a negative
         error code on failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetMaxHapticEffectsPlaying
\sa SDL_GetHapticFeatures
```

<a id="sym-1900118"></a>

## SDL_GetMaxHapticEffectsPlaying

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1157 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetMaxHapticEffectsPlaying(SDL_Haptic * haptic)
```

Комментарий исходника

```
Get the number of effects a haptic device can play at the same time.

This is not supported on all platforms, but will always return a value.

\param haptic the SDL_Haptic device to query maximum playing effects.
\returns the number of effects the haptic device can play at the same time
         or -1 on failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetMaxHapticEffects
\sa SDL_GetHapticFeatures
```

<a id="sym-1900119"></a>

## SDL_GetHapticFeatures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1171 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_GetHapticFeatures(SDL_Haptic * haptic)
```

Комментарий исходника

```
Get the haptic device's supported features in bitwise manner.

\param haptic the SDL_Haptic device to query.
\returns a list of supported haptic features in bitwise manner (OR'd), or 0
         on failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_HapticEffectSupported
\sa SDL_GetMaxHapticEffects
```

<a id="sym-1900120"></a>

## SDL_GetNumHapticAxes

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1185 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumHapticAxes(SDL_Haptic * haptic)
```

Комментарий исходника

```
Get the number of haptic axes the device has.

The number of haptic axes might be useful if working with the
SDL_HapticDirection effect.

\param haptic the SDL_Haptic device to query.
\returns the number of axes on success or -1 on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900121"></a>

## SDL_HapticEffectSupported

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1199 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HapticEffectSupported(SDL_Haptic * haptic,const SDL_HapticEffect * effect)
```

Комментарий исходника

```
Check to see if an effect is supported by a haptic device.

\param haptic the SDL_Haptic device to query.
\param effect the desired effect to query.
\returns true if the effect is supported or false if it isn't.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateHapticEffect
\sa SDL_GetHapticFeatures
```

<a id="sym-1900122"></a>

## SDL_CreateHapticEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1216 · prototype

```
SDL_DECLSPEC SDL_HapticEffectID SDLCALL SDL_CreateHapticEffect(SDL_Haptic * haptic,const SDL_HapticEffect * effect)
```

Комментарий исходника

```
Create a new haptic effect on a specified device.

\param haptic an SDL_Haptic device to create the effect on.
\param effect an SDL_HapticEffect structure containing the properties of
              the effect to create.
\returns the ID of the effect on success or -1 on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_DestroyHapticEffect
\sa SDL_RunHapticEffect
\sa SDL_UpdateHapticEffect
```

<a id="sym-1900123"></a>

## SDL_UpdateHapticEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1238 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_UpdateHapticEffect(SDL_Haptic * haptic,SDL_HapticEffectID effect,const SDL_HapticEffect * data)
```

Комментарий исходника

```
Update the properties of an effect.

Can be used dynamically, although behavior when dynamically changing
direction may be strange. Specifically the effect may re-upload itself and
start playing from the start. You also cannot change the type either when
running SDL_UpdateHapticEffect().

\param haptic the SDL_Haptic device that has the effect.
\param effect the identifier of the effect to update.
\param data an SDL_HapticEffect structure containing the new effect
            properties to use.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateHapticEffect
\sa SDL_RunHapticEffect
```

<a id="sym-1900124"></a>

## SDL_RunHapticEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1262 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RunHapticEffect(SDL_Haptic * haptic,SDL_HapticEffectID effect,Uint32 iterations)
```

Комментарий исходника

```
Run the haptic effect on its associated haptic device.

To repeat the effect over and over indefinitely, set `iterations` to
`SDL_HAPTIC_INFINITY`. (Repeats the envelope - attack and fade.) To make
one instance of the effect last indefinitely (so the effect does not fade),
set the effect's `length` in its structure/union to `SDL_HAPTIC_INFINITY`
instead.

\param haptic the SDL_Haptic device to run the effect on.
\param effect the ID of the haptic effect to run.
\param iterations the number of iterations to run the effect; use
                  `SDL_HAPTIC_INFINITY` to repeat forever.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHapticEffectStatus
\sa SDL_StopHapticEffect
\sa SDL_StopHapticEffects
```

<a id="sym-1900125"></a>

## SDL_StopHapticEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1277 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_StopHapticEffect(SDL_Haptic * haptic,SDL_HapticEffectID effect)
```

Комментарий исходника

```
Stop the haptic effect on its associated haptic device.

\param haptic the SDL_Haptic device to stop the effect on.
\param effect the ID of the haptic effect to stop.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_RunHapticEffect
\sa SDL_StopHapticEffects
```

<a id="sym-1900126"></a>

## SDL_DestroyHapticEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1292 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyHapticEffect(SDL_Haptic * haptic,SDL_HapticEffectID effect)
```

Комментарий исходника

```
Destroy a haptic effect on the device.

This will stop the effect if it's running. Effects are automatically
destroyed when the device is closed.

\param haptic the SDL_Haptic device to destroy the effect on.
\param effect the ID of the haptic effect to destroy.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateHapticEffect
```

<a id="sym-1900127"></a>

## SDL_GetHapticEffectStatus

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1308 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetHapticEffectStatus(SDL_Haptic * haptic,SDL_HapticEffectID effect)
```

Комментарий исходника

```
Get the status of the current effect on the specified haptic device.

Device must support the SDL_HAPTIC_STATUS feature.

\param haptic the SDL_Haptic device to query for the effect status on.
\param effect the ID of the haptic effect to query its status.
\returns true if it is playing, false if it isn't playing or haptic status
         isn't supported.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHapticFeatures
```

<a id="sym-1900128"></a>

## SDL_SetHapticGain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1330 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetHapticGain(SDL_Haptic * haptic,int gain)
```

Комментарий исходника

```
Set the global gain of the specified haptic device.

Device must support the SDL_HAPTIC_GAIN feature.

The user may specify the maximum gain by setting the environment variable
`SDL_HAPTIC_GAIN_MAX` which should be between 0 and 100. All calls to
SDL_SetHapticGain() will scale linearly using `SDL_HAPTIC_GAIN_MAX` as the
maximum.

\param haptic the SDL_Haptic device to set the gain on.
\param gain value to set the gain to, should be between 0 and 100 (0 -
            100).
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHapticFeatures
```

<a id="sym-1900129"></a>

## SDL_SetHapticAutocenter

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1349 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetHapticAutocenter(SDL_Haptic * haptic,int autocenter)
```

Комментарий исходника

```
Set the global autocenter of the device.

Autocenter should be between 0 and 100. Setting it to 0 will disable
autocentering.

Device must support the SDL_HAPTIC_AUTOCENTER feature.

\param haptic the SDL_Haptic device to set autocentering on.
\param autocenter value to set autocenter to (0-100).
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHapticFeatures
```

<a id="sym-1900130"></a>

## SDL_PauseHaptic

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1368 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PauseHaptic(SDL_Haptic * haptic)
```

Комментарий исходника

```
Pause a haptic device.

Device must support the `SDL_HAPTIC_PAUSE` feature. Call SDL_ResumeHaptic()
to resume playback.

Do not modify the effects nor add new ones while the device is paused. That
can cause all sorts of weird errors.

\param haptic the SDL_Haptic device to pause.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_ResumeHaptic
```

<a id="sym-1900131"></a>

## SDL_ResumeHaptic

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1383 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ResumeHaptic(SDL_Haptic * haptic)
```

Комментарий исходника

```
Resume a haptic device.

Call to unpause after SDL_PauseHaptic().

\param haptic the SDL_Haptic device to unpause.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_PauseHaptic
```

<a id="sym-1900132"></a>

## SDL_StopHapticEffects

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1397 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_StopHapticEffects(SDL_Haptic * haptic)
```

Комментарий исходника

```
Stop all the currently playing effects on a haptic device.

\param haptic the SDL_Haptic device to stop.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_RunHapticEffect
\sa SDL_StopHapticEffect
```

<a id="sym-1900133"></a>

## SDL_HapticRumbleSupported

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1409 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HapticRumbleSupported(SDL_Haptic * haptic)
```

Комментарий исходника

```
Check whether rumble is supported on a haptic device.

\param haptic haptic device to check for rumble support.
\returns true if the effect is supported or false if it isn't.

\since This function is available since SDL 3.2.0.

\sa SDL_InitHapticRumble
```

<a id="sym-1900134"></a>

## SDL_InitHapticRumble

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1424 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_InitHapticRumble(SDL_Haptic * haptic)
```

Комментарий исходника

```
Initialize a haptic device for simple rumble playback.

\param haptic the haptic device to initialize for simple rumble playback.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_PlayHapticRumble
\sa SDL_StopHapticRumble
\sa SDL_HapticRumbleSupported
```

<a id="sym-1900135"></a>

## SDL_PlayHapticRumble

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1440 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_PlayHapticRumble(SDL_Haptic * haptic,float strength,Uint32 length)
```

Комментарий исходника

```
Run a simple rumble effect on a haptic device.

\param haptic the haptic device to play the rumble effect on.
\param strength strength of the rumble to play as a 0-1 float value.
\param length length of the rumble to play in milliseconds.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_InitHapticRumble
\sa SDL_StopHapticRumble
```

<a id="sym-1900136"></a>

## SDL_StopHapticRumble

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_haptic.h, строка 1453 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_StopHapticRumble(SDL_Haptic * haptic)
```

Комментарий исходника

```
Stop the simple rumble on a haptic device.

\param haptic the haptic device to stop the rumble effect on.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\since This function is available since SDL 3.2.0.

\sa SDL_PlayHapticRumble
```

<a id="sym-1900137"></a>

## SDL_hid_init

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 177 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_init(void)
```

Комментарий исходника

```
Initialize the HIDAPI library.

This function initializes the HIDAPI library. Calling it is not strictly
necessary, as it will be called automatically by SDL_hid_enumerate() and
any of the SDL_hid_open_*() functions if it is needed. This function should
be called at the beginning of execution however, if there is a chance of
HIDAPI handles being opened by different threads simultaneously.

Each call to this function should have a matching call to SDL_hid_exit()

\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_hid_exit
```

<a id="sym-1900138"></a>

## SDL_hid_exit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 192 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_exit(void)
```

Комментарий исходника

```
Finalize the HIDAPI library.

This function frees all of the static data associated with HIDAPI. It
should be called at the end of execution to avoid memory leaks.

\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.

\sa SDL_hid_init
```

<a id="sym-1900139"></a>

## SDL_hid_device_change_count

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 213 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_hid_device_change_count(void)
```

Комментарий исходника

```
Check to see if devices may have been added or removed.

Enumerating the HID devices is an expensive operation, so you can call this
to see if there have been any system device changes since the last call to
this function. A change in the counter returned doesn't necessarily mean
that anything has changed, but you can call SDL_hid_enumerate() to get an
updated device list.

Calling this function for the first time may cause a thread or other system
resource to be allocated to track device change notifications.

\returns a change counter that is incremented with each potential device
         change, or 0 if device change detection isn't available.

\since This function is available since SDL 3.2.0.

\sa SDL_hid_enumerate
```

<a id="sym-1900140"></a>

## SDL_hid_enumerate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 241 · prototype

```
SDL_DECLSPEC SDL_hid_device_info * SDLCALL SDL_hid_enumerate(unsigned short vendor_id,unsigned short product_id)
```

Комментарий исходника

```
Enumerate the HID Devices.

This function returns a linked list of all the HID devices attached to the
system which match vendor_id and product_id. If `vendor_id` is set to 0
then any vendor matches. If `product_id` is set to 0 then any product
matches. If `vendor_id` and `product_id` are both set to 0, then all HID
devices will be returned.

By default SDL will only enumerate controllers, to reduce risk of hanging
or crashing on bad drivers, but SDL_HINT_HIDAPI_ENUMERATE_ONLY_CONTROLLERS
can be set to "0" to enumerate all HID devices.

\param vendor_id the Vendor ID (VID) of the types of device to open, or 0
                 to match any vendor.
\param product_id the Product ID (PID) of the types of device to open, or 0
                  to match any product.
\returns a pointer to a linked list of type SDL_hid_device_info, containing
         information about the HID devices attached to the system, or NULL
         in the case of failure. Free this linked list by calling
         SDL_hid_free_enumeration().

\since This function is available since SDL 3.2.0.

\sa SDL_hid_device_change_count
```

<a id="sym-1900141"></a>

## SDL_hid_free_enumeration

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 253 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_hid_free_enumeration(SDL_hid_device_info * devs)
```

Комментарий исходника

```
Free an enumeration linked list.

This function frees a linked list created by SDL_hid_enumerate().

\param devs pointer to a list of struct_device returned from
            SDL_hid_enumerate().

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900142"></a>

## SDL_hid_open

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 271 · prototype

```
SDL_DECLSPEC SDL_hid_device * SDLCALL SDL_hid_open(unsigned short vendor_id,unsigned short product_id,const wchar_t * serial_number)
```

Комментарий исходника

```
Open a HID device using a Vendor ID (VID), Product ID (PID) and optionally
a serial number.

If `serial_number` is NULL, the first device with the specified VID and PID
is opened.

\param vendor_id the Vendor ID (VID) of the device to open.
\param product_id the Product ID (PID) of the device to open.
\param serial_number the Serial Number of the device to open (Optionally
                     NULL).
\returns a pointer to a SDL_hid_device object on success or NULL on
         failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900143"></a>

## SDL_hid_open_path

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 285 · prototype

```
SDL_DECLSPEC SDL_hid_device * SDLCALL SDL_hid_open_path(const char * path)
```

Комментарий исходника

```
Open a HID device by its path name.

The path name be determined by calling SDL_hid_enumerate(), or a
platform-specific path name can be used (eg: /dev/hidraw0 on Linux).

\param path the path name of the device to open.
\returns a pointer to a SDL_hid_device object on success or NULL on
         failure; call SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900144"></a>

## SDL_hid_get_properties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 301 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_hid_get_properties(SDL_hid_device * dev)
```

Комментарий исходника

```
Get the properties associated with an SDL_hid_device.

The following read-only properties are provided by SDL:

- `SDL_PROP_HIDAPI_LIBUSB_DEVICE_HANDLE_POINTER`: the libusb_device_handle
  associated with the device, if it was opened using libusb.

\param dev a device handle returned from SDL_hid_open().
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.4.0.
```

<a id="sym-1900145"></a>

## SDL_hid_write

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 330 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_write(SDL_hid_device * dev,const unsigned char * data,size_t length)
```

Комментарий исходника

```
Write an Output report to a HID device.

The first byte of `data` must contain the Report ID. For devices which only
support a single report, this must be set to 0x0. The remaining bytes
contain the report data. Since the Report ID is mandatory, calls to
SDL_hid_write() will always contain one more byte than the report contains.
For example, if a hid report is 16 bytes long, 17 bytes must be passed to
SDL_hid_write(), the Report ID (or 0x0, for devices with a single report),
followed by the report data (16 bytes). In this example, the length passed
in would be 17.

SDL_hid_write() will send the data on the first OUT endpoint, if one
exists. If it does not, it will send the data through the Control Endpoint
(Endpoint 0).

\param dev a device handle returned from SDL_hid_open().
\param data the data to send, including the report number as the first
            byte.
\param length the length in bytes of the data to send.
\returns the actual number of bytes written and -1 on on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900146"></a>

## SDL_hid_read_timeout

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 351 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_read_timeout(SDL_hid_device * dev,unsigned char * data,size_t length,int milliseconds)
```

Комментарий исходника

```
Read an Input report from a HID device with timeout.

Input reports are returned to the host through the INTERRUPT IN endpoint.
The first byte will contain the Report number if the device uses numbered
reports.

\param dev a device handle returned from SDL_hid_open().
\param data a buffer to put the read data into.
\param length the number of bytes to read. For devices with multiple
              reports, make sure to read an extra byte for the report
              number.
\param milliseconds timeout in milliseconds or -1 for blocking wait.
\returns the actual number of bytes read and -1 on on failure; call
         SDL_GetError() for more information. If no packet was available to
         be read within the timeout period, this function returns 0.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900147"></a>

## SDL_hid_read

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 372 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_read(SDL_hid_device * dev,unsigned char * data,size_t length)
```

Комментарий исходника

```
Read an Input report from a HID device.

Input reports are returned to the host through the INTERRUPT IN endpoint.
The first byte will contain the Report number if the device uses numbered
reports.

\param dev a device handle returned from SDL_hid_open().
\param data a buffer to put the read data into.
\param length the number of bytes to read. For devices with multiple
              reports, make sure to read an extra byte for the report
              number.
\returns the actual number of bytes read and -1 on failure; call
         SDL_GetError() for more information. If no packet was available to
         be read and the handle is in non-blocking mode, this function
         returns 0.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900148"></a>

## SDL_hid_set_nonblocking

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 391 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_set_nonblocking(SDL_hid_device * dev,int nonblock)
```

Комментарий исходника

```
Set the device handle to be non-blocking.

In non-blocking mode calls to SDL_hid_read() will return immediately with a
value of 0 if there is no data to be read. In blocking mode, SDL_hid_read()
will wait (block) until there is data to read before returning.

Nonblocking can be turned on and off at any time.

\param dev a device handle returned from SDL_hid_open().
\param nonblock enable or not the nonblocking reads - 1 to enable
                nonblocking - 0 to disable nonblocking.
\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900149"></a>

## SDL_hid_send_feature_report

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 416 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_send_feature_report(SDL_hid_device * dev,const unsigned char * data,size_t length)
```

Комментарий исходника

```
Send a Feature report to the device.

Feature reports are sent over the Control endpoint as a Set_Report
transfer. The first byte of `data` must contain the Report ID. For devices
which only support a single report, this must be set to 0x0. The remaining
bytes contain the report data. Since the Report ID is mandatory, calls to
SDL_hid_send_feature_report() will always contain one more byte than the
report contains. For example, if a hid report is 16 bytes long, 17 bytes
must be passed to SDL_hid_send_feature_report(): the Report ID (or 0x0, for
devices which do not use numbered reports), followed by the report data (16
bytes). In this example, the length passed in would be 17.

\param dev a device handle returned from SDL_hid_open().
\param data the data to send, including the report number as the first
            byte.
\param length the length in bytes of the data to send, including the report
              number.
\returns the actual number of bytes written and -1 on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900150"></a>

## SDL_hid_get_feature_report

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 439 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_feature_report(SDL_hid_device * dev,unsigned char * data,size_t length)
```

Комментарий исходника

```
Get a feature report from a HID device.

Set the first byte of `data` to the Report ID of the report to be read.
Make sure to allow space for this extra byte in `data`. Upon return, the
first byte will still contain the Report ID, and the report data will start
in data[1].

\param dev a device handle returned from SDL_hid_open().
\param data a buffer to put the read data into, including the Report ID.
            Set the first byte of `data` to the Report ID of the report to
            be read, or set it to zero if your device does not use numbered
            reports.
\param length the number of bytes to read, including an extra byte for the
              report ID. The buffer can be longer than the actual report.
\returns the number of bytes read plus one for the report ID (which is
         still in the first byte), or -1 on on failure; call SDL_GetError()
         for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900151"></a>

## SDL_hid_get_input_report

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 462 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_input_report(SDL_hid_device * dev,unsigned char * data,size_t length)
```

Комментарий исходника

```
Get an input report from a HID device.

Set the first byte of `data` to the Report ID of the report to be read.
Make sure to allow space for this extra byte in `data`. Upon return, the
first byte will still contain the Report ID, and the report data will start
in data[1].

\param dev a device handle returned from SDL_hid_open().
\param data a buffer to put the read data into, including the Report ID.
            Set the first byte of `data` to the Report ID of the report to
            be read, or set it to zero if your device does not use numbered
            reports.
\param length the number of bytes to read, including an extra byte for the
              report ID. The buffer can be longer than the actual report.
\returns the number of bytes read plus one for the report ID (which is
         still in the first byte), or -1 on on failure; call SDL_GetError()
         for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900152"></a>

## SDL_hid_close

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 473 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_close(SDL_hid_device * dev)
```

Комментарий исходника

```
Close a HID device.

\param dev a device handle returned from SDL_hid_open().
\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900153"></a>

## SDL_hid_get_manufacturer_string

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 486 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_manufacturer_string(SDL_hid_device * dev,wchar_t * string,size_t maxlen)
```

Комментарий исходника

```
Get The Manufacturer String from a HID device.

\param dev a device handle returned from SDL_hid_open().
\param string a wide string buffer to put the data into.
\param maxlen the length of the buffer in multiples of wchar_t.
\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900154"></a>

## SDL_hid_get_product_string

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 499 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_product_string(SDL_hid_device * dev,wchar_t * string,size_t maxlen)
```

Комментарий исходника

```
Get The Product String from a HID device.

\param dev a device handle returned from SDL_hid_open().
\param string a wide string buffer to put the data into.
\param maxlen the length of the buffer in multiples of wchar_t.
\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900155"></a>

## SDL_hid_get_serial_number_string

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 512 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_serial_number_string(SDL_hid_device * dev,wchar_t * string,size_t maxlen)
```

Комментарий исходника

```
Get The Serial Number String from a HID device.

\param dev a device handle returned from SDL_hid_open().
\param string a wide string buffer to put the data into.
\param maxlen the length of the buffer in multiples of wchar_t.
\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900156"></a>

## SDL_hid_get_indexed_string

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 526 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_indexed_string(SDL_hid_device * dev,int string_index,wchar_t * string,size_t maxlen)
```

Комментарий исходника

```
Get a string from a HID device, based on its string index.

\param dev a device handle returned from SDL_hid_open().
\param string_index the index of the string to get.
\param string a wide string buffer to put the data into.
\param maxlen the length of the buffer in multiples of wchar_t.
\returns 0 on success or a negative error code on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900157"></a>

## SDL_hid_get_device_info

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 538 · prototype

```
SDL_DECLSPEC SDL_hid_device_info * SDLCALL SDL_hid_get_device_info(SDL_hid_device * dev)
```

Комментарий исходника

```
Get the device info from a HID device.

\param dev a device handle returned from SDL_hid_open().
\returns a pointer to the SDL_hid_device_info for this hid_device or NULL
         on failure; call SDL_GetError() for more information. This struct
         is valid until the device is closed with SDL_hid_close().

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900158"></a>

## SDL_hid_get_report_descriptor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 554 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_hid_get_report_descriptor(SDL_hid_device * dev,unsigned char * buf,size_t buf_size)
```

Комментарий исходника

```
Get a report descriptor from a HID device.

User has to provide a preallocated buffer where descriptor will be copied
to. The recommended size for a preallocated buffer is 4096 bytes.

\param dev a device handle returned from SDL_hid_open().
\param buf the buffer to copy descriptor into.
\param buf_size the size of the buffer in bytes.
\returns the number of bytes actually copied or -1 on failure; call
         SDL_GetError() for more information.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900159"></a>

## SDL_hid_ble_scan

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hidapi.h, строка 563 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_hid_ble_scan(bool active)
```

Комментарий исходника

```
Start or stop a BLE scan on iOS and tvOS to pair Steam Controllers.

\param active true to start the scan, false to stop the scan.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900160"></a>

## SDL_SetHintWithPriority

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4798 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetHintWithPriority(const char * name,const char * value,SDL_HintPriority priority)
```

Комментарий исходника

```
Set a hint with a specific priority.

The priority controls the behavior when setting a hint that already has a
value. Hints will replace existing hints of their priority and lower.
Environment variables are considered to have override priority.

\param name the hint to set.
\param value the value of the hint variable.
\param priority the SDL_HintPriority level for the hint.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHint
\sa SDL_ResetHint
\sa SDL_SetHint
```

<a id="sym-1900161"></a>

## SDL_SetHint

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4820 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetHint(const char * name,const char * value)
```

Комментарий исходника

```
Set a hint with normal priority.

Hints will not be set if there is an existing override hint or environment
variable that takes precedence. You can use SDL_SetHintWithPriority() to
set the hint with override priority instead.

\param name the hint to set.
\param value the value of the hint variable.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHint
\sa SDL_ResetHint
\sa SDL_SetHintWithPriority
```

<a id="sym-1900162"></a>

## SDL_ResetHint

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4840 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ResetHint(const char * name)
```

Комментарий исходника

```
Reset a hint to the default value.

This will reset a hint to the value of the environment variable, or NULL if
the environment isn't set. Callbacks will be called normally with this
change.

\param name the hint to set.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetHint
\sa SDL_ResetHints
```

<a id="sym-1900163"></a>

## SDL_ResetHints

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4855 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ResetHints(void)
```

Комментарий исходника

```
Reset all hints to the default values.

This will reset all hints to the value of the associated environment
variable, or NULL if the environment isn't set. Callbacks will be called
normally with this change.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ResetHint
```

<a id="sym-1900164"></a>

## SDL_GetHint

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4870 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetHint(const char * name)
```

Комментарий исходника

```
Get the value of a hint.

\param name the hint to query.
\returns the string value of a hint or NULL if the hint isn't set.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetHint
\sa SDL_SetHintWithPriority
```

<a id="sym-1900165"></a>

## SDL_GetHintBoolean

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4887 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetHintBoolean(const char * name,bool default_value)
```

Комментарий исходника

```
Get the boolean value of a hint variable.

\param name the name of the hint to get the boolean value from.
\param default_value the value to return if the hint does not exist.
\returns the boolean value of a hint or the provided default value if the
         hint does not exist.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetHint
\sa SDL_SetHint
```

<a id="sym-1900166"></a>

## SDL_AddHintCallback

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4930 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_AddHintCallback(const char * name,SDL_HintCallback callback,void * userdata)
```

Комментарий исходника

```
Add a function to watch a particular hint.

The callback function is called _during_ this function, to provide it an
initial value, and again each time the hint's value changes.

\param name the hint to watch.
\param callback An SDL_HintCallback function that will be called when the
                hint value changes.
\param userdata a pointer to pass to the callback function.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_RemoveHintCallback
```

<a id="sym-1900167"></a>

## SDL_RemoveHintCallback

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_hints.h, строка 4946 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_RemoveHintCallback(const char * name,SDL_HintCallback callback,void * userdata)
```

Комментарий исходника

```
Remove a function watching a particular hint.

\param name the hint being watched.
\param callback an SDL_HintCallback function that will be called when the
                hint value changes.
\param userdata a pointer being passed to the callback function.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddHintCallback
```

<a id="sym-1900168"></a>

## SDL_Init

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 238 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_Init(SDL_InitFlags flags)
```

Комментарий исходника

```
Initialize the SDL library.

SDL_Init() simply forwards to calling SDL_InitSubSystem(). Therefore, the
two may be used interchangeably. Though for readability of your code
SDL_InitSubSystem() might be preferred.

The file I/O (for example: SDL_IOFromFile) and threading (SDL_CreateThread)
subsystems are initialized by default. Message boxes
(SDL_ShowSimpleMessageBox) also attempt to work without initializing the
video subsystem, in hopes of being useful in showing an error dialog when
SDL_Init fails. You must specifically initialize other subsystems if you
use them in your application.

Logging (such as SDL_Log) works without initialization, too.

`flags` may be any of the following OR'd together:

- `SDL_INIT_AUDIO`: audio subsystem; automatically initializes the events
  subsystem
- `SDL_INIT_VIDEO`: video subsystem; automatically initializes the events
  subsystem, should be initialized on the main thread.
- `SDL_INIT_JOYSTICK`: joystick subsystem; automatically initializes the
  events subsystem
- `SDL_INIT_HAPTIC`: haptic (force feedback) subsystem
- `SDL_INIT_GAMEPAD`: gamepad subsystem; automatically initializes the
  joystick subsystem
- `SDL_INIT_EVENTS`: events subsystem
- `SDL_INIT_SENSOR`: sensor subsystem; automatically initializes the events
  subsystem
- `SDL_INIT_CAMERA`: camera subsystem; automatically initializes the events
  subsystem

Subsystem initialization is ref-counted, you must call SDL_QuitSubSystem()
for each SDL_InitSubSystem() to correctly shutdown a subsystem manually (or
call SDL_Quit() to force shutdown). If a subsystem is already loaded then
this call will increase the ref-count and return.

Consider reporting some basic metadata about your application before
calling SDL_Init, using either SDL_SetAppMetadata() or
SDL_SetAppMetadataProperty().

\param flags subsystem initialization flags.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAppMetadata
\sa SDL_SetAppMetadataProperty
\sa SDL_InitSubSystem
\sa SDL_Quit
\sa SDL_SetMainReady
\sa SDL_WasInit
```

<a id="sym-1900169"></a>

## SDL_InitSubSystem

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 257 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_InitSubSystem(SDL_InitFlags flags)
```

Комментарий исходника

```
Compatibility function to initialize the SDL library.

This function and SDL_Init() are interchangeable.

\param flags any of the flags used by SDL_Init(); see SDL_Init for details.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Init
\sa SDL_Quit
\sa SDL_QuitSubSystem
```

<a id="sym-1900170"></a>

## SDL_QuitSubSystem

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 274 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_QuitSubSystem(SDL_InitFlags flags)
```

Комментарий исходника

```
Shut down specific SDL subsystems.

You still need to call SDL_Quit() even if you close all open subsystems
with SDL_QuitSubSystem().

\param flags any of the flags used by SDL_Init(); see SDL_Init for details.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_InitSubSystem
\sa SDL_Quit
```

<a id="sym-1900171"></a>

## SDL_WasInit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 290 · prototype

```
SDL_DECLSPEC SDL_InitFlags SDLCALL SDL_WasInit(SDL_InitFlags flags)
```

Комментарий исходника

```
Get a mask of the specified subsystems which are currently initialized.

\param flags any of the flags used by SDL_Init(); see SDL_Init for details.
\returns a mask of all initialized subsystems if `flags` is 0, otherwise it
         returns the initialization status of the specified subsystems.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_Init
\sa SDL_InitSubSystem
```

<a id="sym-1900172"></a>

## SDL_Quit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 310 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_Quit(void)
```

Комментарий исходника

```
Clean up all initialized subsystems.

You should call this function even if you have already shutdown each
initialized subsystem with SDL_QuitSubSystem(). It is safe to call this
function even in the case of errors in initialization.

You can use this function with atexit() to ensure that it is run when your
application is shutdown, but it is not wise to do this from a library or
other dynamically loaded code.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Init
\sa SDL_QuitSubSystem
```

<a id="sym-1900173"></a>

## SDL_IsMainThread

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 330 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsMainThread(void)
```

Комментарий исходника

```
Return whether this is the main thread.

On Apple platforms, the main thread is the thread that runs your program's
main() entry point. On other platforms, the main thread is the one that
calls SDL_Init(SDL_INIT_VIDEO), which should usually be the one that runs
your program's main() entry point. If you are using the main callbacks,
SDL_AppInit(), SDL_AppIterate(), and SDL_AppQuit() are all called on the
main thread.

\returns true if this thread is the main thread, or false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_RunOnMainThread
```

<a id="sym-1900174"></a>

## SDL_RunOnMainThread

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 367 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RunOnMainThread(SDL_MainThreadCallback callback,void * userdata,bool wait_complete)
```

Комментарий исходника

```
Call a function on the main thread during event processing.

If this is called on the main thread, the callback is executed immediately.
If this is called on another thread, this callback is queued for execution
on the main thread during event processing.

Be careful of deadlocks when using this functionality. You should not have
the main thread wait for the current thread while this function is being
called with `wait_complete` true.

\param callback the callback to call on the main thread.
\param userdata a pointer that is passed to `callback`.
\param wait_complete true to wait for the callback to complete, false to
                     return immediately.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_IsMainThread
```

<a id="sym-1900175"></a>

## SDL_SetAppMetadata

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 405 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAppMetadata(const char * appname,const char * appversion,const char * appidentifier)
```

Комментарий исходника

```
Specify basic metadata about your app.

You can optionally provide metadata about your app to SDL. This is not
required, but strongly encouraged.

There are several locations where SDL can make use of metadata (an "About"
box in the macOS menu bar, the name of the app can be shown on some audio
mixers, etc). Any piece of metadata can be left as NULL, if a specific
detail doesn't make sense for the app.

This function should be called as early as possible, before SDL_Init.
Multiple calls to this function are allowed, but various state might not
change once it has been set up with a previous call to this function.

Passing a NULL removes any previous metadata.

This is a simplified interface for the most important information. You can
supply significantly more detailed metadata with
SDL_SetAppMetadataProperty().

\param appname The name of the application ("My Game 2: Bad Guy's
               Revenge!").
\param appversion The version of the application ("1.0.0beta5" or a git
                  hash, or whatever makes sense).
\param appidentifier A unique string in reverse-domain format that
                     identifies this app ("com.example.mygame2").
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAppMetadataProperty
```

<a id="sym-1900176"></a>

## SDL_SetAppMetadataProperty

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 468 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetAppMetadataProperty(const char * name,const char * value)
```

Комментарий исходника

```
Specify metadata about your app through a set of properties.

You can optionally provide metadata about your app to SDL. This is not
required, but strongly encouraged.

There are several locations where SDL can make use of metadata (an "About"
box in the macOS menu bar, the name of the app can be shown on some audio
mixers, etc). Any piece of metadata can be left out, if a specific detail
doesn't make sense for the app.

This function should be called as early as possible, before SDL_Init.
Multiple calls to this function are allowed, but various state might not
change once it has been set up with a previous call to this function.

Once set, this metadata can be read using SDL_GetAppMetadataProperty().

These are the supported properties:

- `SDL_PROP_APP_METADATA_NAME_STRING`: The human-readable name of the
  application, like "My Game 2: Bad Guy's Revenge!". This will show up
  anywhere the OS shows the name of the application separately from window
  titles, such as volume control applets, etc. This defaults to "SDL
  Application".
- `SDL_PROP_APP_METADATA_VERSION_STRING`: The version of the app that is
  running; there are no rules on format, so "1.0.3beta2" and "April 22nd,
  2024" and a git hash are all valid options. This has no default.
- `SDL_PROP_APP_METADATA_IDENTIFIER_STRING`: A unique string that
  identifies this app. This must be in reverse-domain format, like
  "com.example.mygame2". This string is used by desktop compositors to
  identify and group windows together, as well as match applications with
  associated desktop settings and icons. If you plan to package your
  application in a container such as Flatpak, the app ID should match the
  name of your Flatpak container as well. This has no default.
- `SDL_PROP_APP_METADATA_CREATOR_STRING`: The human-readable name of the
  creator/developer/maker of this app, like "MojoWorkshop, LLC"
- `SDL_PROP_APP_METADATA_COPYRIGHT_STRING`: The human-readable copyright
  notice, like "Copyright (c) 2024 MojoWorkshop, LLC" or whatnot. Keep this
  to one line, don't paste a copy of a whole software license in here. This
  has no default.
- `SDL_PROP_APP_METADATA_URL_STRING`: A URL to the app on the web. Maybe a
  product page, or a storefront, or even a GitHub repository, for user's
  further information This has no default.
- `SDL_PROP_APP_METADATA_TYPE_STRING`: The type of application this is.
  Currently this string can be "game" for a video game, "mediaplayer" for a
  media player, or generically "application" if nothing else applies.
  Future versions of SDL might add new types. This defaults to
  "application".

\param name the name of the metadata property to set.
\param value the value of the property, or NULL to remove that property.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetAppMetadataProperty
\sa SDL_SetAppMetadata
```

<a id="sym-1900177"></a>

## SDL_GetAppMetadataProperty

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_init.h, строка 499 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetAppMetadataProperty(const char * name)
```

Комментарий исходника

```
Get metadata about your app.

This returns metadata previously set using SDL_SetAppMetadata() or
SDL_SetAppMetadataProperty(). See SDL_SetAppMetadataProperty() for the list
of available properties and their meanings.

\param name the name of the metadata property to get.
\returns the current value of the metadata property, or the default if it
         is not set, NULL for properties with no default.

\threadsafety It is safe to call this function from any thread, although
              the string returned is not protected and could potentially be
              freed if you call SDL_SetAppMetadataProperty() to set that
              property from another thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetAppMetadata
\sa SDL_SetAppMetadataProperty
```

<a id="sym-1900178"></a>

## _m_prefetch

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_intrin.h, строка 226 · function

```
void _m_prefetch(void * __P)
```

AST · строки 226–229

```
228 Вызывает __builtin_prefetch (__P, 0, 3 /* _MM_HINT_T0 */)
```

<a id="sym-1900179"></a>

## SDL_IOStreamInterface::Sint64

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 102 · prototype

```
SDL_IOStreamInterface::Sint64(SDLCALL * size)
```

Комментарий исходника

```
Return the number of bytes in this SDL_IOStream

 \return the total size of the data stream, or -1 on error.
```

<a id="sym-1900180"></a>

## SDL_IOStreamInterface::Sint64

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 110 · prototype

```
SDL_IOStreamInterface::Sint64(SDLCALL * seek)
```

Комментарий исходника

```
Seek to `offset` relative to `whence`, one of stdio's whence values:
 SDL_IO_SEEK_SET, SDL_IO_SEEK_CUR, SDL_IO_SEEK_END

 \return the final offset in the data stream, or -1 on error.
```

<a id="sym-1900181"></a>

## SDL_IOStreamInterface::size_t

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 122 · prototype

```
SDL_IOStreamInterface::size_t(SDLCALL * read)
```

Комментарий исходника

```
Read up to `size` bytes from the data stream to the area pointed
 at by `ptr`. `size` will always be > 0.

 On an incomplete read, you should set `*status` to a value from the
 SDL_IOStatus enum. You do not have to explicitly set this on
 a complete, successful read.

 \return the number of bytes read
```

<a id="sym-1900182"></a>

## SDL_IOStreamInterface::size_t

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 134 · prototype

```
SDL_IOStreamInterface::size_t(SDLCALL * write)
```

Комментарий исходника

```
Write exactly `size` bytes from the area pointed at by `ptr`
 to data stream. `size` will always be > 0.

 On an incomplete write, you should set `*status` to a value from the
 SDL_IOStatus enum. You do not have to explicitly set this on
 a complete, successful write.

 \return the number of bytes written
```

<a id="sym-1900183"></a>

## SDL_IOFromFile

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 278 · prototype

```
SDL_DECLSPEC SDL_IOStream * SDLCALL SDL_IOFromFile(const char * file,const char * mode)
```

Комментарий исходника

```
Use this function to create a new SDL_IOStream structure for reading from
and/or writing to a named file.

The `mode` string is treated roughly the same as in a call to the C
library's fopen(), even if SDL doesn't happen to use fopen() behind the
scenes.

Available `mode` strings:

- "r": Open a file for reading. The file must exist.
- "w": Create an empty file for writing. If a file with the same name
  already exists its content is erased and the file is treated as a new
  empty file.
- "wx": Create an empty file for writing. If a file with the same name
  already exists, the call fails.
- "a": Append to a file. Writing operations append data at the end of the
  file. The file is created if it does not exist.
- "r+": Open a file for update both reading and writing. The file must
  exist.
- "w+": Create an empty file for both reading and writing. If a file with
  the same name already exists its content is erased and the file is
  treated as a new empty file.
- "w+x": Create an empty file for both reading and writing. If a file with
  the same name already exists, the call fails.
- "a+": Open a file for reading and appending. All writing operations are
  performed at the end of the file, protecting the previous content to be
  overwritten. You can reposition (fseek, rewind) the internal pointer to
  anywhere in the file for reading, but writing operations will move it
  back to the end of file. The file is created if it does not exist.

**NOTE**: In order to open a file as a binary file, a "b" character has to
be included in the `mode` string. This additional "b" character can either
be appended at the end of the string (thus making the following compound
modes: "rb", "wb", "ab", "r+b", "w+b", "a+b") or be inserted between the
letter and the "+" sign for the mixed modes ("rb+", "wb+", "ab+").
Additional characters may follow the sequence, although they should have no
effect. For example, "t" is sometimes appended to make explicit the file is
a text file.

This function supports Unicode filenames, but they must be encoded in UTF-8
format, regardless of the underlying operating system.

In Android, SDL_IOFromFile() can be used to open content:// URIs. As a
fallback, SDL_IOFromFile() will transparently open a matching filename in
the app's `assets`.

Closing the SDL_IOStream will close SDL's internal file handle.

The following properties may be set at creation time by SDL:

- `SDL_PROP_IOSTREAM_WINDOWS_HANDLE_POINTER`: a pointer, that can be cast
  to a win32 `HANDLE`, that this SDL_IOStream is using to access the
  filesystem. If the program isn't running on Windows, or SDL used some
  other method to access the filesystem, this property will not be set.
- `SDL_PROP_IOSTREAM_STDIO_FILE_POINTER`: a pointer, that can be cast to a
  stdio `FILE *`, that this SDL_IOStream is using to access the filesystem.
  If SDL used some other method to access the filesystem, this property
  will not be set. PLEASE NOTE that if SDL is using a different C runtime
  than your app, trying to use this pointer will almost certainly result in
  a crash! This is mostly a problem on Windows; make sure you build SDL and
  your app with the same compiler and settings to avoid it.
- `SDL_PROP_IOSTREAM_FILE_DESCRIPTOR_NUMBER`: a file descriptor that this
  SDL_IOStream is using to access the filesystem.
- `SDL_PROP_IOSTREAM_ANDROID_AASSET_POINTER`: a pointer, that can be cast
  to an Android NDK `AAsset *`, that this SDL_IOStream is using to access
  the filesystem. If SDL used some other method to access the filesystem,
  this property will not be set.

\param file a UTF-8 string representing the filename to open.
\param mode an ASCII string representing the mode to be used for opening
            the file.
\returns a pointer to the SDL_IOStream structure that is created or NULL on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseIO
\sa SDL_FlushIO
\sa SDL_ReadIO
\sa SDL_SeekIO
\sa SDL_TellIO
\sa SDL_WriteIO
```

<a id="sym-1900184"></a>

## SDL_IOFromMem

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 330 · prototype

```
SDL_DECLSPEC SDL_IOStream * SDLCALL SDL_IOFromMem(void * mem,size_t size)
```

Комментарий исходника

```
Use this function to prepare a read-write memory buffer for use with
SDL_IOStream.

This function sets up an SDL_IOStream struct based on a memory area of a
certain size, for both read and write access.

This memory buffer is not copied by the SDL_IOStream; the pointer you
provide must remain valid until you close the stream.

If you need to make sure the SDL_IOStream never writes to the memory
buffer, you should use SDL_IOFromConstMem() with a read-only buffer of
memory instead.

The following properties will be set at creation time by SDL:

- `SDL_PROP_IOSTREAM_MEMORY_POINTER`: this will be the `mem` parameter that
  was passed to this function.
- `SDL_PROP_IOSTREAM_MEMORY_SIZE_NUMBER`: this will be the `size` parameter
  that was passed to this function.

Additionally, the following properties are recognized:

- `SDL_PROP_IOSTREAM_MEMORY_FREE_FUNC_POINTER`: if this property is set to
  a non-NULL value it will be interpreted as a function of SDL_free_func
  type and called with the passed `mem` pointer when closing the stream. By
  default it is unset, i.e., the memory will not be freed.

\param mem a pointer to a buffer to feed an SDL_IOStream stream.
\param size the buffer size, in bytes.
\returns a pointer to a new SDL_IOStream structure or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_IOFromConstMem
\sa SDL_CloseIO
\sa SDL_FlushIO
\sa SDL_ReadIO
\sa SDL_SeekIO
\sa SDL_TellIO
\sa SDL_WriteIO
```

<a id="sym-1900185"></a>

## SDL_IOFromConstMem

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 381 · prototype

```
SDL_DECLSPEC SDL_IOStream * SDLCALL SDL_IOFromConstMem(const void * mem,size_t size)
```

Комментарий исходника

```
Use this function to prepare a read-only memory buffer for use with
SDL_IOStream.

This function sets up an SDL_IOStream struct based on a memory area of a
certain size. It assumes the memory area is not writable.

Attempting to write to this SDL_IOStream stream will report an error
without writing to the memory buffer.

This memory buffer is not copied by the SDL_IOStream; the pointer you
provide must remain valid until you close the stream.

If you need to write to a memory buffer, you should use SDL_IOFromMem()
with a writable buffer of memory instead.

The following properties will be set at creation time by SDL:

- `SDL_PROP_IOSTREAM_MEMORY_POINTER`: this will be the `mem` parameter that
  was passed to this function.
- `SDL_PROP_IOSTREAM_MEMORY_SIZE_NUMBER`: this will be the `size` parameter
  that was passed to this function.

Additionally, the following properties are recognized:

- `SDL_PROP_IOSTREAM_MEMORY_FREE_FUNC_POINTER`: if this property is set to
  a non-NULL value it will be interpreted as a function of SDL_free_func
  type and called with the passed `mem` pointer when closing the stream. By
  default it is unset, i.e., the memory will not be freed.

\param mem a pointer to a read-only buffer to feed an SDL_IOStream stream.
\param size the buffer size, in bytes.
\returns a pointer to a new SDL_IOStream structure or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_IOFromMem
\sa SDL_CloseIO
\sa SDL_ReadIO
\sa SDL_SeekIO
\sa SDL_TellIO
```

<a id="sym-1900186"></a>

## SDL_IOFromDynamicMem

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 411 · prototype

```
SDL_DECLSPEC SDL_IOStream * SDLCALL SDL_IOFromDynamicMem(void)
```

Комментарий исходника

```
Use this function to create an SDL_IOStream that is backed by dynamically
allocated memory.

This supports the following properties to provide access to the memory and
control over allocations:

- `SDL_PROP_IOSTREAM_DYNAMIC_MEMORY_POINTER`: a pointer to the internal
  memory of the stream. This can be set to NULL to transfer ownership of
  the memory to the application, which should free the memory with
  SDL_free(). If this is done, the next operation on the stream must be
  SDL_CloseIO().
- `SDL_PROP_IOSTREAM_DYNAMIC_CHUNKSIZE_NUMBER`: memory will be allocated in
  multiples of this size, defaulting to 1024.

\returns a pointer to a new SDL_IOStream structure or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseIO
\sa SDL_ReadIO
\sa SDL_SeekIO
\sa SDL_TellIO
\sa SDL_WriteIO
```

<a id="sym-1900187"></a>

## SDL_OpenIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 446 · prototype

```
SDL_DECLSPEC SDL_IOStream * SDLCALL SDL_OpenIO(const SDL_IOStreamInterface * iface,void * userdata)
```

Комментарий исходника

```
Create a custom SDL_IOStream.

Applications do not need to use this function unless they are providing
their own SDL_IOStream implementation. If you just need an SDL_IOStream to
read/write a common data source, you should use the built-in
implementations in SDL, like SDL_IOFromFile() or SDL_IOFromMem(), etc.

This function makes a copy of `iface` and the caller does not need to keep
it around after this call.

\param iface the interface that implements this SDL_IOStream, initialized
             using SDL_INIT_INTERFACE().
\param userdata the pointer that will be passed to the interface functions.
\returns a pointer to the allocated memory on success or NULL on failure;
         call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseIO
\sa SDL_INIT_INTERFACE
\sa SDL_IOFromConstMem
\sa SDL_IOFromFile
\sa SDL_IOFromMem
```

<a id="sym-1900188"></a>

## SDL_CloseIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 478 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CloseIO(SDL_IOStream * context)
```

Комментарий исходника

```
Close and free an allocated SDL_IOStream structure.

SDL_CloseIO() closes and cleans up the SDL_IOStream stream. It releases any
resources used by the stream and frees the SDL_IOStream itself. This
returns true on success, or false if the stream failed to flush to its
output (e.g. to disk).

Note that if this fails to flush the stream for any reason, this function
reports an error, but the SDL_IOStream is still invalid once this function
returns.

This call flushes any buffered writes to the operating system, but there
are no guarantees that those writes have gone to physical media; they might
be in the OS's file cache, waiting to go to disk later. If it's absolutely
crucial that writes go to disk immediately, so they are definitely stored
even if the power fails before the file cache would have caught up, one
should call SDL_FlushIO() before closing. Note that flushing takes time and
makes the system and your app operate less efficiently, so do so sparingly.

\param context SDL_IOStream structure to close.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenIO
```

<a id="sym-1900189"></a>

## SDL_GetIOProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 491 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_GetIOProperties(SDL_IOStream * context)
```

Комментарий исходника

```
Get the properties associated with an SDL_IOStream.

\param context a pointer to an SDL_IOStream structure.
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900190"></a>

## SDL_GetIOStatus

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 511 · prototype

```
SDL_DECLSPEC SDL_IOStatus SDLCALL SDL_GetIOStatus(SDL_IOStream * context)
```

Комментарий исходника

```
Query the stream status of an SDL_IOStream.

This information can be useful to decide if a short read or write was due
to an error, an EOF, or a non-blocking operation that isn't yet ready to
complete.

An SDL_IOStream's status is only expected to change after a SDL_ReadIO or
SDL_WriteIO call; don't expect it to change if you just call this query
function in a tight loop.

\param context the SDL_IOStream to query.
\returns an SDL_IOStatus enum with the current state.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900191"></a>

## SDL_GetIOSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 525 · prototype

```
SDL_DECLSPEC Sint64 SDLCALL SDL_GetIOSize(SDL_IOStream * context)
```

Комментарий исходника

```
Use this function to get the size of the data stream in an SDL_IOStream.

\param context the SDL_IOStream to get the size of the data stream from.
\returns the size of the data stream in the SDL_IOStream on success or a
         negative error code on failure; call SDL_GetError() for more
         information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900192"></a>

## SDL_SeekIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 554 · prototype

```
SDL_DECLSPEC Sint64 SDLCALL SDL_SeekIO(SDL_IOStream * context,Sint64 offset,SDL_IOWhence whence)
```

Комментарий исходника

```
Seek within an SDL_IOStream data stream.

This function seeks to byte `offset`, relative to `whence`.

`whence` may be any of the following values:

- `SDL_IO_SEEK_SET`: seek from the beginning of data
- `SDL_IO_SEEK_CUR`: seek relative to current read point
- `SDL_IO_SEEK_END`: seek relative to the end of data

If this stream can not seek, it will return -1.

\param context a pointer to an SDL_IOStream structure.
\param offset an offset in bytes, relative to `whence` location; can be
              negative.
\param whence any of `SDL_IO_SEEK_SET`, `SDL_IO_SEEK_CUR`,
              `SDL_IO_SEEK_END`.
\returns the final offset in the data stream after the seek or -1 on
         failure; call SDL_GetError() for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_TellIO
```

<a id="sym-1900193"></a>

## SDL_TellIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 574 · prototype

```
SDL_DECLSPEC Sint64 SDLCALL SDL_TellIO(SDL_IOStream * context)
```

Комментарий исходника

```
Determine the current read/write offset in an SDL_IOStream data stream.

SDL_TellIO is actually a wrapper function that calls the SDL_IOStream's
`seek` method, with an offset of 0 bytes from `SDL_IO_SEEK_CUR`, to
simplify application development.

\param context an SDL_IOStream data stream object from which to get the
               current offset.
\returns the current offset in the stream, or -1 if the information can not
         be determined.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_SeekIO
```

<a id="sym-1900194"></a>

## SDL_ReadIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 604 · prototype

```
SDL_DECLSPEC size_t SDLCALL SDL_ReadIO(SDL_IOStream * context,void * ptr,size_t size)
```

Комментарий исходника

```
Read from a data source.

This function reads up `size` bytes from the data source to the area
pointed at by `ptr`. This function may read less bytes than requested.

This function will return zero when the data stream is completely read, and
SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If zero is returned and
the stream is not at EOF, SDL_GetIOStatus() will return a different error
value and SDL_GetError() will offer a human-readable message.

A request for zero bytes on a valid stream will return zero immediately
without accessing the stream, so the stream status (EOF, err, etc) will not
change.

\param context a pointer to an SDL_IOStream structure.
\param ptr a pointer to a buffer to read data into.
\param size the number of bytes to read from the data source.
\returns the number of bytes read, or 0 on end of file or other failure;
         call SDL_GetError() for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_WriteIO
\sa SDL_GetIOStatus
```

<a id="sym-1900195"></a>

## SDL_WriteIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 640 · prototype

```
SDL_DECLSPEC size_t SDLCALL SDL_WriteIO(SDL_IOStream * context,const void * ptr,size_t size)
```

Комментарий исходника

```
Write to an SDL_IOStream data stream.

This function writes exactly `size` bytes from the area pointed at by `ptr`
to the stream. If this fails for any reason, it'll return less than `size`
to demonstrate how far the write progressed. On success, it returns `size`.

On error, this function still attempts to write as much as possible, so it
might return a positive value less than the requested write size.

The caller can use SDL_GetIOStatus() to determine if the problem is
recoverable, such as a non-blocking write that can simply be retried later,
or a fatal error.

A request for zero bytes on a valid stream will return zero immediately
without accessing the stream, so the stream status (EOF, err, etc) will not
change.

\param context a pointer to an SDL_IOStream structure.
\param ptr a pointer to a buffer containing data to write.
\param size the number of bytes to write.
\returns the number of bytes written, which will be less than `size` on
         failure; call SDL_GetError() for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_IOprintf
\sa SDL_ReadIO
\sa SDL_SeekIO
\sa SDL_FlushIO
\sa SDL_GetIOStatus
```

<a id="sym-1900196"></a>

## SDL_IOprintf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 661 · prototype

```
SDL_DECLSPEC size_t SDLCALL SDL_IOprintf(SDL_IOStream * context,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Print to an SDL_IOStream data stream.

This function does formatted printing to the stream.

\param context a pointer to an SDL_IOStream structure.
\param fmt a printf() style format string.
\param ... additional parameters matching % tokens in the `fmt` string, if
           any.
\returns the number of bytes written or 0 on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_IOvprintf
\sa SDL_WriteIO
```

<a id="sym-1900197"></a>

## SDL_IOvprintf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 681 · prototype

```
SDL_DECLSPEC size_t SDLCALL SDL_IOvprintf(SDL_IOStream * context,SDL_PRINTF_FORMAT_STRING const char * fmt,va_list ap)
```

Комментарий исходника

```
Print to an SDL_IOStream data stream.

This function does formatted printing to the stream.

\param context a pointer to an SDL_IOStream structure.
\param fmt a printf() style format string.
\param ap a variable argument list.
\returns the number of bytes written or 0 on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_IOprintf
\sa SDL_WriteIO
```

<a id="sym-1900198"></a>

## SDL_FlushIO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 701 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_FlushIO(SDL_IOStream * context)
```

Комментарий исходника

```
Flush any buffered data in the stream.

This function makes sure that any buffered data is written to the stream.
Normally this isn't necessary but if the stream is a pipe or socket it
guarantees that any pending data is sent.

\param context SDL_IOStream structure to flush.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenIO
\sa SDL_WriteIO
```

<a id="sym-1900199"></a>

## SDL_LoadFile_IO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 727 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_LoadFile_IO(SDL_IOStream * src,size_t * datasize,bool closeio)
```

Комментарий исходника

```
Load all the data from an SDL data stream.

The data is allocated with a zero byte at the end (null terminated) for
convenience. This extra byte is not included in the value reported via
`datasize`.

The data should be freed with SDL_free().

\param src the SDL_IOStream to read all available data from.
\param datasize a pointer filled in with the number of bytes read, may be
                NULL.
\param closeio if true, calls SDL_CloseIO() on `src` before returning, even
               in the case of an error.
\returns the data or NULL on failure; call SDL_GetError() for more
         information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_LoadFile
\sa SDL_SaveFile_IO
```

<a id="sym-1900200"></a>

## SDL_LoadFile

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 750 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_LoadFile(const char * file,size_t * datasize)
```

Комментарий исходника

```
Load all the data from a file path.

The data is allocated with a zero byte at the end (null terminated) for
convenience. This extra byte is not included in the value reported via
`datasize`.

The data should be freed with SDL_free().

\param file the path to read all available data from.
\param datasize if not NULL, will store the number of bytes read.
\returns the data or NULL on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LoadFile_IO
\sa SDL_SaveFile
```

<a id="sym-1900201"></a>

## SDL_SaveFile_IO

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 771 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SaveFile_IO(SDL_IOStream * src,const void * data,size_t datasize,bool closeio)
```

Комментарий исходника

```
Save all the data into an SDL data stream.

\param src the SDL_IOStream to write all data to.
\param data the data to be written. If datasize is 0, may be NULL or a
            invalid pointer.
\param datasize the number of bytes to be written.
\param closeio if true, calls SDL_CloseIO() on `src` before returning, even
               in the case of an error.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.

\sa SDL_SaveFile
\sa SDL_LoadFile_IO
```

<a id="sym-1900202"></a>

## SDL_SaveFile

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 790 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SaveFile(const char * file,const void * data,size_t datasize)
```

Комментарий исходника

```
Save all the data into a file path.

\param file the path to write all available data into.
\param data the data to be written. If datasize is 0, may be NULL or a
            invalid pointer.
\param datasize the number of bytes to be written.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SaveFile_IO
\sa SDL_LoadFile
```

<a id="sym-1900203"></a>

## SDL_ReadU8

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 816 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU8(SDL_IOStream * src,Uint8 * value)
```

Комментарий исходника

```
Use this function to read a byte from an SDL_IOStream.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the SDL_IOStream to read from.
\param value a pointer filled in with the data read.
\returns true on success or false on failure or EOF; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900204"></a>

## SDL_ReadS8

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 835 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS8(SDL_IOStream * src,Sint8 * value)
```

Комментарий исходника

```
Use this function to read a signed byte from an SDL_IOStream.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the SDL_IOStream to read from.
\param value a pointer filled in with the data read.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900205"></a>

## SDL_ReadU16LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 858 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU16LE(SDL_IOStream * src,Uint16 * value)
```

Комментарий исходника

```
Use this function to read 16 bits of little-endian data from an
SDL_IOStream and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900206"></a>

## SDL_ReadS16LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 881 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS16LE(SDL_IOStream * src,Sint16 * value)
```

Комментарий исходника

```
Use this function to read 16 bits of little-endian data from an
SDL_IOStream and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900207"></a>

## SDL_ReadU16BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 904 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU16BE(SDL_IOStream * src,Uint16 * value)
```

Комментарий исходника

```
Use this function to read 16 bits of big-endian data from an SDL_IOStream
and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900208"></a>

## SDL_ReadS16BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 927 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS16BE(SDL_IOStream * src,Sint16 * value)
```

Комментарий исходника

```
Use this function to read 16 bits of big-endian data from an SDL_IOStream
and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900209"></a>

## SDL_ReadU32LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 950 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU32LE(SDL_IOStream * src,Uint32 * value)
```

Комментарий исходника

```
Use this function to read 32 bits of little-endian data from an
SDL_IOStream and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900210"></a>

## SDL_ReadS32LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 973 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS32LE(SDL_IOStream * src,Sint32 * value)
```

Комментарий исходника

```
Use this function to read 32 bits of little-endian data from an
SDL_IOStream and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900211"></a>

## SDL_ReadU32BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 996 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU32BE(SDL_IOStream * src,Uint32 * value)
```

Комментарий исходника

```
Use this function to read 32 bits of big-endian data from an SDL_IOStream
and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900212"></a>

## SDL_ReadS32BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1019 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS32BE(SDL_IOStream * src,Sint32 * value)
```

Комментарий исходника

```
Use this function to read 32 bits of big-endian data from an SDL_IOStream
and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900213"></a>

## SDL_ReadU64LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1042 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU64LE(SDL_IOStream * src,Uint64 * value)
```

Комментарий исходника

```
Use this function to read 64 bits of little-endian data from an
SDL_IOStream and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900214"></a>

## SDL_ReadS64LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1065 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS64LE(SDL_IOStream * src,Sint64 * value)
```

Комментарий исходника

```
Use this function to read 64 bits of little-endian data from an
SDL_IOStream and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900215"></a>

## SDL_ReadU64BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1088 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadU64BE(SDL_IOStream * src,Uint64 * value)
```

Комментарий исходника

```
Use this function to read 64 bits of big-endian data from an SDL_IOStream
and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900216"></a>

## SDL_ReadS64BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1111 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ReadS64BE(SDL_IOStream * src,Sint64 * value)
```

Комментарий исходника

```
Use this function to read 64 bits of big-endian data from an SDL_IOStream
and return in native format.

SDL byteswaps the data only if necessary, so the data returned will be in
the native byte order.

This function will return false when the data stream is completely read,
and SDL_GetIOStatus() will return SDL_IO_STATUS_EOF. If false is returned
and the stream is not at EOF, SDL_GetIOStatus() will return a different
error value and SDL_GetError() will offer a human-readable message.

\param src the stream from which to read data.
\param value a pointer filled in with the data read.
\returns true on successful read or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900217"></a>

## SDL_WriteU8

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1133 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU8(SDL_IOStream * dst,Uint8 value)
```

Комментарий исходника

```
Use this function to write a byte to an SDL_IOStream.

\param dst the SDL_IOStream to write to.
\param value the byte value to write.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900218"></a>

## SDL_WriteS8

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1147 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS8(SDL_IOStream * dst,Sint8 value)
```

Комментарий исходника

```
Use this function to write a signed byte to an SDL_IOStream.

\param dst the SDL_IOStream to write to.
\param value the byte value to write.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900219"></a>

## SDL_WriteU16LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1166 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU16LE(SDL_IOStream * dst,Uint16 value)
```

Комментарий исходника

```
Use this function to write 16 bits in native format to an SDL_IOStream as
little-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in little-endian
format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900220"></a>

## SDL_WriteS16LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1185 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS16LE(SDL_IOStream * dst,Sint16 value)
```

Комментарий исходника

```
Use this function to write 16 bits in native format to an SDL_IOStream as
little-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in little-endian
format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900221"></a>

## SDL_WriteU16BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1203 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU16BE(SDL_IOStream * dst,Uint16 value)
```

Комментарий исходника

```
Use this function to write 16 bits in native format to an SDL_IOStream as
big-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in big-endian format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900222"></a>

## SDL_WriteS16BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1221 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS16BE(SDL_IOStream * dst,Sint16 value)
```

Комментарий исходника

```
Use this function to write 16 bits in native format to an SDL_IOStream as
big-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in big-endian format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900223"></a>

## SDL_WriteU32LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1240 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU32LE(SDL_IOStream * dst,Uint32 value)
```

Комментарий исходника

```
Use this function to write 32 bits in native format to an SDL_IOStream as
little-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in little-endian
format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900224"></a>

## SDL_WriteS32LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1259 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS32LE(SDL_IOStream * dst,Sint32 value)
```

Комментарий исходника

```
Use this function to write 32 bits in native format to an SDL_IOStream as
little-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in little-endian
format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900225"></a>

## SDL_WriteU32BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1277 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU32BE(SDL_IOStream * dst,Uint32 value)
```

Комментарий исходника

```
Use this function to write 32 bits in native format to an SDL_IOStream as
big-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in big-endian format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900226"></a>

## SDL_WriteS32BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1295 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS32BE(SDL_IOStream * dst,Sint32 value)
```

Комментарий исходника

```
Use this function to write 32 bits in native format to an SDL_IOStream as
big-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in big-endian format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900227"></a>

## SDL_WriteU64LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1314 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU64LE(SDL_IOStream * dst,Uint64 value)
```

Комментарий исходника

```
Use this function to write 64 bits in native format to an SDL_IOStream as
little-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in little-endian
format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900228"></a>

## SDL_WriteS64LE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1333 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS64LE(SDL_IOStream * dst,Sint64 value)
```

Комментарий исходника

```
Use this function to write 64 bits in native format to an SDL_IOStream as
little-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in little-endian
format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900229"></a>

## SDL_WriteU64BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1351 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteU64BE(SDL_IOStream * dst,Uint64 value)
```

Комментарий исходника

```
Use this function to write 64 bits in native format to an SDL_IOStream as
big-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in big-endian format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900230"></a>

## SDL_WriteS64BE

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_iostream.h, строка 1369 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WriteS64BE(SDL_IOStream * dst,Sint64 value)
```

Комментарий исходника

```
Use this function to write 64 bits in native format to an SDL_IOStream as
big-endian data.

SDL byteswaps the data only if necessary, so the application always
specifies native format, and the data written will be in big-endian format.

\param dst the stream to which data will be written.
\param value the data to be written, in native format.
\returns true on successful write or false on failure; call SDL_GetError()
         for more information.

\threadsafety Do not use the same SDL_IOStream from two threads at once.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900231"></a>

## SDL_LockJoysticks

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 189 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LockJoysticks(void)
```

Комментарий исходника

```
Locking for atomic access to the joystick API.

The SDL joystick functions are thread-safe, however you can lock the
joysticks while processing to guarantee that the joystick list won't change
and joystick and gamepad events will not be delivered.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900232"></a>

## SDL_UnlockJoysticks

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 199 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnlockJoysticks(void)
```

Комментарий исходника

```
Unlocking for atomic access to the joystick API.

\threadsafety This should be called from the same thread that called
              SDL_LockJoysticks().

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900233"></a>

## SDL_HasJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 212 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasJoystick(void)
```

Комментарий исходника

```
Return whether a joystick is currently connected.

\returns true if a joystick is connected, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoysticks
```

<a id="sym-1900234"></a>

## SDL_GetJoysticks

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 230 · prototype

```
SDL_DECLSPEC SDL_JoystickID * SDLCALL SDL_GetJoysticks(int * count)
```

Комментарий исходника

```
Get a list of currently connected joysticks.

\param count a pointer filled in with the number of joysticks returned, may
             be NULL.
\returns a 0 terminated array of joystick instance IDs or NULL on failure;
         call SDL_GetError() for more information. This should be freed
         with SDL_free() when it is no longer needed.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasJoystick
\sa SDL_OpenJoystick
```

<a id="sym-1900235"></a>

## SDL_GetJoystickNameForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 248 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetJoystickNameForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the implementation dependent name of a joystick.

This can be called before any joysticks are opened.

\param instance_id the joystick instance ID.
\returns the name of the selected joystick. If no name can be found, this
         function returns NULL; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickName
\sa SDL_GetJoysticks
```

<a id="sym-1900236"></a>

## SDL_GetJoystickPathForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 266 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetJoystickPathForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the implementation dependent path of a joystick.

This can be called before any joysticks are opened.

\param instance_id the joystick instance ID.
\returns the path of the selected joystick. If no path can be found, this
         function returns NULL; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickPath
\sa SDL_GetJoysticks
```

<a id="sym-1900237"></a>

## SDL_GetJoystickPlayerIndexForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 283 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetJoystickPlayerIndexForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the player index of a joystick.

This can be called before any joysticks are opened.

\param instance_id the joystick instance ID.
\returns the player index of a joystick, or -1 if it's not available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickPlayerIndex
\sa SDL_GetJoysticks
```

<a id="sym-1900238"></a>

## SDL_GetJoystickGUIDForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 301 · prototype

```
SDL_DECLSPEC SDL_GUID SDLCALL SDL_GetJoystickGUIDForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the implementation-dependent GUID of a joystick.

This can be called before any joysticks are opened.

\param instance_id the joystick instance ID.
\returns the GUID of the selected joystick. If called with an invalid
         instance_id, this function returns a zero GUID.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickGUID
\sa SDL_GUIDToString
```

<a id="sym-1900239"></a>

## SDL_GetJoystickVendorForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 320 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickVendorForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the USB vendor ID of a joystick, if available.

This can be called before any joysticks are opened. If the vendor ID isn't
available this function returns 0.

\param instance_id the joystick instance ID.
\returns the USB vendor ID of the selected joystick. If called with an
         invalid instance_id, this function returns 0.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickVendor
\sa SDL_GetJoysticks
```

<a id="sym-1900240"></a>

## SDL_GetJoystickProductForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 339 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickProductForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the USB product ID of a joystick, if available.

This can be called before any joysticks are opened. If the product ID isn't
available this function returns 0.

\param instance_id the joystick instance ID.
\returns the USB product ID of the selected joystick. If called with an
         invalid instance_id, this function returns 0.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickProduct
\sa SDL_GetJoysticks
```

<a id="sym-1900241"></a>

## SDL_GetJoystickProductVersionForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 358 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickProductVersionForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the product version of a joystick, if available.

This can be called before any joysticks are opened. If the product version
isn't available this function returns 0.

\param instance_id the joystick instance ID.
\returns the product version of the selected joystick. If called with an
         invalid instance_id, this function returns 0.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickProductVersion
\sa SDL_GetJoysticks
```

<a id="sym-1900242"></a>

## SDL_GetJoystickTypeForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 377 · prototype

```
SDL_DECLSPEC SDL_JoystickType SDLCALL SDL_GetJoystickTypeForID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the type of a joystick, if available.

This can be called before any joysticks are opened.

\param instance_id the joystick instance ID.
\returns the SDL_JoystickType of the selected joystick. If called with an
         invalid instance_id, this function returns
         `SDL_JOYSTICK_TYPE_UNKNOWN`.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickType
\sa SDL_GetJoysticks
```

<a id="sym-1900243"></a>

## SDL_OpenJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 395 · prototype

```
SDL_DECLSPEC SDL_Joystick * SDLCALL SDL_OpenJoystick(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Open a joystick for use.

The joystick subsystem must be initialized before a joystick can be opened
for use.

\param instance_id the joystick instance ID.
\returns a joystick identifier or NULL on failure; call SDL_GetError() for
         more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CloseJoystick
```

<a id="sym-1900244"></a>

## SDL_GetJoystickFromID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 408 · prototype

```
SDL_DECLSPEC SDL_Joystick * SDLCALL SDL_GetJoystickFromID(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Get the SDL_Joystick associated with an instance ID, if it has been opened.

\param instance_id the instance ID to get the SDL_Joystick for.
\returns an SDL_Joystick on success or NULL on failure or if it hasn't been
         opened yet; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900245"></a>

## SDL_GetJoystickFromPlayerIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 424 · prototype

```
SDL_DECLSPEC SDL_Joystick * SDLCALL SDL_GetJoystickFromPlayerIndex(int player_index)
```

Комментарий исходника

```
Get the SDL_Joystick associated with a player index.

\param player_index the player index to get the SDL_Joystick for.
\returns an SDL_Joystick on success or NULL on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickPlayerIndex
\sa SDL_SetJoystickPlayerIndex
```

<a id="sym-1900246"></a>

## SDL_AttachVirtualJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 539 · prototype

```
SDL_DECLSPEC SDL_JoystickID SDLCALL SDL_AttachVirtualJoystick(const SDL_VirtualJoystickDesc * desc)
```

Комментарий исходника

```
Attach a new virtual joystick.

Apps can create virtual joysticks, that exist without hardware directly
backing them, and have program-supplied inputs. Once attached, a virtual
joystick looks like any other joystick that SDL can access. These can be
used to make other things look like joysticks, or provide pre-recorded
input, etc.

Once attached, the app can send joystick inputs to the new virtual joystick
using SDL_SetJoystickVirtualAxis(), etc.

When no longer needed, the virtual joystick can be removed by calling
SDL_DetachVirtualJoystick().

\param desc joystick description, initialized using SDL_INIT_INTERFACE().
\returns the joystick instance ID, or 0 on failure; call SDL_GetError() for
         more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_DetachVirtualJoystick
\sa SDL_SetJoystickVirtualAxis
\sa SDL_SetJoystickVirtualButton
\sa SDL_SetJoystickVirtualBall
\sa SDL_SetJoystickVirtualHat
\sa SDL_SetJoystickVirtualTouchpad
\sa SDL_SetJoystickVirtualSensorData
```

<a id="sym-1900247"></a>

## SDL_DetachVirtualJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 555 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_DetachVirtualJoystick(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Detach a virtual joystick.

\param instance_id the joystick instance ID, previously returned from
                   SDL_AttachVirtualJoystick().
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AttachVirtualJoystick
```

<a id="sym-1900248"></a>

## SDL_IsJoystickVirtual

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 567 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_IsJoystickVirtual(SDL_JoystickID instance_id)
```

Комментарий исходника

```
Query whether or not a joystick is virtual.

\param instance_id the joystick instance ID.
\returns true if the joystick is virtual, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900249"></a>

## SDL_SetJoystickVirtualAxis

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 598 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickVirtualAxis(SDL_Joystick * joystick,int axis,Sint16 value)
```

Комментарий исходника

```
Set the state of an axis on an opened virtual joystick.

Please note that values set here will not be applied until the next call to
SDL_UpdateJoysticks, which can either be called directly, or can be called
indirectly through various other SDL APIs, including, but not limited to
the following: SDL_PollEvent, SDL_PumpEvents, SDL_WaitEventTimeout,
SDL_WaitEvent.

Note that when sending trigger axes, you should scale the value to the full
range of Sint16. For example, a trigger at rest would have the value of
`SDL_JOYSTICK_AXIS_MIN`.

\param joystick the virtual joystick on which to set state.
\param axis the index of the axis on the virtual joystick to update.
\param value the new value for the specified axis.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickVirtualButton
\sa SDL_SetJoystickVirtualBall
\sa SDL_SetJoystickVirtualHat
\sa SDL_SetJoystickVirtualTouchpad
\sa SDL_SetJoystickVirtualSensorData
```

<a id="sym-1900250"></a>

## SDL_SetJoystickVirtualBall

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 626 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickVirtualBall(SDL_Joystick * joystick,int ball,Sint16 xrel,Sint16 yrel)
```

Комментарий исходника

```
Generate ball motion on an opened virtual joystick.

Please note that values set here will not be applied until the next call to
SDL_UpdateJoysticks, which can either be called directly, or can be called
indirectly through various other SDL APIs, including, but not limited to
the following: SDL_PollEvent, SDL_PumpEvents, SDL_WaitEventTimeout,
SDL_WaitEvent.

\param joystick the virtual joystick on which to set state.
\param ball the index of the ball on the virtual joystick to update.
\param xrel the relative motion on the X axis.
\param yrel the relative motion on the Y axis.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickVirtualAxis
\sa SDL_SetJoystickVirtualButton
\sa SDL_SetJoystickVirtualHat
\sa SDL_SetJoystickVirtualTouchpad
\sa SDL_SetJoystickVirtualSensorData
```

<a id="sym-1900251"></a>

## SDL_SetJoystickVirtualButton

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 653 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickVirtualButton(SDL_Joystick * joystick,int button,bool down)
```

Комментарий исходника

```
Set the state of a button on an opened virtual joystick.

Please note that values set here will not be applied until the next call to
SDL_UpdateJoysticks, which can either be called directly, or can be called
indirectly through various other SDL APIs, including, but not limited to
the following: SDL_PollEvent, SDL_PumpEvents, SDL_WaitEventTimeout,
SDL_WaitEvent.

\param joystick the virtual joystick on which to set state.
\param button the index of the button on the virtual joystick to update.
\param down true if the button is pressed, false otherwise.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickVirtualAxis
\sa SDL_SetJoystickVirtualBall
\sa SDL_SetJoystickVirtualHat
\sa SDL_SetJoystickVirtualTouchpad
\sa SDL_SetJoystickVirtualSensorData
```

<a id="sym-1900252"></a>

## SDL_SetJoystickVirtualHat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 680 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickVirtualHat(SDL_Joystick * joystick,int hat,Uint8 value)
```

Комментарий исходника

```
Set the state of a hat on an opened virtual joystick.

Please note that values set here will not be applied until the next call to
SDL_UpdateJoysticks, which can either be called directly, or can be called
indirectly through various other SDL APIs, including, but not limited to
the following: SDL_PollEvent, SDL_PumpEvents, SDL_WaitEventTimeout,
SDL_WaitEvent.

\param joystick the virtual joystick on which to set state.
\param hat the index of the hat on the virtual joystick to update.
\param value the new value for the specified hat.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickVirtualAxis
\sa SDL_SetJoystickVirtualButton
\sa SDL_SetJoystickVirtualBall
\sa SDL_SetJoystickVirtualTouchpad
\sa SDL_SetJoystickVirtualSensorData
```

<a id="sym-1900253"></a>

## SDL_SetJoystickVirtualTouchpad

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 714 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickVirtualTouchpad(SDL_Joystick * joystick,int touchpad,int finger,bool down,float x,float y,float pressure)
```

Комментарий исходника

```
Set touchpad finger state on an opened virtual joystick.

Please note that values set here will not be applied until the next call to
SDL_UpdateJoysticks, which can either be called directly, or can be called
indirectly through various other SDL APIs, including, but not limited to
the following: SDL_PollEvent, SDL_PumpEvents, SDL_WaitEventTimeout,
SDL_WaitEvent.

\param joystick the virtual joystick on which to set state.
\param touchpad the index of the touchpad on the virtual joystick to
                update.
\param finger the index of the finger on the touchpad to set.
\param down true if the finger is pressed, false if the finger is released.
\param x the x coordinate of the finger on the touchpad, normalized 0 to 1,
         with the origin in the upper left.
\param y the y coordinate of the finger on the touchpad, normalized 0 to 1,
         with the origin in the upper left.
\param pressure the pressure of the finger.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickVirtualAxis
\sa SDL_SetJoystickVirtualButton
\sa SDL_SetJoystickVirtualBall
\sa SDL_SetJoystickVirtualHat
\sa SDL_SetJoystickVirtualSensorData
```

<a id="sym-1900254"></a>

## SDL_SendJoystickVirtualSensorData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 744 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SendJoystickVirtualSensorData(SDL_Joystick * joystick,SDL_SensorType type,Uint64 sensor_timestamp,const float * data,int num_values)
```

Комментарий исходника

```
Send a sensor update for an opened virtual joystick.

Please note that values set here will not be applied until the next call to
SDL_UpdateJoysticks, which can either be called directly, or can be called
indirectly through various other SDL APIs, including, but not limited to
the following: SDL_PollEvent, SDL_PumpEvents, SDL_WaitEventTimeout,
SDL_WaitEvent.

\param joystick the virtual joystick on which to set state.
\param type the type of the sensor on the virtual joystick to update.
\param sensor_timestamp a 64-bit timestamp in nanoseconds associated with
                        the sensor reading.
\param data the data associated with the sensor reading.
\param num_values the number of values pointed to by `data`.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickVirtualAxis
\sa SDL_SetJoystickVirtualButton
\sa SDL_SetJoystickVirtualBall
\sa SDL_SetJoystickVirtualHat
\sa SDL_SetJoystickVirtualTouchpad
```

<a id="sym-1900255"></a>

## SDL_GetJoystickProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 770 · prototype

```
SDL_DECLSPEC SDL_PropertiesID SDLCALL SDL_GetJoystickProperties(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the properties associated with a joystick.

The following read-only properties are provided by SDL:

- `SDL_PROP_JOYSTICK_CAP_MONO_LED_BOOLEAN`: true if this joystick has an
  LED that has adjustable brightness
- `SDL_PROP_JOYSTICK_CAP_RGB_LED_BOOLEAN`: true if this joystick has an LED
  that has adjustable color
- `SDL_PROP_JOYSTICK_CAP_PLAYER_LED_BOOLEAN`: true if this joystick has a
  player LED
- `SDL_PROP_JOYSTICK_CAP_RUMBLE_BOOLEAN`: true if this joystick has
  left/right rumble
- `SDL_PROP_JOYSTICK_CAP_TRIGGER_RUMBLE_BOOLEAN`: true if this joystick has
  simple trigger rumble

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns a valid property ID on success or 0 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900256"></a>

## SDL_GetJoystickName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 791 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetJoystickName(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the implementation dependent name of a joystick.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the name of the selected joystick. If no name can be found, this
         function returns NULL; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickNameForID
```

<a id="sym-1900257"></a>

## SDL_GetJoystickPath

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 806 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetJoystickPath(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the implementation dependent path of a joystick.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the path of the selected joystick. If no path can be found, this
         function returns NULL; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickPathForID
```

<a id="sym-1900258"></a>

## SDL_GetJoystickPlayerIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 823 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetJoystickPlayerIndex(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the player index of an opened joystick.

For XInput controllers this returns the XInput user index. Many joysticks
will not be able to supply this information.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the player index, or -1 if it's not available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickPlayerIndex
```

<a id="sym-1900259"></a>

## SDL_SetJoystickPlayerIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 840 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickPlayerIndex(SDL_Joystick * joystick,int player_index)
```

Комментарий исходника

```
Set the player index of an opened joystick.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\param player_index player index to assign to this joystick, or -1 to clear
                    the player index and turn off player LEDs.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickPlayerIndex
```

<a id="sym-1900260"></a>

## SDL_GetJoystickGUID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 859 · prototype

```
SDL_DECLSPEC SDL_GUID SDLCALL SDL_GetJoystickGUID(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the implementation-dependent GUID for the joystick.

This function requires an open joystick.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the GUID of the given joystick. If called on an invalid index,
         this function returns a zero GUID; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickGUIDForID
\sa SDL_GUIDToString
```

<a id="sym-1900261"></a>

## SDL_GetJoystickVendor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 875 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickVendor(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the USB vendor ID of an opened joystick, if available.

If the vendor ID isn't available this function returns 0.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the USB vendor ID of the selected joystick, or 0 if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickVendorForID
```

<a id="sym-1900262"></a>

## SDL_GetJoystickProduct

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 891 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickProduct(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the USB product ID of an opened joystick, if available.

If the product ID isn't available this function returns 0.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the USB product ID of the selected joystick, or 0 if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickProductForID
```

<a id="sym-1900263"></a>

## SDL_GetJoystickProductVersion

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 907 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickProductVersion(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the product version of an opened joystick, if available.

If the product version isn't available this function returns 0.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the product version of the selected joystick, or 0 if unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickProductVersionForID
```

<a id="sym-1900264"></a>

## SDL_GetJoystickFirmwareVersion

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 922 · prototype

```
SDL_DECLSPEC Uint16 SDLCALL SDL_GetJoystickFirmwareVersion(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the firmware version of an opened joystick, if available.

If the firmware version isn't available this function returns 0.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the firmware version of the selected joystick, or 0 if
         unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900265"></a>

## SDL_GetJoystickSerial

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 937 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetJoystickSerial(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the serial number of an opened joystick, if available.

Returns the serial number of the joystick, or NULL if it is not available.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the serial number of the selected joystick, or NULL if
         unavailable.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900266"></a>

## SDL_GetJoystickType

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 951 · prototype

```
SDL_DECLSPEC SDL_JoystickType SDLCALL SDL_GetJoystickType(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the type of an opened joystick.

\param joystick the SDL_Joystick obtained from SDL_OpenJoystick().
\returns the SDL_JoystickType of the selected joystick.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickTypeForID
```

<a id="sym-1900267"></a>

## SDL_GetJoystickGUIDInfo

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 972 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GetJoystickGUIDInfo(SDL_GUID guid,Uint16 * vendor,Uint16 * product,Uint16 * version,Uint16 * crc16)
```

Комментарий исходника

```
Get the device information encoded in a SDL_GUID structure.

\param guid the SDL_GUID you wish to get info about.
\param vendor a pointer filled in with the device VID, or 0 if not
              available.
\param product a pointer filled in with the device PID, or 0 if not
               available.
\param version a pointer filled in with the device version, or 0 if not
               available.
\param crc16 a pointer filled in with a CRC used to distinguish different
             products with the same VID/PID, or 0 if not available.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickGUIDForID
```

<a id="sym-1900268"></a>

## SDL_JoystickConnected

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 985 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_JoystickConnected(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the status of a specified joystick.

\param joystick the joystick to query.
\returns true if the joystick has been opened, false if it has not; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900269"></a>

## SDL_GetJoystickID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 998 · prototype

```
SDL_DECLSPEC SDL_JoystickID SDLCALL SDL_GetJoystickID(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the instance ID of an opened joystick.

\param joystick an SDL_Joystick structure containing joystick information.
\returns the instance ID of the specified joystick on success or 0 on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900270"></a>

## SDL_GetNumJoystickAxes

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1020 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumJoystickAxes(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the number of general axis controls on a joystick.

Often, the directional pad on a game controller will either look like 4
separate buttons or a POV hat, and not axes, but all of this is up to the
device and platform.

\param joystick an SDL_Joystick structure containing joystick information.
\returns the number of axis controls/number of axes on success or -1 on
         failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickAxis
\sa SDL_GetNumJoystickBalls
\sa SDL_GetNumJoystickButtons
\sa SDL_GetNumJoystickHats
```

<a id="sym-1900271"></a>

## SDL_GetNumJoystickBalls

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1043 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumJoystickBalls(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the number of trackballs on a joystick.

Joystick trackballs have only relative motion events associated with them
and their state cannot be polled.

Most joysticks do not have trackballs.

\param joystick an SDL_Joystick structure containing joystick information.
\returns the number of trackballs on success or -1 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickBall
\sa SDL_GetNumJoystickAxes
\sa SDL_GetNumJoystickButtons
\sa SDL_GetNumJoystickHats
```

<a id="sym-1900272"></a>

## SDL_GetNumJoystickHats

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1061 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumJoystickHats(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the number of POV hats on a joystick.

\param joystick an SDL_Joystick structure containing joystick information.
\returns the number of POV hats on success or -1 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickHat
\sa SDL_GetNumJoystickAxes
\sa SDL_GetNumJoystickBalls
\sa SDL_GetNumJoystickButtons
```

<a id="sym-1900273"></a>

## SDL_GetNumJoystickButtons

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1079 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_GetNumJoystickButtons(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the number of buttons on a joystick.

\param joystick an SDL_Joystick structure containing joystick information.
\returns the number of buttons on success or -1 on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetJoystickButton
\sa SDL_GetNumJoystickAxes
\sa SDL_GetNumJoystickBalls
\sa SDL_GetNumJoystickHats
```

<a id="sym-1900274"></a>

## SDL_SetJoystickEventsEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1097 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetJoystickEventsEnabled(bool enabled)
```

Комментарий исходника

```
Set the state of joystick event processing.

If joystick events are disabled, you must call SDL_UpdateJoysticks()
yourself and check the state of the joystick when you want joystick
information.

\param enabled whether to process joystick events or not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_JoystickEventsEnabled
\sa SDL_UpdateJoysticks
```

<a id="sym-1900275"></a>

## SDL_JoystickEventsEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1114 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_JoystickEventsEnabled(void)
```

Комментарий исходника

```
Query the state of joystick event processing.

If joystick events are disabled, you must call SDL_UpdateJoysticks()
yourself and check the state of the joystick when you want joystick
information.

\returns true if joystick events are being processed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetJoystickEventsEnabled
```

<a id="sym-1900276"></a>

## SDL_UpdateJoysticks

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1126 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UpdateJoysticks(void)
```

Комментарий исходника

```
Update the current state of the open joysticks.

This is called automatically by the event loop if any joystick events are
enabled.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900277"></a>

## SDL_GetJoystickAxis

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1152 · prototype

```
SDL_DECLSPEC Sint16 SDLCALL SDL_GetJoystickAxis(SDL_Joystick * joystick,int axis)
```

Комментарий исходника

```
Get the current state of an axis control on a joystick.

SDL makes no promises about what part of the joystick any given axis refers
to. Your game should have some sort of configuration UI to let users
specify what each axis should be bound to. Alternately, SDL's higher-level
Game Controller API makes a great effort to apply order to this lower-level
interface, so you know that a specific axis is the "left thumb stick," etc.

The value returned by SDL_GetJoystickAxis() is a signed integer (-32768 to
32767) representing the current position of the axis. It may be necessary
to impose certain tolerances on these values to account for jitter.

\param joystick an SDL_Joystick structure containing joystick information.
\param axis the axis to query; the axis indices start at index 0.
\returns a 16-bit signed integer representing the current position of the
         axis or 0 on failure; call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumJoystickAxes
```

<a id="sym-1900278"></a>

## SDL_GetJoystickAxisInitialState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1170 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetJoystickAxisInitialState(SDL_Joystick * joystick,int axis,Sint16 * state)
```

Комментарий исходника

```
Get the initial state of an axis control on a joystick.

The state is a value ranging from -32768 to 32767.

The axis indices start at index 0.

\param joystick an SDL_Joystick structure containing joystick information.
\param axis the axis to query; the axis indices start at index 0.
\param state upon return, the initial value is supplied here.
\returns true if this axis has any initial value, or false if not.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900279"></a>

## SDL_GetJoystickBall

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1193 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetJoystickBall(SDL_Joystick * joystick,int ball,int * dx,int * dy)
```

Комментарий исходника

```
Get the ball axis change since the last poll.

Trackballs can only return relative motion since the last call to
SDL_GetJoystickBall(), these motion deltas are placed into `dx` and `dy`.

Most joysticks do not have trackballs.

\param joystick the SDL_Joystick to query.
\param ball the ball index to query; ball indices start at index 0.
\param dx stores the difference in the x axis position since the last poll.
\param dy stores the difference in the y axis position since the last poll.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumJoystickBalls
```

<a id="sym-1900280"></a>

## SDL_GetJoystickHat

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1210 · prototype

```
SDL_DECLSPEC Uint8 SDLCALL SDL_GetJoystickHat(SDL_Joystick * joystick,int hat)
```

Комментарий исходника

```
Get the current state of a POV hat on a joystick.

The returned value will be one of the `SDL_HAT_*` values.

\param joystick an SDL_Joystick structure containing joystick information.
\param hat the hat index to get the state from; indices start at index 0.
\returns the current hat position.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumJoystickHats
```

<a id="sym-1900281"></a>

## SDL_GetJoystickButton

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1236 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetJoystickButton(SDL_Joystick * joystick,int button)
```

Комментарий исходника

```
Get the current state of a button on a joystick.

\param joystick an SDL_Joystick structure containing joystick information.
\param button the button index to get the state from; indices start at
              index 0.
\returns true if the button is pressed, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetNumJoystickButtons
```

<a id="sym-1900282"></a>

## SDL_RumbleJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1259 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RumbleJoystick(SDL_Joystick * joystick,Uint16 low_frequency_rumble,Uint16 high_frequency_rumble,Uint32 duration_ms)
```

Комментарий исходника

```
Start a rumble effect.

Each call to this function cancels any previous rumble effect, and calling
it with 0 intensity stops any rumbling.

This function requires you to process SDL events or call
SDL_UpdateJoysticks() to update rumble state.

\param joystick the joystick to vibrate.
\param low_frequency_rumble the intensity of the low frequency (left)
                            rumble motor, from 0 to 0xFFFF.
\param high_frequency_rumble the intensity of the high frequency (right)
                             rumble motor, from 0 to 0xFFFF.
\param duration_ms the duration of the rumble effect, in milliseconds.
\returns true, or false if rumble isn't supported on this joystick.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900283"></a>

## SDL_RumbleJoystickTriggers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1290 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RumbleJoystickTriggers(SDL_Joystick * joystick,Uint16 left_rumble,Uint16 right_rumble,Uint32 duration_ms)
```

Комментарий исходника

```
Start a rumble effect in the joystick's triggers.

Each call to this function cancels any previous trigger rumble effect, and
calling it with 0 intensity stops any rumbling.

Note that this is rumbling of the _triggers_ and not the game controller as
a whole. This is currently only supported on Xbox One controllers. If you
want the (more common) whole-controller rumble, use SDL_RumbleJoystick()
instead.

This function requires you to process SDL events or call
SDL_UpdateJoysticks() to update rumble state.

\param joystick the joystick to vibrate.
\param left_rumble the intensity of the left trigger rumble motor, from 0
                   to 0xFFFF.
\param right_rumble the intensity of the right trigger rumble motor, from 0
                    to 0xFFFF.
\param duration_ms the duration of the rumble effect, in milliseconds.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_RumbleJoystick
```

<a id="sym-1900284"></a>

## SDL_SetJoystickLED

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1312 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetJoystickLED(SDL_Joystick * joystick,Uint8 red,Uint8 green,Uint8 blue)
```

Комментарий исходника

```
Update a joystick's LED color.

An example of a joystick LED is the light on the back of a PlayStation 4's
DualShock 4 controller.

For joysticks with a single color LED, the maximum of the RGB values will
be used as the LED brightness.

\param joystick the joystick to update.
\param red the intensity of the red LED.
\param green the intensity of the green LED.
\param blue the intensity of the blue LED.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900285"></a>

## SDL_SendJoystickEffect

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1327 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SendJoystickEffect(SDL_Joystick * joystick,const void * data,int size)
```

Комментарий исходника

```
Send a joystick specific effect packet.

\param joystick the joystick to affect.
\param data the data to send to the joystick.
\param size the size of the data to send to the joystick.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900286"></a>

## SDL_CloseJoystick

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1340 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_CloseJoystick(SDL_Joystick * joystick)
```

Комментарий исходника

```
Close a joystick previously opened with SDL_OpenJoystick().

\param joystick the joystick device to close.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_OpenJoystick
```

<a id="sym-1900287"></a>

## SDL_GetJoystickConnectionState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1354 · prototype

```
SDL_DECLSPEC SDL_JoystickConnectionState SDLCALL SDL_GetJoystickConnectionState(SDL_Joystick * joystick)
```

Комментарий исходника

```
Get the connection state of a joystick.

\param joystick the joystick to query.
\returns the connection state on success or
         `SDL_JOYSTICK_CONNECTION_INVALID` on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900288"></a>

## SDL_GetJoystickPowerInfo

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_joystick.h, строка 1377 · prototype

```
SDL_DECLSPEC SDL_PowerState SDLCALL SDL_GetJoystickPowerInfo(SDL_Joystick * joystick,int * percent)
```

Комментарий исходника

```
Get the battery state of a joystick.

You should never take a battery status as absolute truth. Batteries
(especially failing batteries) are delicate hardware, and the values
reported here are best estimates based on what that hardware reports. It's
not uncommon for older batteries to lose stored power much faster than it
reports, or completely drain when reporting it has 20 percent left, etc.

\param joystick the joystick to query.
\param percent a pointer filled in with the percentage of battery life
               left, between 0 and 100, or NULL to ignore. This will be
               filled in with -1 we can't determine a value or there is no
               battery.
\returns the current battery state or `SDL_POWERSTATE_ERROR` on failure;
         call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900289"></a>

## SDL_HasKeyboard

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 75 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasKeyboard(void)
```

Комментарий исходника

```
Return whether a keyboard is currently connected.

\returns true if a keyboard is connected, false otherwise.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyboards
```

<a id="sym-1900290"></a>

## SDL_GetKeyboards

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 98 · prototype

```
SDL_DECLSPEC SDL_KeyboardID * SDLCALL SDL_GetKeyboards(int * count)
```

Комментарий исходника

```
Get a list of currently connected keyboards.

Note that this will include any device or virtual driver that includes
keyboard functionality, including some mice, KVM switches, motherboard
power buttons, etc. You should wait for input from a device before you
consider it actively in use.

\param count a pointer filled in with the number of keyboards returned, may
             be NULL.
\returns a 0 terminated array of keyboards instance IDs or NULL on failure;
         call SDL_GetError() for more information. This should be freed
         with SDL_free() when it is no longer needed.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyboardNameForID
\sa SDL_HasKeyboard
```

<a id="sym-1900291"></a>

## SDL_GetKeyboardNameForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 115 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetKeyboardNameForID(SDL_KeyboardID instance_id)
```

Комментарий исходника

```
Get the name of a keyboard.

This function returns "" if the keyboard doesn't have a name.

\param instance_id the keyboard instance ID.
\returns the name of the selected keyboard or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyboards
```

<a id="sym-1900292"></a>

## SDL_GetKeyboardFocus

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 126 · prototype

```
SDL_DECLSPEC SDL_Window * SDLCALL SDL_GetKeyboardFocus(void)
```

Комментарий исходника

```
Query the window which currently has keyboard focus.

\returns the window with keyboard focus.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900293"></a>

## SDL_GetKeyboardState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 159 · prototype

```
SDL_DECLSPEC const bool * SDLCALL SDL_GetKeyboardState(int * numkeys)
```

Комментарий исходника

```
Get a snapshot of the current state of the keyboard.

The pointer returned is a pointer to an internal SDL array. It will be
valid for the whole lifetime of the application and should not be freed by
the caller.

A array element with a value of true means that the key is pressed and a
value of false means that it is not. Indexes into this array are obtained
by using SDL_Scancode values.

Use SDL_PumpEvents() to update the state array.

This function gives you the current state after all events have been
processed, so if a key or button has been pressed and released before you
process events, then the pressed state will never show up in the
SDL_GetKeyboardState() calls.

Note: This function doesn't take into account whether shift has been
pressed or not.

\param numkeys if non-NULL, receives the length of the returned array.
\returns a pointer to an array of key states.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_PumpEvents
\sa SDL_ResetKeyboard
```

<a id="sym-1900294"></a>

## SDL_ResetKeyboard

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 172 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ResetKeyboard(void)
```

Комментарий исходника

```
Clear the state of the keyboard.

This function will generate key up events for all pressed keys.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyboardState
```

<a id="sym-1900295"></a>

## SDL_GetModState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 186 · prototype

```
SDL_DECLSPEC SDL_Keymod SDLCALL SDL_GetModState(void)
```

Комментарий исходника

```
Get the current key modifier state for the keyboard.

\returns an OR'd combination of the modifier keys for the keyboard.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyboardState
\sa SDL_SetModState
```

<a id="sym-1900296"></a>

## SDL_SetModState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 207 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetModState(SDL_Keymod modstate)
```

Комментарий исходника

```
Set the current key modifier state for the keyboard.

The inverse of SDL_GetModState(), SDL_SetModState() allows you to impose
modifier key states on your application. Simply pass your desired modifier
states into `modstate`. This value may be a bitwise, OR'd combination of
SDL_Keymod values.

This does not change the keyboard state, only the key modifier flags that
SDL reports.

\param modstate the desired SDL_Keymod for the keyboard.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetModState
```

<a id="sym-1900297"></a>

## SDL_GetKeyFromScancode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 231 · prototype

```
SDL_DECLSPEC SDL_Keycode SDLCALL SDL_GetKeyFromScancode(SDL_Scancode scancode,SDL_Keymod modstate,bool key_event)
```

Комментарий исходника

```
Get the key code corresponding to the given scancode according to the
current keyboard layout.

If you want to get the keycode as it would be delivered in key events,
including options specified in SDL_HINT_KEYCODE_OPTIONS, then you should
pass `key_event` as true. Otherwise this function simply translates the
scancode based on the given modifier state.

\param scancode the desired SDL_Scancode to query.
\param modstate the modifier state to use when translating the scancode to
                a keycode.
\param key_event true if the keycode will be used in key events.
\returns the SDL_Keycode that corresponds to the given SDL_Scancode.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyName
\sa SDL_GetScancodeFromKey
```

<a id="sym-1900298"></a>

## SDL_GetScancodeFromKey

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 252 · prototype

```
SDL_DECLSPEC SDL_Scancode SDLCALL SDL_GetScancodeFromKey(SDL_Keycode key,SDL_Keymod * modstate)
```

Комментарий исходника

```
Get the scancode corresponding to the given key code according to the
current keyboard layout.

Note that there may be multiple scancode+modifier states that can generate
this keycode, this will just return the first one found.

\param key the desired SDL_Keycode to query.
\param modstate a pointer to the modifier state that would be used when the
                scancode generates this key, may be NULL.
\returns the SDL_Scancode that corresponds to the given SDL_Keycode.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyFromScancode
\sa SDL_GetScancodeName
```

<a id="sym-1900299"></a>

## SDL_SetScancodeName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 270 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetScancodeName(SDL_Scancode scancode,const char * name)
```

Комментарий исходника

```
Set a human-readable name for a scancode.

\param scancode the desired SDL_Scancode.
\param name the name to use for the scancode, encoded as UTF-8. The string
            is not copied, so the pointer given to this function must stay
            valid while SDL is being used.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetScancodeName
```

<a id="sym-1900300"></a>

## SDL_GetScancodeName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 296 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetScancodeName(SDL_Scancode scancode)
```

Комментарий исходника

```
Get a human-readable name for a scancode.

**Warning**: The returned name is by design not stable across platforms,
e.g. the name for `SDL_SCANCODE_LGUI` is "Left GUI" under Linux but "Left
Windows" under Microsoft Windows, and some scancodes like
`SDL_SCANCODE_NONUSBACKSLASH` don't have any name at all. There are even
scancodes that share names, e.g. `SDL_SCANCODE_RETURN` and
`SDL_SCANCODE_RETURN2` (both called "Return"). This function is therefore
unsuitable for creating a stable cross-platform two-way mapping between
strings and scancodes.

\param scancode the desired SDL_Scancode to query.
\returns a pointer to the name for the scancode. If the scancode doesn't
         have a name this function returns an empty string ("").

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetScancodeFromKey
\sa SDL_GetScancodeFromName
\sa SDL_SetScancodeName
```

<a id="sym-1900301"></a>

## SDL_GetScancodeFromName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 313 · prototype

```
SDL_DECLSPEC SDL_Scancode SDLCALL SDL_GetScancodeFromName(const char * name)
```

Комментарий исходника

```
Get a scancode from a human-readable name.

\param name the human-readable scancode name.
\returns the SDL_Scancode, or `SDL_SCANCODE_UNKNOWN` if the name wasn't
         recognized; call SDL_GetError() for more information.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyFromName
\sa SDL_GetScancodeFromKey
\sa SDL_GetScancodeName
```

<a id="sym-1900302"></a>

## SDL_GetKeyName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 333 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetKeyName(SDL_Keycode key)
```

Комментарий исходника

```
Get a human-readable name for a key.

If the key doesn't have a name, this function returns an empty string ("").

Letters will be presented in their uppercase form, if applicable.

\param key the desired SDL_Keycode to query.
\returns a UTF-8 encoded string of the key name.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyFromName
\sa SDL_GetKeyFromScancode
\sa SDL_GetScancodeFromKey
```

<a id="sym-1900303"></a>

## SDL_GetKeyFromName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 350 · prototype

```
SDL_DECLSPEC SDL_Keycode SDLCALL SDL_GetKeyFromName(const char * name)
```

Комментарий исходника

```
Get a key code from a human-readable name.

\param name the human-readable key name.
\returns key code, or `SDLK_UNKNOWN` if the name wasn't recognized; call
         SDL_GetError() for more information.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_GetKeyFromScancode
\sa SDL_GetKeyName
\sa SDL_GetScancodeFromName
```

<a id="sym-1900304"></a>

## SDL_StartTextInput

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 378 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_StartTextInput(SDL_Window * window)
```

Комментарий исходника

```
Start accepting Unicode text input events in a window.

This function will enable text input (SDL_EVENT_TEXT_INPUT and
SDL_EVENT_TEXT_EDITING events) in the specified window. Please use this
function paired with SDL_StopTextInput().

Text input events are not received by default.

On some platforms using this function shows the screen keyboard and/or
activates an IME, which can prevent some key press events from being passed
through.

\param window the window to enable text input.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetTextInputArea
\sa SDL_StartTextInputWithProperties
\sa SDL_StopTextInput
\sa SDL_TextInputActive
```

<a id="sym-1900305"></a>

## SDL_StartTextInputWithProperties

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 473 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_StartTextInputWithProperties(SDL_Window * window,SDL_PropertiesID props)
```

Комментарий исходника

```
Start accepting Unicode text input events in a window, with properties
describing the input.

This function will enable text input (SDL_EVENT_TEXT_INPUT and
SDL_EVENT_TEXT_EDITING events) in the specified window. Please use this
function paired with SDL_StopTextInput().

Text input events are not received by default.

On some platforms using this function shows the screen keyboard and/or
activates an IME, which can prevent some key press events from being passed
through.

These are the supported properties:

- `SDL_PROP_TEXTINPUT_TYPE_NUMBER` - an SDL_TextInputType value that
  describes text being input, defaults to SDL_TEXTINPUT_TYPE_TEXT.
- `SDL_PROP_TEXTINPUT_CAPITALIZATION_NUMBER` - an SDL_Capitalization value
  that describes how text should be capitalized, defaults to
  SDL_CAPITALIZE_SENTENCES for normal text entry, SDL_CAPITALIZE_WORDS for
  SDL_TEXTINPUT_TYPE_TEXT_NAME, and SDL_CAPITALIZE_NONE for e-mail
  addresses, usernames, and passwords.
- `SDL_PROP_TEXTINPUT_AUTOCORRECT_BOOLEAN` - true to enable auto completion
  and auto correction, defaults to true.
- `SDL_PROP_TEXTINPUT_MULTILINE_BOOLEAN` - true if multiple lines of text
  are allowed. This defaults to true if SDL_HINT_RETURN_KEY_HIDES_IME is
  "0" or is not set, and defaults to false if SDL_HINT_RETURN_KEY_HIDES_IME
  is "1".

On Android you can directly specify the input type:

- `SDL_PROP_TEXTINPUT_ANDROID_INPUTTYPE_NUMBER` - the text input type to
  use, overriding other properties. This is documented at
  https://developer.android.com/reference/android/text/InputType

\param window the window to enable text input.
\param props the properties to use.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetTextInputArea
\sa SDL_StartTextInput
\sa SDL_StopTextInput
\sa SDL_TextInputActive
```

<a id="sym-1900306"></a>

## SDL_TextInputActive

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 493 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_TextInputActive(SDL_Window * window)
```

Комментарий исходника

```
Check whether or not Unicode text input events are enabled for a window.

\param window the window to check.
\returns true if text input events are enabled else false.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_StartTextInput
```

<a id="sym-1900307"></a>

## SDL_StopTextInput

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 511 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_StopTextInput(SDL_Window * window)
```

Комментарий исходника

```
Stop receiving any text input events in a window.

If SDL_StartTextInput() showed the screen keyboard, this function will hide
it.

\param window the window to disable text input.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_StartTextInput
```

<a id="sym-1900308"></a>

## SDL_ClearComposition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 527 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ClearComposition(SDL_Window * window)
```

Комментарий исходника

```
Dismiss the composition window/IME without disabling the subsystem.

\param window the window to affect.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_StartTextInput
\sa SDL_StopTextInput
```

<a id="sym-1900309"></a>

## SDL_SetTextInputArea

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 550 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetTextInputArea(SDL_Window * window,const SDL_Rect * rect,int cursor)
```

Комментарий исходника

```
Set the area used to type Unicode text input.

Native input methods may place a window with word suggestions near the
cursor, without covering the text being entered.

\param window the window for which to set the text input area.
\param rect the SDL_Rect representing the text input area, in window
            coordinates, or NULL to clear it.
\param cursor the offset of the current cursor location relative to
              `rect->x`, in window coordinates.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetTextInputArea
\sa SDL_StartTextInput
```

<a id="sym-1900310"></a>

## SDL_GetTextInputArea

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 571 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetTextInputArea(SDL_Window * window,SDL_Rect * rect,int * cursor)
```

Комментарий исходника

```
Get the area used to type Unicode text input.

This returns the values previously set by SDL_SetTextInputArea().

\param window the window for which to query the text input area.
\param rect a pointer to an SDL_Rect filled in with the text input area,
            may be NULL.
\param cursor a pointer to the offset of the current cursor location
              relative to `rect->x`, may be NULL.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetTextInputArea
```

<a id="sym-1900311"></a>

## SDL_HasScreenKeyboardSupport

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 586 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasScreenKeyboardSupport(void)
```

Комментарий исходника

```
Check whether the platform has screen keyboard support.

\returns true if the platform has some screen keyboard support or false if
         not.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_StartTextInput
\sa SDL_ScreenKeyboardShown
```

<a id="sym-1900312"></a>

## SDL_ScreenKeyboardShown

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_keyboard.h, строка 600 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ScreenKeyboardShown(SDL_Window * window)
```

Комментарий исходника

```
Check whether the screen keyboard is shown for given window.

\param window the window for which screen keyboard should be queried.
\returns true if screen keyboard is shown or false if not.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HasScreenKeyboardSupport
```

<a id="sym-1900313"></a>

## SDL_LoadObject

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_loadso.h, строка 93 · prototype

```
SDL_DECLSPEC SDL_SharedObject * SDLCALL SDL_LoadObject(const char * sofile)
```

Комментарий исходника

```
Dynamically load a shared object.

\param sofile a system-dependent name of the object file.
\returns an opaque pointer to the object handle or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LoadFunction
\sa SDL_UnloadObject
```

<a id="sym-1900314"></a>

## SDL_LoadFunction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_loadso.h, строка 121 · prototype

```
SDL_DECLSPEC SDL_FunctionPointer SDLCALL SDL_LoadFunction(SDL_SharedObject * handle,const char * name)
```

Комментарий исходника

```
Look up the address of the named function in a shared object.

This function pointer is no longer valid after calling SDL_UnloadObject().

This function can only look up C function names. Other languages may have
name mangling and intrinsic language support that varies from compiler to
compiler.

Make sure you declare your function pointers with the same calling
convention as the actual library function. Your code will crash
mysteriously if you do not do this.

If the requested function doesn't exist, NULL is returned.

\param handle a valid shared object handle returned by SDL_LoadObject().
\param name the name of the function to look up.
\returns a pointer to the function or NULL on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LoadObject
```

<a id="sym-1900315"></a>

## SDL_UnloadObject

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_loadso.h, строка 137 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnloadObject(SDL_SharedObject * handle)
```

Комментарий исходника

```
Unload a shared object from memory.

Note that any pointers from this object looked up through
SDL_LoadFunction() will no longer be valid.

\param handle a valid shared object handle returned by SDL_LoadObject().

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LoadObject
```

<a id="sym-1900316"></a>

## SDL_GetPreferredLocales

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_locale.h, строка 109 · prototype

```
SDL_DECLSPEC SDL_Locale ** SDLCALL SDL_GetPreferredLocales(int * count)
```

Комментарий исходника

```
Report the user's preferred locale.

Returned language strings are in the format xx, where 'xx' is an ISO-639
language specifier (such as "en" for English, "de" for German, etc).
Country strings are in the format YY, where "YY" is an ISO-3166 country
code (such as "US" for the United States, "CA" for Canada, etc). Country
might be NULL if there's no specific guidance on them (so you might get {
"en", "US" } for American English, but { "en", NULL } means "English
language, generically"). Language strings are never NULL, except to
terminate the array.

Please note that not all of these strings are 2 characters; some are three
or more.

The returned list of locales are in the order of the user's preference. For
example, a German citizen that is fluent in US English and knows enough
Japanese to navigate around Tokyo might have a list like: { "de", "en_US",
"jp", NULL }. Someone from England might prefer British English (where
"color" is spelled "colour", etc), but will settle for anything like it: {
"en_GB", "en", NULL }.

This function returns NULL on error, including when the platform does not
supply this information at all.

This might be a "slow" call that has to query the operating system. It's
best to ask for this once and save the results. However, this list can
change, usually because the user has changed a system preference outside of
your program; SDL will send an SDL_EVENT_LOCALE_CHANGED event in this case,
if possible, and you can call this function again to get an updated copy of
preferred locales.

\param count a pointer filled in with the number of locales returned, may
             be NULL.
\returns a NULL terminated array of locale pointers, or NULL on failure;
         call SDL_GetError() for more information. This is a single
         allocation that should be freed with SDL_free() when it is no
         longer needed.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900317"></a>

## SDL_SetLogPriorities

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 156 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetLogPriorities(SDL_LogPriority priority)
```

Комментарий исходника

```
Set the priority of all log categories.

\param priority the SDL_LogPriority to assign.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ResetLogPriorities
\sa SDL_SetLogPriority
```

<a id="sym-1900318"></a>

## SDL_SetLogPriority

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 172 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetLogPriority(int category,SDL_LogPriority priority)
```

Комментарий исходника

```
Set the priority of a particular log category.

\param category the category to assign a priority to.
\param priority the SDL_LogPriority to assign.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetLogPriority
\sa SDL_ResetLogPriorities
\sa SDL_SetLogPriorities
```

<a id="sym-1900319"></a>

## SDL_GetLogPriority

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 186 · prototype

```
SDL_DECLSPEC SDL_LogPriority SDLCALL SDL_GetLogPriority(int category)
```

Комментарий исходника

```
Get the priority of a particular log category.

\param category the category to query.
\returns the SDL_LogPriority for the requested category.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetLogPriority
```

<a id="sym-1900320"></a>

## SDL_ResetLogPriorities

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 200 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_ResetLogPriorities(void)
```

Комментарий исходника

```
Reset all priorities to default.

This is called by SDL_Quit().

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetLogPriorities
\sa SDL_SetLogPriority
```

<a id="sym-1900321"></a>

## SDL_SetLogPriorityPrefix

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 225 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetLogPriorityPrefix(SDL_LogPriority priority,const char * prefix)
```

Комментарий исходника

```
Set the text prepended to log messages of a given priority.

By default SDL_LOG_PRIORITY_INFO and below have no prefix, and
SDL_LOG_PRIORITY_WARN and higher have a prefix showing their priority, e.g.
"WARNING: ".

This function makes a copy of its string argument, **prefix**, so it is not
necessary to keep the value of **prefix** alive after the call returns.

\param priority the SDL_LogPriority to modify.
\param prefix the prefix to use for that log priority, or NULL to use no
              prefix.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetLogPriorities
\sa SDL_SetLogPriority
```

<a id="sym-1900322"></a>

## SDL_Log

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 248 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_Log(SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_CATEGORY_APPLICATION and SDL_LOG_PRIORITY_INFO.

\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the `fmt` string, if
           any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900323"></a>

## SDL_LogTrace

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 272 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogTrace(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_TRACE.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900324"></a>

## SDL_LogVerbose

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 295 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogVerbose(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_VERBOSE.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogWarn
```

<a id="sym-1900325"></a>

## SDL_LogDebug

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 319 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogDebug(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_DEBUG.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900326"></a>

## SDL_LogInfo

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 343 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogInfo(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_INFO.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900327"></a>

## SDL_LogWarn

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 367 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogWarn(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_WARN.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
```

<a id="sym-1900328"></a>

## SDL_LogError

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 391 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogError(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_ERROR.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900329"></a>

## SDL_LogCritical

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 415 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogCritical(int category,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with SDL_LOG_PRIORITY_CRITICAL.

\param category the category of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900330"></a>

## SDL_LogMessage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 440 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogMessage(int category,SDL_LogPriority priority,SDL_PRINTF_FORMAT_STRING const char * fmt,...)
```

Комментарий исходника

```
Log a message with the specified category and priority.

\param category the category of the message.
\param priority the priority of the message.
\param fmt a printf() style message format string.
\param ... additional parameters matching % tokens in the **fmt** string,
           if any.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessageV
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900331"></a>

## SDL_LogMessageV

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 466 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LogMessageV(int category,SDL_LogPriority priority,SDL_PRINTF_FORMAT_STRING const char * fmt,va_list ap)
```

Комментарий исходника

```
Log a message with the specified category and priority.

\param category the category of the message.
\param priority the priority of the message.
\param fmt a printf() style message format string.
\param ap a variable argument list.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Log
\sa SDL_LogCritical
\sa SDL_LogDebug
\sa SDL_LogError
\sa SDL_LogInfo
\sa SDL_LogMessage
\sa SDL_LogTrace
\sa SDL_LogVerbose
\sa SDL_LogWarn
```

<a id="sym-1900332"></a>

## SDL_GetDefaultLogOutputFunction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 500 · prototype

```
SDL_DECLSPEC SDL_LogOutputFunction SDLCALL SDL_GetDefaultLogOutputFunction(void)
```

Комментарий исходника

```
Get the default log output function.

\returns the default log output callback. It should be called with NULL for
         the userdata argument.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetLogOutputFunction
\sa SDL_GetLogOutputFunction
```

<a id="sym-1900333"></a>

## SDL_GetLogOutputFunction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 517 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GetLogOutputFunction(SDL_LogOutputFunction * callback,void ** userdata)
```

Комментарий исходника

```
Get the current log output function.

\param callback an SDL_LogOutputFunction filled in with the current log
                callback.
\param userdata a pointer filled in with the pointer that is passed to
                `callback`.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetDefaultLogOutputFunction
\sa SDL_SetLogOutputFunction
```

<a id="sym-1900334"></a>

## SDL_SetLogOutputFunction

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_log.h, строка 532 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetLogOutputFunction(SDL_LogOutputFunction callback,void * userdata)
```

Комментарий исходника

```
Replace the default log output function with one of your own.

\param callback an SDL_LogOutputFunction to call instead of the default.
\param userdata a pointer that is passed to `callback`.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetDefaultLogOutputFunction
\sa SDL_GetLogOutputFunction
```

<a id="sym-1900335"></a>

## SDL_AppInit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 345 · prototype

```
SDLMAIN_DECLSPEC SDL_AppResult SDLCALL SDL_AppInit(void ** appstate,int argc,char * argv[])
```

Комментарий исходника

```
App-implemented initial entry point for SDL_MAIN_USE_CALLBACKS apps.

Apps implement this function when using SDL_MAIN_USE_CALLBACKS. If using a
standard "main" function, you should not supply this.

This function is called by SDL once, at startup. The function should
initialize whatever is necessary, possibly create windows and open audio
devices, etc. The `argc` and `argv` parameters work like they would with a
standard "main" function.

This function should not go into an infinite mainloop; it should do any
one-time setup it requires and then return.

The app may optionally assign a pointer to `*appstate`. This pointer will
be provided on every future call to the other entry points, to allow
application state to be preserved between functions without the app needing
to use a global variable. If this isn't set, the pointer will be NULL in
future entry points.

If this function returns SDL_APP_CONTINUE, the app will proceed to normal
operation, and will begin receiving repeated calls to SDL_AppIterate and
SDL_AppEvent for the life of the program. If this function returns
SDL_APP_FAILURE, SDL will call SDL_AppQuit and terminate the process with
an exit code that reports an error to the platform. If it returns
SDL_APP_SUCCESS, SDL calls SDL_AppQuit and terminates with an exit code
that reports success to the platform.

This function is called by SDL on the main thread.

\param appstate a place where the app can optionally store a pointer for
                future use.
\param argc the standard ANSI C main's argc; number of elements in `argv`.
\param argv the standard ANSI C main's argv; array of command line
            arguments.
\returns SDL_APP_FAILURE to terminate with an error, SDL_APP_SUCCESS to
         terminate with success, SDL_APP_CONTINUE to continue.

\threadsafety This function is called once by SDL, at startup, on a single
              thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AppIterate
\sa SDL_AppEvent
\sa SDL_AppQuit
```

<a id="sym-1900336"></a>

## SDL_AppIterate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 396 · prototype

```
SDLMAIN_DECLSPEC SDL_AppResult SDLCALL SDL_AppIterate(void * appstate)
```

Комментарий исходника

```
App-implemented iteration entry point for SDL_MAIN_USE_CALLBACKS apps.

Apps implement this function when using SDL_MAIN_USE_CALLBACKS. If using a
standard "main" function, you should not supply this.

This function is called repeatedly by SDL after SDL_AppInit returns
SDL_APP_CONTINUE. The function should operate as a single iteration the
program's primary loop; it should update whatever state it needs and draw a
new frame of video, usually.

On some platforms, this function will be called at the refresh rate of the
display (which might change during the life of your app!). There are no
promises made about what frequency this function might run at. You should
use SDL's timer functions if you need to see how much time has passed since
the last iteration.

There is no need to process the SDL event queue during this function; SDL
will send events as they arrive in SDL_AppEvent, and in most cases the
event queue will be empty when this function runs anyhow.

This function should not go into an infinite mainloop; it should do one
iteration of whatever the program does and return.

The `appstate` parameter is an optional pointer provided by the app during
SDL_AppInit(). If the app never provided a pointer, this will be NULL.

If this function returns SDL_APP_CONTINUE, the app will continue normal
operation, receiving repeated calls to SDL_AppIterate and SDL_AppEvent for
the life of the program. If this function returns SDL_APP_FAILURE, SDL will
call SDL_AppQuit and terminate the process with an exit code that reports
an error to the platform. If it returns SDL_APP_SUCCESS, SDL calls
SDL_AppQuit and terminates with an exit code that reports success to the
platform.

This function is called by SDL on the main thread.

\param appstate an optional pointer, provided by the app in SDL_AppInit.
\returns SDL_APP_FAILURE to terminate with an error, SDL_APP_SUCCESS to
         terminate with success, SDL_APP_CONTINUE to continue.

\threadsafety This function may get called concurrently with SDL_AppEvent()
              for events not pushed on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AppInit
\sa SDL_AppEvent
```

<a id="sym-1900337"></a>

## SDL_AppEvent

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 445 · prototype

```
SDLMAIN_DECLSPEC SDL_AppResult SDLCALL SDL_AppEvent(void * appstate,SDL_Event * event)
```

Комментарий исходника

```
App-implemented event entry point for SDL_MAIN_USE_CALLBACKS apps.

Apps implement this function when using SDL_MAIN_USE_CALLBACKS. If using a
standard "main" function, you should not supply this.

This function is called as needed by SDL after SDL_AppInit returns
SDL_APP_CONTINUE. It is called once for each new event.

There is (currently) no guarantee about what thread this will be called
from; whatever thread pushes an event onto SDL's queue will trigger this
function. SDL is responsible for pumping the event queue between each call
to SDL_AppIterate, so in normal operation one should only get events in a
serial fashion, but be careful if you have a thread that explicitly calls
SDL_PushEvent. SDL itself will push events to the queue on the main thread.

Events sent to this function are not owned by the app; if you need to save
the data, you should copy it.

This function should not go into an infinite mainloop; it should handle the
provided event appropriately and return.

The `appstate` parameter is an optional pointer provided by the app during
SDL_AppInit(). If the app never provided a pointer, this will be NULL.

If this function returns SDL_APP_CONTINUE, the app will continue normal
operation, receiving repeated calls to SDL_AppIterate and SDL_AppEvent for
the life of the program. If this function returns SDL_APP_FAILURE, SDL will
call SDL_AppQuit and terminate the process with an exit code that reports
an error to the platform. If it returns SDL_APP_SUCCESS, SDL calls
SDL_AppQuit and terminates with an exit code that reports success to the
platform.

\param appstate an optional pointer, provided by the app in SDL_AppInit.
\param event the new event for the app to examine.
\returns SDL_APP_FAILURE to terminate with an error, SDL_APP_SUCCESS to
         terminate with success, SDL_APP_CONTINUE to continue.

\threadsafety This function may get called concurrently with
              SDL_AppIterate() or SDL_AppQuit() for events not pushed from
              the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AppInit
\sa SDL_AppIterate
```

<a id="sym-1900338"></a>

## SDL_AppQuit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 483 · prototype

```
SDLMAIN_DECLSPEC void SDLCALL SDL_AppQuit(void * appstate,SDL_AppResult result)
```

Комментарий исходника

```
App-implemented deinit entry point for SDL_MAIN_USE_CALLBACKS apps.

Apps implement this function when using SDL_MAIN_USE_CALLBACKS. If using a
standard "main" function, you should not supply this.

This function is called once by SDL before terminating the program.

This function will be called in all cases, even if SDL_AppInit requests
termination at startup.

This function should not go into an infinite mainloop; it should
deinitialize any resources necessary, perform whatever shutdown activities,
and return.

You do not need to call SDL_Quit() in this function, as SDL will call it
after this function returns and before the process terminates, but it is
safe to do so.

The `appstate` parameter is an optional pointer provided by the app during
SDL_AppInit(). If the app never provided a pointer, this will be NULL. This
function call is the last time this pointer will be provided, so any
resources to it should be cleaned up here.

This function is called by SDL on the main thread.

\param appstate an optional pointer, provided by the app in SDL_AppInit.
\param result the result code that terminated the app (success or failure).

\threadsafety SDL_AppEvent() may get called concurrently with this function
              if other threads that push events are still active.

\since This function is available since SDL 3.2.0.

\sa SDL_AppInit
```

<a id="sym-1900339"></a>

## SDL_main

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 532 · prototype

```
SDLMAIN_DECLSPEC int SDLCALL SDL_main(int argc,char * argv[])
```

Комментарий исходника

```
An app-supplied function for program entry.

Apps do not directly create this function; they should create a standard
ANSI-C `main` function instead. If SDL needs to insert some startup code
before `main` runs, or the platform doesn't actually _use_ a function
called "main", SDL will do some macro magic to redefine `main` to
`SDL_main` and provide its own `main`.

Apps should include `SDL_main.h` in the same file as their `main` function,
and they should not use that symbol for anything else in that file, as it
might get redefined.

This function is only provided by the app if it isn't using
SDL_MAIN_USE_CALLBACKS.

Program startup is a surprisingly complex topic. Please see
[README-main-functions](README-main-functions), (or
docs/README-main-functions.md in the source tree) for a more detailed
explanation.

\param argc an ANSI-C style main function's argc.
\param argv an ANSI-C style main function's argv.
\returns an ANSI-C main return code; generally 0 is considered successful
         program completion, and small non-zero values are considered
         errors.

\threadsafety This is the program entry point.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900340"></a>

## SDL_SetMainReady

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 549 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetMainReady(void)
```

Комментарий исходника

```
Circumvent failure of SDL_Init() when not using SDL_main() as an entry
point.

This function is defined in SDL_main.h, along with the preprocessor rule to
redefine main() as SDL_main(). Thus to ensure that your main() function
will not be changed it is necessary to define SDL_MAIN_HANDLED before
including SDL.h.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_Init
```

<a id="sym-1900341"></a>

## SDL_RunApp

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 582 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_RunApp(int argc,char * argv[],SDL_main_func mainFunction,void * reserved)
```

Комментарий исходника

```
Initializes and launches an SDL application, by doing platform-specific
initialization before calling your mainFunction and cleanups after it
returns, if that is needed for a specific platform, otherwise it just calls
mainFunction.

You can use this if you want to use your own main() implementation without
using SDL_main (like when using SDL_MAIN_HANDLED). When using this, you do
*not* need SDL_SetMainReady().

If `argv` is NULL, SDL will provide command line arguments, either by
querying the OS for them if possible, or supplying a filler array if not.

\param argc the argc parameter from the application's main() function, or 0
            if the platform's main-equivalent has no argc.
\param argv the argv parameter from the application's main() function, or
            NULL if the platform's main-equivalent has no argv.
\param mainFunction your SDL app's C-style main(). NOT the function you're
                    calling this from! Its name doesn't matter; it doesn't
                    literally have to be `main`.
\param reserved should be NULL (reserved for future use, will probably be
                platform-specific then).
\returns the return value from mainFunction: 0 on success, otherwise
         failure; SDL_GetError() might have more information on the
         failure.

\threadsafety Generally this is called once, near startup, from the
              process's initial thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900342"></a>

## SDL_EnterAppMainCallbacks

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 609 · prototype

```
SDL_DECLSPEC int SDLCALL SDL_EnterAppMainCallbacks(int argc,char * argv[],SDL_AppInit_func appinit,SDL_AppIterate_func appiter,SDL_AppEvent_func appevent,SDL_AppQuit_func appquit)
```

Комментарий исходника

```
An entry point for SDL's use in SDL_MAIN_USE_CALLBACKS.

Generally, you should not call this function directly. This only exists to
hand off work into SDL as soon as possible, where it has a lot more control
and functionality available, and make the inline code in SDL_main.h as
small as possible.

Not all platforms use this, it's actual use is hidden in a magic
header-only library, and you should not call this directly unless you
_really_ know what you're doing.

\param argc standard Unix main argc.
\param argv standard Unix main argv.
\param appinit the application's SDL_AppInit function.
\param appiter the application's SDL_AppIterate function.
\param appevent the application's SDL_AppEvent function.
\param appquit the application's SDL_AppQuit function.
\returns standard Unix main return value.

\threadsafety It is not safe to call this anywhere except as the only
              function call in SDL_main.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900343"></a>

## SDL_RegisterApp

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 641 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_RegisterApp(const char * name,Uint32 style,void * hInst)
```

Комментарий исходника

```
Register a win32 window class for SDL's use.

This can be called to set the application window class at startup. It is
safe to call this multiple times, as long as every call is eventually
paired with a call to SDL_UnregisterApp, but a second registration attempt
while a previous registration is still active will be ignored, other than
to increment a counter.

Most applications do not need to, and should not, call this directly; SDL
will call it when initializing the video subsystem.

If `name` is NULL, SDL currently uses `(CS_BYTEALIGNCLIENT | CS_OWNDC)` for
the style, regardless of what is specified here.

\param name the window class name, in UTF-8 encoding. If NULL, SDL
            currently uses "SDL_app" but this isn't guaranteed.
\param style the value to use in WNDCLASSEX::style.
\param hInst the HINSTANCE to use in WNDCLASSEX::hInstance. If zero, SDL
             will use `GetModuleHandle(NULL)` instead.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900344"></a>

## SDL_UnregisterApp

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 660 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnregisterApp(void)
```

Комментарий исходника

```
Deregister the win32 window class from an SDL_RegisterApp call.

This can be called to undo the effects of SDL_RegisterApp.

Most applications do not need to, and should not, call this directly; SDL
will call it when deinitializing the video subsystem.

It is safe to call this multiple times, as long as every call is eventually
paired with a prior call to SDL_RegisterApp. The window class will only be
deregistered when the registration counter in SDL_RegisterApp decrements to
zero through calls to this function.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900345"></a>

## SDL_GDKSuspendComplete

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main.h, строка 688 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_GDKSuspendComplete(void)
```

Комментарий исходника

```
Callback from the application to let the suspend continue.

This should be called from an event watch in response to an
`SDL_EVENT_DID_ENTER_BACKGROUND` event.

When using SDL_Render, your event watch should be added _after_ creating
the `SDL_Renderer`; this allows the timing of the D3D12 command queue
suspension to execute in the correct order.

When using SDL_GPU, this should be called after calling SDL_GDKSuspendGPU.

If you're writing your own D3D12 renderer, this should be called after
calling `ID3D12CommandQueue::SuspendX`.

This function is only needed for Xbox GDK support; all other platforms will
do nothing and set an "unsupported" error message.

\threadsafety This function is not thread safe.

\since This function is available since SDL 3.2.0.

\sa SDL_AddEventWatch
```

<a id="sym-1900346"></a>

## SDL_main

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main_impl.h, строка 57 · function

```
int SDL_main(int argc,char ** argv)
```

Возвращает результат SDL_EnterAppMainCallbacks с аргументами argc, argv, SDL_AppInit, SDL_AppIterate, SDL_AppEvent, SDL_AppQuit. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 57–60

```
59 Возвращает SDL_EnterAppMainCallbacks(argc, argv, SDL_AppInit, SDL_AppIterate, SDL_AppEvent, SDL_AppQuit)
```

<a id="sym-1900347"></a>

## wmain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main_impl.h, строка 91 · function

```
int wmain(int argc,wchar_t * wargv[],wchar_t * wenvp)
```

AST · строки 91–97

```
93 Операция — (void)argc
94 Операция — (void)wargv
95 Операция — (void)wenvp
96 Возвращает SDL_RunApp(0, NULL, SDL_main, NULL)
```

<a id="sym-1900348"></a>

## main

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main_impl.h, строка 99 · function

```
int main(int argc,char * argv[])
```

AST · строки 99–104

```
101 Операция — (void)argc
102 Операция — (void)argv
103 Возвращает SDL_RunApp(0, NULL, SDL_main, NULL)
```

<a id="sym-1900349"></a>

## wWinMain

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main_impl.h, строка 116 · function

```
int WINAPI wWinMain(HINSTANCE hInst,HINSTANCE hPrev,PWSTR szCmdLine,int sw)
```

Границы Ctags · строки 116–126

```
121 Операция — (void)hInst
122 Операция — (void)hPrev
123 Операция — (void)szCmdLine
124 Операция — (void)sw
125 Возвращает SDL_RunApp(0, NULL, SDL_main, NULL)
```

<a id="sym-1900350"></a>

## main

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_main_impl.h, строка 135 · function

```
int main(int argc,char * argv[])
```

Возвращает результат SDL_RunApp с аргументами argc, argv, SDL_main, NULL. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 135–138

```
137 Возвращает SDL_RunApp(argc, argv, SDL_main, NULL)
```

<a id="sym-1900351"></a>

## SDL_ShowMessageBox

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_messagebox.h, строка 177 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ShowMessageBox(const SDL_MessageBoxData * messageboxdata,int * buttonid)
```

Комментарий исходника

```
Create a modal message box.

If your needs aren't complex, it might be easier to use
SDL_ShowSimpleMessageBox.

This function should be called on the thread that created the parent
window, or on the main thread if the messagebox has no parent. It will
block execution of that thread until the user clicks a button or closes the
messagebox.

This function may be called at any time, even before SDL_Init(). This makes
it useful for reporting errors like a failure to create a renderer or
OpenGL context.

On X11, SDL rolls its own dialog box with X11 primitives instead of a
formal toolkit like GTK+ or Qt.

Note that if SDL_Init() would fail because there isn't any available video
target, this function is likely to fail for the same reasons. If this is a
concern, check the return value from this function and fall back to writing
to stderr if you can.

\param messageboxdata the SDL_MessageBoxData structure with title, text and
                      other options.
\param buttonid the pointer to which user id of hit button should be
                copied.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ShowSimpleMessageBox
```

<a id="sym-1900352"></a>

## SDL_ShowSimpleMessageBox

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_messagebox.h, строка 221 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ShowSimpleMessageBox(SDL_MessageBoxFlags flags,const char * title,const char * message,SDL_Window * window)
```

Комментарий исходника

```
Display a simple modal message box.

If your needs aren't complex, this function is preferred over
SDL_ShowMessageBox.

`flags` may be any of the following:

- `SDL_MESSAGEBOX_ERROR`: error dialog
- `SDL_MESSAGEBOX_WARNING`: warning dialog
- `SDL_MESSAGEBOX_INFORMATION`: informational dialog

This function should be called on the thread that created the parent
window, or on the main thread if the messagebox has no parent. It will
block execution of that thread until the user clicks a button or closes the
messagebox.

This function may be called at any time, even before SDL_Init(). This makes
it useful for reporting errors like a failure to create a renderer or
OpenGL context.

On X11, SDL rolls its own dialog box with X11 primitives instead of a
formal toolkit like GTK+ or Qt.

Note that if SDL_Init() would fail because there isn't any available video
target, this function is likely to fail for the same reasons. If this is a
concern, check the return value from this function and fall back to writing
to stderr if you can.

\param flags an SDL_MessageBoxFlags value.
\param title UTF-8 title text.
\param message UTF-8 message text.
\param window the parent window, or NULL for no parent.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ShowMessageBox
```

<a id="sym-1900353"></a>

## SDL_Metal_CreateView

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_metal.h, строка 75 · prototype

```
SDL_DECLSPEC SDL_MetalView SDLCALL SDL_Metal_CreateView(SDL_Window * window)
```

Комментарий исходника

```
Create a CAMetalLayer-backed NSView/UIView and attach it to the specified
window.

On macOS, this does *not* associate a MTLDevice with the CAMetalLayer on
its own. It is up to user code to do that.

The returned handle can be casted directly to a NSView or UIView. To access
the backing CAMetalLayer, call SDL_Metal_GetLayer().

\param window the window.
\returns handle NSView or UIView.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Metal_DestroyView
\sa SDL_Metal_GetLayer
```

<a id="sym-1900354"></a>

## SDL_Metal_DestroyView

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_metal.h, строка 91 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_Metal_DestroyView(SDL_MetalView view)
```

Комментарий исходника

```
Destroy an existing SDL_MetalView object.

This should be called before SDL_DestroyWindow, if SDL_Metal_CreateView was
called after SDL_CreateWindow.

\param view the SDL_MetalView object.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_Metal_CreateView
```

<a id="sym-1900355"></a>

## SDL_Metal_GetLayer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_metal.h, строка 103 · prototype

```
SDL_DECLSPEC void * SDLCALL SDL_Metal_GetLayer(SDL_MetalView view)
```

Комментарий исходника

```
Get a pointer to the backing CAMetalLayer for the given view.

\param view the SDL_MetalView object.
\returns a pointer.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900356"></a>

## SDL_OpenURL

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_misc.h, строка 72 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_OpenURL(const char * url)
```

Комментарий исходника

```
Open a URL/URI in the browser or other appropriate external application.

Open a URL in a separate, system-provided application. How this works will
vary wildly depending on the platform. This will likely launch what makes
sense to handle a specific URL's protocol (a web browser for `http://`,
etc), but it might also be able to launch file managers for directories and
other things.

What happens when you open a URL varies wildly as well: your game window
may lose focus (and may or may not lose focus if your game was fullscreen
or grabbing input at the time). On mobile devices, your app will likely
move to the background or your process might be paused. Any given platform
may or may not handle a given URL.

If this is unimplemented (or simply unavailable) for a platform, this will
fail with an error. A successful result does not mean the URL loaded, just
that we launched _something_ to handle it (or at least believe we did).

All this to say: this function can be useful, but you should definitely
test it on every platform you target.

\param url a valid URL/URI to open. Use `file:///full/path/to/file` for
           local files, if supported.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900357"></a>

## SDL_HasMouse

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 226 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HasMouse(void)
```

Комментарий исходника

```
Return whether a mouse is currently connected.

\returns true if a mouse is connected, false otherwise.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetMice
```

<a id="sym-1900358"></a>

## SDL_GetMice

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 249 · prototype

```
SDL_DECLSPEC SDL_MouseID * SDLCALL SDL_GetMice(int * count)
```

Комментарий исходника

```
Get a list of currently connected mice.

Note that this will include any device or virtual driver that includes
mouse functionality, including some game controllers, KVM switches, etc.
You should wait for input from a device before you consider it actively in
use.

\param count a pointer filled in with the number of mice returned, may be
             NULL.
\returns a 0 terminated array of mouse instance IDs or NULL on failure;
         call SDL_GetError() for more information. This should be freed
         with SDL_free() when it is no longer needed.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetMouseNameForID
\sa SDL_HasMouse
```

<a id="sym-1900359"></a>

## SDL_GetMouseNameForID

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 266 · prototype

```
SDL_DECLSPEC const char * SDLCALL SDL_GetMouseNameForID(SDL_MouseID instance_id)
```

Комментарий исходника

```
Get the name of a mouse.

This function returns "" if the mouse doesn't have a name.

\param instance_id the mouse instance ID.
\returns the name of the selected mouse, or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetMice
```

<a id="sym-1900360"></a>

## SDL_GetMouseFocus

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 277 · prototype

```
SDL_DECLSPEC SDL_Window * SDLCALL SDL_GetMouseFocus(void)
```

Комментарий исходника

```
Get the window which currently has mouse focus.

\returns the window with mouse focus.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900361"></a>

## SDL_GetMouseState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 310 · prototype

```
SDL_DECLSPEC SDL_MouseButtonFlags SDLCALL SDL_GetMouseState(float * x,float * y)
```

Комментарий исходника

```
Query SDL's cache for the synchronous mouse button state and the
window-relative SDL-cursor position.

This function returns the cached synchronous state as SDL understands it
from the last pump of the event queue.

To query the platform for immediate asynchronous state, use
SDL_GetGlobalMouseState.

Passing non-NULL pointers to `x` or `y` will write the destination with
respective x or y coordinates relative to the focused window.

In Relative Mode, the SDL-cursor's position usually contradicts the
platform-cursor's position as manually calculated from
SDL_GetGlobalMouseState() and SDL_GetWindowPosition.

\param x a pointer to receive the SDL-cursor's x-position from the focused
         window's top left corner, can be NULL if unused.
\param y a pointer to receive the SDL-cursor's y-position from the focused
         window's top left corner, can be NULL if unused.
\returns a 32-bit bitmask of the button state that can be bitwise-compared
         against the SDL_BUTTON_MASK(X) macro.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGlobalMouseState
\sa SDL_GetRelativeMouseState
```

<a id="sym-1900362"></a>

## SDL_GetGlobalMouseState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 347 · prototype

```
SDL_DECLSPEC SDL_MouseButtonFlags SDLCALL SDL_GetGlobalMouseState(float * x,float * y)
```

Комментарий исходника

```
Query the platform for the asynchronous mouse button state and the
desktop-relative platform-cursor position.

This function immediately queries the platform for the most recent
asynchronous state, more costly than retrieving SDL's cached state in
SDL_GetMouseState().

Passing non-NULL pointers to `x` or `y` will write the destination with
respective x or y coordinates relative to the desktop.

In Relative Mode, the platform-cursor's position usually contradicts the
SDL-cursor's position as manually calculated from SDL_GetMouseState() and
SDL_GetWindowPosition.

This function can be useful if you need to track the mouse outside of a
specific window and SDL_CaptureMouse() doesn't fit your needs. For example,
it could be useful if you need to track the mouse while dragging a window,
where coordinates relative to a window might not be in sync at all times.

\param x a pointer to receive the platform-cursor's x-position from the
         desktop's top left corner, can be NULL if unused.
\param y a pointer to receive the platform-cursor's y-position from the
         desktop's top left corner, can be NULL if unused.
\returns a 32-bit bitmask of the button state that can be bitwise-compared
         against the SDL_BUTTON_MASK(X) macro.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CaptureMouse
\sa SDL_GetMouseState
\sa SDL_GetGlobalMouseState
```

<a id="sym-1900363"></a>

## SDL_GetRelativeMouseState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 382 · prototype

```
SDL_DECLSPEC SDL_MouseButtonFlags SDLCALL SDL_GetRelativeMouseState(float * x,float * y)
```

Комментарий исходника

```
Query SDL's cache for the synchronous mouse button state and accumulated
mouse delta since last call.

This function returns the cached synchronous state as SDL understands it
from the last pump of the event queue.

To query the platform for immediate asynchronous state, use
SDL_GetGlobalMouseState.

Passing non-NULL pointers to `x` or `y` will write the destination with
respective x or y deltas accumulated since the last call to this function
(or since event initialization).

This function is useful for reducing overhead by processing relative mouse
inputs in one go per-frame instead of individually per-event, at the
expense of losing the order between events within the frame (e.g. quickly
pressing and releasing a button within the same frame).

\param x a pointer to receive the x mouse delta accumulated since last
         call, can be NULL if unused.
\param y a pointer to receive the y mouse delta accumulated since last
         call, can be NULL if unused.
\returns a 32-bit bitmask of the button state that can be bitwise-compared
         against the SDL_BUTTON_MASK(X) macro.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetMouseState
\sa SDL_GetGlobalMouseState
```

<a id="sym-1900364"></a>

## SDL_WarpMouseInWindow

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 405 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_WarpMouseInWindow(SDL_Window * window,float x,float y)
```

Комментарий исходника

```
Move the mouse cursor to the given position within the window.

This function generates a mouse motion event if relative mode is not
enabled. If relative mode is enabled, you can force mouse events for the
warp by setting the SDL_HINT_MOUSE_RELATIVE_WARP_MOTION hint.

Note that this function will appear to succeed, but not actually move the
mouse when used over Microsoft Remote Desktop.

\param window the window to move the mouse into, or NULL for the current
              mouse focus.
\param x the x coordinate within the window.
\param y the y coordinate within the window.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_WarpMouseGlobal
```

<a id="sym-1900365"></a>

## SDL_WarpMouseGlobal

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 430 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WarpMouseGlobal(float x,float y)
```

Комментарий исходника

```
Move the mouse to the given position in global screen space.

This function generates a mouse motion event.

A failure of this function usually means that it is unsupported by a
platform.

Note that this function will appear to succeed, but not actually move the
mouse when used over Microsoft Remote Desktop.

\param x the x coordinate.
\param y the y coordinate.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_WarpMouseInWindow
```

<a id="sym-1900366"></a>

## SDL_SetRelativeMouseTransform

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 448 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetRelativeMouseTransform(SDL_MouseMotionTransformCallback callback,void * userdata)
```

Комментарий исходника

```
Set a user-defined function by which to transform relative mouse inputs.

This overrides the relative system scale and relative speed scale hints.
Should be called prior to enabling relative mouse mode, fails otherwise.

\param callback a callback used to transform relative mouse motion, or NULL
                for default behavior.
\param userdata a pointer that will be passed to `callback`.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.4.0.
```

<a id="sym-1900367"></a>

## SDL_SetWindowRelativeMouseMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 476 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetWindowRelativeMouseMode(SDL_Window * window,bool enabled)
```

Комментарий исходника

```
Set relative mouse mode for a window.

While the window has focus and relative mouse mode is enabled, the cursor
is hidden, the mouse position is constrained to the window, and SDL will
report continuous relative mouse motion even if the mouse is at the edge of
the window.

If you'd like to keep the mouse position fixed while in relative mode you
can use SDL_SetWindowMouseRect(). If you'd like the cursor to be at a
specific location when relative mode ends, you should use
SDL_WarpMouseInWindow() before disabling relative mode.

This function will flush any pending mouse motion for this window.

\param window the window to change.
\param enabled true to enable relative mode, false to disable.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetWindowRelativeMouseMode
```

<a id="sym-1900368"></a>

## SDL_GetWindowRelativeMouseMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 490 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_GetWindowRelativeMouseMode(SDL_Window * window)
```

Комментарий исходника

```
Query whether relative mouse mode is enabled for a window.

\param window the window to query.
\returns true if relative mode is enabled for a window or false otherwise.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetWindowRelativeMouseMode
```

<a id="sym-1900369"></a>

## SDL_CaptureMouse

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 538 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CaptureMouse(bool enabled)
```

Комментарий исходника

```
Capture the mouse and to track input outside an SDL window.

Capturing enables your app to obtain mouse events globally, instead of just
within your window. Not all video targets support this function. When
capturing is enabled, the current window will get all mouse events, but
unlike relative mode, no change is made to the cursor and it is not
restrained to your window.

This function may also deny mouse input to other windows--both those in
your application and others on the system--so you should use this function
sparingly, and in small bursts. For example, you might want to track the
mouse while the user is dragging something, until the user releases a mouse
button. It is not recommended that you capture the mouse for long periods
of time, such as the entire time your app is running. For that, you should
probably use SDL_SetWindowRelativeMouseMode() or SDL_SetWindowMouseGrab(),
depending on your goals.

While captured, mouse events still report coordinates relative to the
current (foreground) window, but those coordinates may be outside the
bounds of the window (including negative values). Capturing is only allowed
for the foreground window. If the window loses focus while capturing, the
capture will be disabled automatically.

While capturing is enabled, the current window will have the
`SDL_WINDOW_MOUSE_CAPTURE` flag set.

Please note that SDL will attempt to "auto capture" the mouse while the
user is pressing a button; this is to try and make mouse behavior more
consistent between platforms, and deal with the common case of a user
dragging the mouse outside of the window. This means that if you are
calling SDL_CaptureMouse() only to deal with this situation, you do not
have to (although it is safe to do so). If this causes problems for your
app, you can disable auto capture by setting the
`SDL_HINT_MOUSE_AUTO_CAPTURE` hint to zero.

\param enabled true to enable capturing, false to disable.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetGlobalMouseState
```

<a id="sym-1900370"></a>

## SDL_CreateCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 585 · prototype

```
SDL_DECLSPEC SDL_Cursor * SDLCALL SDL_CreateCursor(const Uint8 * data,const Uint8 * mask,int w,int h,int hot_x,int hot_y)
```

Комментарий исходника

```
Create a cursor using the specified bitmap data and mask (in MSB format).

`mask` has to be in MSB (Most Significant Bit) format.

The cursor width (`w`) must be a multiple of 8 bits.

The cursor is created in black and white according to the following:

- data=0, mask=1: white
- data=1, mask=1: black
- data=0, mask=0: transparent
- data=1, mask=0: inverted color if possible, black if not.

Cursors created with this function must be freed with SDL_DestroyCursor().

If you want to have a color cursor, or create your cursor from an
SDL_Surface, you should use SDL_CreateColorCursor(). Alternately, you can
hide the cursor and draw your own as part of your game's rendering, but it
will be bound to the framerate.

Also, SDL_CreateSystemCursor() is available, which provides several
readily-available system cursors to pick from.

\param data the color value for each pixel of the cursor.
\param mask the mask value for each pixel of the cursor.
\param w the width of the cursor.
\param h the height of the cursor.
\param hot_x the x-axis offset from the left of the cursor image to the
             mouse x position, in the range of 0 to `w` - 1.
\param hot_y the y-axis offset from the top of the cursor image to the
             mouse y position, in the range of 0 to `h` - 1.
\returns a new cursor with the specified parameters on success or NULL on
         failure; call SDL_GetError() for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateAnimatedCursor
\sa SDL_CreateColorCursor
\sa SDL_CreateSystemCursor
\sa SDL_DestroyCursor
\sa SDL_SetCursor
```

<a id="sym-1900371"></a>

## SDL_CreateColorCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 622 · prototype

```
SDL_DECLSPEC SDL_Cursor * SDLCALL SDL_CreateColorCursor(SDL_Surface * surface,int hot_x,int hot_y)
```

Комментарий исходника

```
Create a color cursor.

If this function is passed a surface with alternate representations added
with SDL_AddSurfaceAlternateImage(), the surface will be interpreted as the
content to be used for 100% display scale, and the alternate
representations will be used for high DPI situations if
SDL_HINT_MOUSE_DPI_SCALE_CURSORS is enabled. For example, if the original
surface is 32x32, then on a 2x macOS display or 200% display scale on
Windows, a 64x64 version of the image will be used, if available. If a
matching version of the image isn't available, the closest larger size
image will be downscaled to the appropriate size and be used instead, if
available. Otherwise, the closest smaller image will be upscaled and be
used instead.

\param surface an SDL_Surface structure representing the cursor image.
\param hot_x the x position of the cursor hot spot.
\param hot_y the y position of the cursor hot spot.
\returns the new cursor on success or NULL on failure; call SDL_GetError()
         for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_AddSurfaceAlternateImage
\sa SDL_CreateAnimatedCursor
\sa SDL_CreateCursor
\sa SDL_CreateSystemCursor
\sa SDL_DestroyCursor
\sa SDL_SetCursor
```

<a id="sym-1900372"></a>

## SDL_CreateAnimatedCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 672 · prototype

```
SDL_DECLSPEC SDL_Cursor * SDLCALL SDL_CreateAnimatedCursor(SDL_CursorFrameInfo * frames,int frame_count,int hot_x,int hot_y)
```

Комментарий исходника

```
Create an animated color cursor.

Animated cursors are composed of a sequential array of frames, specified as
surfaces and durations in an array of SDL_CursorFrameInfo structs. The hot
spot coordinates are universal to all frames, and all frames must have the
same dimensions.

Frame durations are specified in milliseconds. A duration of 0 implies an
infinite frame time, and the animation will stop on that frame. To create a
one-shot animation, set the duration of the last frame in the sequence to
0.

If this function is passed surfaces with alternate representations added
with SDL_AddSurfaceAlternateImage(), the surfaces will be interpreted as
the content to be used for 100% display scale, and the alternate
representations will be used for high DPI situations. For example, if the
original surfaces are 32x32, then on a 2x macOS display or 200% display
scale on Windows, a 64x64 version of the image will be used, if available.
If a matching version of the image isn't available, the closest larger size
image will be downscaled to the appropriate size and be used instead, if
available. Otherwise, the closest smaller image will be upscaled and be
used instead.

If the underlying platform does not support animated cursors, this function
will fall back to creating a static color cursor using the first frame in
the sequence.

\param frames an array of cursor images composing the animation.
\param frame_count the number of frames in the sequence.
\param hot_x the x position of the cursor hot spot.
\param hot_y the y position of the cursor hot spot.
\returns the new cursor on success or NULL on failure; call SDL_GetError()
         for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.4.0.

\sa SDL_AddSurfaceAlternateImage
\sa SDL_CreateCursor
\sa SDL_CreateColorCursor
\sa SDL_CreateSystemCursor
\sa SDL_DestroyCursor
\sa SDL_SetCursor
```

<a id="sym-1900373"></a>

## SDL_CreateSystemCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 690 · prototype

```
SDL_DECLSPEC SDL_Cursor * SDLCALL SDL_CreateSystemCursor(SDL_SystemCursor id)
```

Комментарий исходника

```
Create a system cursor.

\param id an SDL_SystemCursor enum value.
\returns a cursor on success or NULL on failure; call SDL_GetError() for
         more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_DestroyCursor
```

<a id="sym-1900374"></a>

## SDL_SetCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 710 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_SetCursor(SDL_Cursor * cursor)
```

Комментарий исходника

```
Set the active cursor.

This function sets the currently active cursor to the specified one. If the
cursor is currently visible, the change will be immediately represented on
the display. SDL_SetCursor(NULL) can be used to force cursor redraw, if
this is desired for any reason.

\param cursor a cursor to make active.
\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_GetCursor
```

<a id="sym-1900375"></a>

## SDL_GetCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 726 · prototype

```
SDL_DECLSPEC SDL_Cursor * SDLCALL SDL_GetCursor(void)
```

Комментарий исходника

```
Get the active cursor.

This function returns a pointer to the current cursor which is owned by the
library. It is not necessary to free the cursor with SDL_DestroyCursor().

\returns the active cursor or NULL if there is no mouse.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetCursor
```

<a id="sym-1900376"></a>

## SDL_GetDefaultCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 741 · prototype

```
SDL_DECLSPEC SDL_Cursor * SDLCALL SDL_GetDefaultCursor(void)
```

Комментарий исходника

```
Get the default cursor.

You do not have to call SDL_DestroyCursor() on the return value, but it is
safe to do so.

\returns the default cursor on success or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900377"></a>

## SDL_DestroyCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 760 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyCursor(SDL_Cursor * cursor)
```

Комментарий исходника

```
Free a previously-created cursor.

Use this function to free cursor resources created with SDL_CreateCursor(),
SDL_CreateColorCursor() or SDL_CreateSystemCursor().

\param cursor the cursor to free.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateAnimatedCursor
\sa SDL_CreateColorCursor
\sa SDL_CreateCursor
\sa SDL_CreateSystemCursor
```

<a id="sym-1900378"></a>

## SDL_ShowCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 775 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ShowCursor(void)
```

Комментарий исходника

```
Show the cursor.

\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CursorVisible
\sa SDL_HideCursor
```

<a id="sym-1900379"></a>

## SDL_HideCursor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 790 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_HideCursor(void)
```

Комментарий исходника

```
Hide the cursor.

\returns true on success or false on failure; call SDL_GetError() for more
         information.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CursorVisible
\sa SDL_ShowCursor
```

<a id="sym-1900380"></a>

## SDL_CursorVisible

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mouse.h, строка 805 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_CursorVisible(void)
```

Комментарий исходника

```
Return whether the cursor is currently being shown.

\returns `true` if the cursor is being shown, or `false` if the cursor is
         hidden.

\threadsafety This function should only be called on the main thread.

\since This function is available since SDL 3.2.0.

\sa SDL_HideCursor
\sa SDL_ShowCursor
```

<a id="sym-1900381"></a>

## SDL_CreateMutex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 320 · prototype

```
SDL_DECLSPEC SDL_Mutex * SDLCALL SDL_CreateMutex(void)
```

Комментарий исходника

```
Create a new mutex.

All newly-created mutexes begin in the _unlocked_ state.

Calls to SDL_LockMutex() will not return while the mutex is locked by
another thread. See SDL_TryLockMutex() to attempt to lock without blocking.

SDL mutexes are reentrant.

\returns the initialized and unlocked mutex or NULL on failure; call
         SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_DestroyMutex
\sa SDL_LockMutex
\sa SDL_TryLockMutex
\sa SDL_UnlockMutex
```

<a id="sym-1900382"></a>

## SDL_LockMutex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 346 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LockMutex(SDL_Mutex * mutex)
```

Комментарий исходника

```
Lock the mutex.

This will block until the mutex is available, which is to say it is in the
unlocked state and the OS has chosen the caller as the next thread to lock
it. Of all threads waiting to lock the mutex, only one may do so at a time.

It is legal for the owning thread to lock an already-locked mutex. It must
unlock it the same number of times before it is actually made available for
other threads in the system (this is known as a "recursive mutex").

This function does not fail; if mutex is NULL, it will return immediately
having locked nothing. If the mutex is valid, this function will always
block until it can lock the mutex, and return with it locked.

\param mutex the mutex to lock.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_TryLockMutex
\sa SDL_UnlockMutex
```

<a id="sym-1900383"></a>

## SDL_TryLockMutex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 369 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_TryLockMutex(SDL_Mutex * mutex)
```

Комментарий исходника

```
Try to lock a mutex without blocking.

This works just like SDL_LockMutex(), but if the mutex is not available,
this function returns false immediately.

This technique is useful if you need exclusive access to a resource but
don't want to wait for it, and will return to it to try again later.

This function returns true if passed a NULL mutex.

\param mutex the mutex to try to lock.
\returns true on success, false if the mutex would block.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockMutex
\sa SDL_UnlockMutex
```

<a id="sym-1900384"></a>

## SDL_UnlockMutex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 391 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnlockMutex(SDL_Mutex * mutex)
```

Комментарий исходника

```
Unlock the mutex.

It is legal for the owning thread to lock an already-locked mutex. It must
unlock it the same number of times before it is actually made available for
other threads in the system (this is known as a "recursive mutex").

It is illegal to unlock a mutex that has not been locked by the current
thread, and doing so results in undefined behavior.

\param mutex the mutex to unlock.

\threadsafety This call must be paired with a previous locking call on the
              same thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockMutex
\sa SDL_TryLockMutex
```

<a id="sym-1900385"></a>

## SDL_DestroyMutex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 410 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyMutex(SDL_Mutex * mutex)
```

Комментарий исходника

```
Destroy a mutex created with SDL_CreateMutex().

This function must be called on any mutex that is no longer needed. Failure
to destroy a mutex will result in a system memory or resource leak. While
it is safe to destroy a mutex that is _unlocked_, it is not safe to attempt
to destroy a locked mutex, and may result in undefined behavior depending
on the platform.

\param mutex the mutex to destroy.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateMutex
```

<a id="sym-1900386"></a>

## SDL_CreateRWLock

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 482 · prototype

```
SDL_DECLSPEC SDL_RWLock * SDLCALL SDL_CreateRWLock(void)
```

Комментарий исходника

```
Create a new read/write lock.

A read/write lock is useful for situations where you have multiple threads
trying to access a resource that is rarely updated. All threads requesting
a read-only lock will be allowed to run in parallel; if a thread requests a
write lock, it will be provided exclusive access. This makes it safe for
multiple threads to use a resource at the same time if they promise not to
change it, and when it has to be changed, the rwlock will serve as a
gateway to make sure those changes can be made safely.

In the right situation, a rwlock can be more efficient than a mutex, which
only lets a single thread proceed at a time, even if it won't be modifying
the data.

All newly-created read/write locks begin in the _unlocked_ state.

Calls to SDL_LockRWLockForReading() and SDL_LockRWLockForWriting will not
return while the rwlock is locked _for writing_ by another thread. See
SDL_TryLockRWLockForReading() and SDL_TryLockRWLockForWriting() to attempt
to lock without blocking.

SDL read/write locks are only recursive for read-only locks! They are not
guaranteed to be fair, or provide access in a FIFO manner! They are not
guaranteed to favor writers. You may not lock a rwlock for both read-only
and write access at the same time from the same thread (so you can't
promote your read-only lock to a write lock without unlocking first).

\returns the initialized and unlocked read/write lock or NULL on failure;
         call SDL_GetError() for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_DestroyRWLock
\sa SDL_LockRWLockForReading
\sa SDL_LockRWLockForWriting
\sa SDL_TryLockRWLockForReading
\sa SDL_TryLockRWLockForWriting
\sa SDL_UnlockRWLock
```

<a id="sym-1900387"></a>

## SDL_LockRWLockForReading

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 521 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LockRWLockForReading(SDL_RWLock * rwlock)
```

Комментарий исходника

```
Lock the read/write lock for _read only_ operations.

This will block until the rwlock is available, which is to say it is not
locked for writing by any other thread. Of all threads waiting to lock the
rwlock, all may do so at the same time as long as they are requesting
read-only access; if a thread wants to lock for writing, only one may do so
at a time, and no other threads, read-only or not, may hold the lock at the
same time.

It is legal for the owning thread to lock an already-locked rwlock for
reading. It must unlock it the same number of times before it is actually
made available for other threads in the system (this is known as a
"recursive rwlock").

Note that locking for writing is not recursive (this is only available to
read-only locks).

It is illegal to request a read-only lock from a thread that already holds
the write lock. Doing so results in undefined behavior. Unlock the write
lock before requesting a read-only lock. (But, of course, if you have the
write lock, you don't need further locks to read in any case.)

This function does not fail; if rwlock is NULL, it will return immediately
having locked nothing. If the rwlock is valid, this function will always
block until it can lock the mutex, and return with it locked.

\param rwlock the read/write lock to lock.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockRWLockForWriting
\sa SDL_TryLockRWLockForReading
\sa SDL_UnlockRWLock
```

<a id="sym-1900388"></a>

## SDL_LockRWLockForWriting

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 554 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_LockRWLockForWriting(SDL_RWLock * rwlock)
```

Комментарий исходника

```
Lock the read/write lock for _write_ operations.

This will block until the rwlock is available, which is to say it is not
locked for reading or writing by any other thread. Only one thread may hold
the lock when it requests write access; all other threads, whether they
also want to write or only want read-only access, must wait until the
writer thread has released the lock.

It is illegal for the owning thread to lock an already-locked rwlock for
writing (read-only may be locked recursively, writing can not). Doing so
results in undefined behavior.

It is illegal to request a write lock from a thread that already holds a
read-only lock. Doing so results in undefined behavior. Unlock the
read-only lock before requesting a write lock.

This function does not fail; if rwlock is NULL, it will return immediately
having locked nothing. If the rwlock is valid, this function will always
block until it can lock the mutex, and return with it locked.

\param rwlock the read/write lock to lock.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockRWLockForReading
\sa SDL_TryLockRWLockForWriting
\sa SDL_UnlockRWLock
```

<a id="sym-1900389"></a>

## SDL_TryLockRWLockForReading

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 581 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_TryLockRWLockForReading(SDL_RWLock * rwlock)
```

Комментарий исходника

```
Try to lock a read/write lock _for reading_ without blocking.

This works just like SDL_LockRWLockForReading(), but if the rwlock is not
available, then this function returns false immediately.

This technique is useful if you need access to a resource but don't want to
wait for it, and will return to it to try again later.

Trying to lock for read-only access can succeed if other threads are
holding read-only locks, as this won't prevent access.

This function returns true if passed a NULL rwlock.

\param rwlock the rwlock to try to lock.
\returns true on success, false if the lock would block.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockRWLockForReading
\sa SDL_TryLockRWLockForWriting
\sa SDL_UnlockRWLock
```

<a id="sym-1900390"></a>

## SDL_TryLockRWLockForWriting

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 613 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_TryLockRWLockForWriting(SDL_RWLock * rwlock)
```

Комментарий исходника

```
Try to lock a read/write lock _for writing_ without blocking.

This works just like SDL_LockRWLockForWriting(), but if the rwlock is not
available, then this function returns false immediately.

This technique is useful if you need exclusive access to a resource but
don't want to wait for it, and will return to it to try again later.

It is illegal for the owning thread to lock an already-locked rwlock for
writing (read-only may be locked recursively, writing can not). Doing so
results in undefined behavior.

It is illegal to request a write lock from a thread that already holds a
read-only lock. Doing so results in undefined behavior. Unlock the
read-only lock before requesting a write lock.

This function returns true if passed a NULL rwlock.

\param rwlock the rwlock to try to lock.
\returns true on success, false if the lock would block.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockRWLockForWriting
\sa SDL_TryLockRWLockForReading
\sa SDL_UnlockRWLock
```

<a id="sym-1900391"></a>

## SDL_UnlockRWLock

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 641 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_UnlockRWLock(SDL_RWLock * rwlock)
```

Комментарий исходника

```
Unlock the read/write lock.

Use this function to unlock the rwlock, whether it was locked for read-only
or write operations.

It is legal for the owning thread to lock an already-locked read-only lock.
It must unlock it the same number of times before it is actually made
available for other threads in the system (this is known as a "recursive
rwlock").

It is illegal to unlock a rwlock that has not been locked by the current
thread, and doing so results in undefined behavior.

\param rwlock the rwlock to unlock.

\threadsafety This call must be paired with a previous locking call on the
              same thread.

\since This function is available since SDL 3.2.0.

\sa SDL_LockRWLockForReading
\sa SDL_LockRWLockForWriting
\sa SDL_TryLockRWLockForReading
\sa SDL_TryLockRWLockForWriting
```

<a id="sym-1900392"></a>

## SDL_DestroyRWLock

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 660 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyRWLock(SDL_RWLock * rwlock)
```

Комментарий исходника

```
Destroy a read/write lock created with SDL_CreateRWLock().

This function must be called on any read/write lock that is no longer
needed. Failure to destroy a rwlock will result in a system memory or
resource leak. While it is safe to destroy a rwlock that is _unlocked_, it
is not safe to attempt to destroy a locked rwlock, and may result in
undefined behavior depending on the platform.

\param rwlock the rwlock to destroy.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateRWLock
```

<a id="sym-1900393"></a>

## SDL_CreateSemaphore

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 710 · prototype

```
SDL_DECLSPEC SDL_Semaphore * SDLCALL SDL_CreateSemaphore(Uint32 initial_value)
```

Комментарий исходника

```
Create a semaphore.

This function creates a new semaphore and initializes it with the value
`initial_value`. Each wait operation on the semaphore will atomically
decrement the semaphore value and potentially block if the semaphore value
is 0. Each post operation will atomically increment the semaphore value and
wake waiting threads and allow them to retry the wait operation.

\param initial_value the starting value of the semaphore.
\returns a new semaphore or NULL on failure; call SDL_GetError() for more
         information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_DestroySemaphore
\sa SDL_SignalSemaphore
\sa SDL_TryWaitSemaphore
\sa SDL_GetSemaphoreValue
\sa SDL_WaitSemaphore
\sa SDL_WaitSemaphoreTimeout
```

<a id="sym-1900394"></a>

## SDL_DestroySemaphore

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 726 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroySemaphore(SDL_Semaphore * sem)
```

Комментарий исходника

```
Destroy a semaphore.

It is not safe to destroy a semaphore if there are threads currently
waiting on it.

\param sem the semaphore to destroy.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateSemaphore
```

<a id="sym-1900395"></a>

## SDL_WaitSemaphore

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 748 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_WaitSemaphore(SDL_Semaphore * sem)
```

Комментарий исходника

```
Wait until a semaphore has a positive value and then decrements it.

This function suspends the calling thread until the semaphore pointed to by
`sem` has a positive value, and then atomically decrement the semaphore
value.

This function is the equivalent of calling SDL_WaitSemaphoreTimeout() with
a time length of -1.

\param sem the semaphore wait on.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SignalSemaphore
\sa SDL_TryWaitSemaphore
\sa SDL_WaitSemaphoreTimeout
```

<a id="sym-1900396"></a>

## SDL_TryWaitSemaphore

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 769 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_TryWaitSemaphore(SDL_Semaphore * sem)
```

Комментарий исходника

```
See if a semaphore has a positive value and decrement it if it does.

This function checks to see if the semaphore pointed to by `sem` has a
positive value and atomically decrements the semaphore value if it does. If
the semaphore doesn't have a positive value, the function immediately
returns false.

\param sem the semaphore to wait on.
\returns true if the wait succeeds, false if the wait would block.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SignalSemaphore
\sa SDL_WaitSemaphore
\sa SDL_WaitSemaphoreTimeout
```

<a id="sym-1900397"></a>

## SDL_WaitSemaphoreTimeout

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 791 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitSemaphoreTimeout(SDL_Semaphore * sem,Sint32 timeoutMS)
```

Комментарий исходника

```
Wait until a semaphore has a positive value and then decrements it.

This function suspends the calling thread until either the semaphore
pointed to by `sem` has a positive value or the specified time has elapsed.
If the call is successful it will atomically decrement the semaphore value.

\param sem the semaphore to wait on.
\param timeoutMS the length of the timeout, in milliseconds, or -1 to wait
                 indefinitely.
\returns true if the wait succeeds or false if the wait times out.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SignalSemaphore
\sa SDL_TryWaitSemaphore
\sa SDL_WaitSemaphore
```

<a id="sym-1900398"></a>

## SDL_SignalSemaphore

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 806 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SignalSemaphore(SDL_Semaphore * sem)
```

Комментарий исходника

```
Atomically increment a semaphore's value and wake waiting threads.

\param sem the semaphore to increment.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_TryWaitSemaphore
\sa SDL_WaitSemaphore
\sa SDL_WaitSemaphoreTimeout
```

<a id="sym-1900399"></a>

## SDL_GetSemaphoreValue

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 818 · prototype

```
SDL_DECLSPEC Uint32 SDLCALL SDL_GetSemaphoreValue(SDL_Semaphore * sem)
```

Комментарий исходника

```
Get the current value of a semaphore.

\param sem the semaphore to query.
\returns the current value of the semaphore.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.
```

<a id="sym-1900400"></a>

## SDL_CreateCondition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 859 · prototype

```
SDL_DECLSPEC SDL_Condition * SDLCALL SDL_CreateCondition(void)
```

Комментарий исходника

```
Create a condition variable.

\returns a new condition variable or NULL on failure; call SDL_GetError()
         for more information.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BroadcastCondition
\sa SDL_SignalCondition
\sa SDL_WaitCondition
\sa SDL_WaitConditionTimeout
\sa SDL_DestroyCondition
```

<a id="sym-1900401"></a>

## SDL_DestroyCondition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 872 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_DestroyCondition(SDL_Condition * cond)
```

Комментарий исходника

```
Destroy a condition variable.

\param cond the condition variable to destroy.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_CreateCondition
```

<a id="sym-1900402"></a>

## SDL_SignalCondition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 887 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SignalCondition(SDL_Condition * cond)
```

Комментарий исходника

```
Restart one of the threads that are waiting on the condition variable.

\param cond the condition variable to signal.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BroadcastCondition
\sa SDL_WaitCondition
\sa SDL_WaitConditionTimeout
```

<a id="sym-1900403"></a>

## SDL_BroadcastCondition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 902 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_BroadcastCondition(SDL_Condition * cond)
```

Комментарий исходника

```
Restart all threads that are waiting on the condition variable.

\param cond the condition variable to signal.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SignalCondition
\sa SDL_WaitCondition
\sa SDL_WaitConditionTimeout
```

<a id="sym-1900404"></a>

## SDL_WaitCondition

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 930 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_WaitCondition(SDL_Condition * cond,SDL_Mutex * mutex)
```

Комментарий исходника

```
Wait until a condition variable is signaled.

This function unlocks the specified `mutex` and waits for another thread to
call SDL_SignalCondition() or SDL_BroadcastCondition() on the condition
variable `cond`. Once the condition variable is signaled, the mutex is
re-locked and the function returns.

The mutex must be locked before calling this function. Locking the mutex
recursively (more than once) is not supported and leads to undefined
behavior.

This function is the equivalent of calling SDL_WaitConditionTimeout() with
a time length of -1.

\param cond the condition variable to wait on.
\param mutex the mutex used to coordinate thread access.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BroadcastCondition
\sa SDL_SignalCondition
\sa SDL_WaitConditionTimeout
```

<a id="sym-1900405"></a>

## SDL_WaitConditionTimeout

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 960 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_WaitConditionTimeout(SDL_Condition * cond,SDL_Mutex * mutex,Sint32 timeoutMS)
```

Комментарий исходника

```
Wait until a condition variable is signaled or a certain time has passed.

This function unlocks the specified `mutex` and waits for another thread to
call SDL_SignalCondition() or SDL_BroadcastCondition() on the condition
variable `cond`, or for the specified time to elapse. Once the condition
variable is signaled or the time elapsed, the mutex is re-locked and the
function returns.

The mutex must be locked before calling this function. Locking the mutex
recursively (more than once) is not supported and leads to undefined
behavior.

\param cond the condition variable to wait on.
\param mutex the mutex used to coordinate thread access.
\param timeoutMS the maximum time to wait, in milliseconds, or -1 to wait
                 indefinitely.
\returns true if the condition variable is signaled, false if the condition
         is not signaled in the allotted time.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_BroadcastCondition
\sa SDL_SignalCondition
\sa SDL_WaitCondition
```

<a id="sym-1900406"></a>

## SDL_ShouldInit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 1067 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ShouldInit(SDL_InitState * state)
```

Комментарий исходника

```
Return whether initialization should be done.

This function checks the passed in state and if initialization should be
done, sets the status to `SDL_INIT_STATUS_INITIALIZING` and returns true.
If another thread is already modifying this state, it will wait until
that's done before returning.

If this function returns true, the calling code must call
SDL_SetInitialized() to complete the initialization.

\param state the initialization state to check.
\returns true if initialization needs to be done, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetInitialized
\sa SDL_ShouldQuit
```

<a id="sym-1900407"></a>

## SDL_ShouldQuit

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 1088 · prototype

```
SDL_DECLSPEC bool SDLCALL SDL_ShouldQuit(SDL_InitState * state)
```

Комментарий исходника

```
Return whether cleanup should be done.

This function checks the passed in state and if cleanup should be done,
sets the status to `SDL_INIT_STATUS_UNINITIALIZING` and returns true.

If this function returns true, the calling code must call
SDL_SetInitialized() to complete the cleanup.

\param state the initialization state to check.
\returns true if cleanup needs to be done, false otherwise.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_SetInitialized
\sa SDL_ShouldInit
```

<a id="sym-1900408"></a>

## SDL_SetInitialized

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_mutex.h, строка 1107 · prototype

```
SDL_DECLSPEC void SDLCALL SDL_SetInitialized(SDL_InitState * state,bool initialized)
```

Комментарий исходника

```
Finish an initialization state transition.

This function sets the status of the passed in state to
`SDL_INIT_STATUS_INITIALIZED` or `SDL_INIT_STATUS_UNINITIALIZED` and allows
any threads waiting for the status to proceed.

\param state the initialization state to check.
\param initialized the new initialization state.

\threadsafety It is safe to call this function from any thread.

\since This function is available since SDL 3.2.0.

\sa SDL_ShouldInit
\sa SDL_ShouldQuit
```

<a id="sym-1900409"></a>

## glClearIndex

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 787 · prototype

```
GLAPI void GLAPIENTRY glClearIndex(GLfloat c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900410"></a>

## glClearColor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 789 · prototype

```
GLAPI void GLAPIENTRY glClearColor(GLclampf red,GLclampf green,GLclampf blue,GLclampf alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900411"></a>

## glClear

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 791 · prototype

```
GLAPI void GLAPIENTRY glClear(GLbitfield mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900412"></a>

## glIndexMask

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 793 · prototype

```
GLAPI void GLAPIENTRY glIndexMask(GLuint mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900413"></a>

## glColorMask

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 795 · prototype

```
GLAPI void GLAPIENTRY glColorMask(GLboolean red,GLboolean green,GLboolean blue,GLboolean alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900414"></a>

## glAlphaFunc

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 797 · prototype

```
GLAPI void GLAPIENTRY glAlphaFunc(GLenum func,GLclampf ref)
```

[Одноимённые определения макроса](macros.md#macro-2295)

<a id="sym-1900415"></a>

## glBlendFunc

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 799 · prototype

```
GLAPI void GLAPIENTRY glBlendFunc(GLenum sfactor,GLenum dfactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900416"></a>

## glLogicOp

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 801 · prototype

```
GLAPI void GLAPIENTRY glLogicOp(GLenum opcode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900417"></a>

## glCullFace

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 803 · prototype

```
GLAPI void GLAPIENTRY glCullFace(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900418"></a>

## glFrontFace

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 805 · prototype

```
GLAPI void GLAPIENTRY glFrontFace(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900419"></a>

## glPointSize

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 807 · prototype

```
GLAPI void GLAPIENTRY glPointSize(GLfloat size)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900420"></a>

## glLineWidth

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 809 · prototype

```
GLAPI void GLAPIENTRY glLineWidth(GLfloat width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900421"></a>

## glLineStipple

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 811 · prototype

```
GLAPI void GLAPIENTRY glLineStipple(GLint factor,GLushort pattern)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900422"></a>

## glPolygonMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 813 · prototype

```
GLAPI void GLAPIENTRY glPolygonMode(GLenum face,GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900423"></a>

## glPolygonOffset

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 815 · prototype

```
GLAPI void GLAPIENTRY glPolygonOffset(GLfloat factor,GLfloat units)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900424"></a>

## glPolygonStipple

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 817 · prototype

```
GLAPI void GLAPIENTRY glPolygonStipple(const GLubyte * mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900425"></a>

## glGetPolygonStipple

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 819 · prototype

```
GLAPI void GLAPIENTRY glGetPolygonStipple(GLubyte * mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900426"></a>

## glEdgeFlag

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 821 · prototype

```
GLAPI void GLAPIENTRY glEdgeFlag(GLboolean flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900427"></a>

## glEdgeFlagv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 823 · prototype

```
GLAPI void GLAPIENTRY glEdgeFlagv(const GLboolean * flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900428"></a>

## glScissor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 825 · prototype

```
GLAPI void GLAPIENTRY glScissor(GLint x,GLint y,GLsizei width,GLsizei height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900429"></a>

## glClipPlane

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 827 · prototype

```
GLAPI void GLAPIENTRY glClipPlane(GLenum plane,const GLdouble * equation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900430"></a>

## glGetClipPlane

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 829 · prototype

```
GLAPI void GLAPIENTRY glGetClipPlane(GLenum plane,GLdouble * equation)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900431"></a>

## glDrawBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 831 · prototype

```
GLAPI void GLAPIENTRY glDrawBuffer(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900432"></a>

## glReadBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 833 · prototype

```
GLAPI void GLAPIENTRY glReadBuffer(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900433"></a>

## glEnable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 835 · prototype

```
GLAPI void GLAPIENTRY glEnable(GLenum cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900434"></a>

## glDisable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 837 · prototype

```
GLAPI void GLAPIENTRY glDisable(GLenum cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900435"></a>

## glIsEnabled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 839 · prototype

```
GLAPI GLboolean GLAPIENTRY glIsEnabled(GLenum cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900436"></a>

## glEnableClientState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 842 · prototype

```
GLAPI void GLAPIENTRY glEnableClientState(GLenum cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900437"></a>

## glDisableClientState

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 844 · prototype

```
GLAPI void GLAPIENTRY glDisableClientState(GLenum cap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900438"></a>

## glGetBooleanv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 847 · prototype

```
GLAPI void GLAPIENTRY glGetBooleanv(GLenum pname,GLboolean * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900439"></a>

## glGetDoublev

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 849 · prototype

```
GLAPI void GLAPIENTRY glGetDoublev(GLenum pname,GLdouble * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900440"></a>

## glGetFloatv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 851 · prototype

```
GLAPI void GLAPIENTRY glGetFloatv(GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900441"></a>

## glGetIntegerv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 853 · prototype

```
GLAPI void GLAPIENTRY glGetIntegerv(GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900442"></a>

## glPushAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 856 · prototype

```
GLAPI void GLAPIENTRY glPushAttrib(GLbitfield mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900443"></a>

## glPopAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 858 · prototype

```
GLAPI void GLAPIENTRY glPopAttrib(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900444"></a>

## glPushClientAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 861 · prototype

```
GLAPI void GLAPIENTRY glPushClientAttrib(GLbitfield mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900445"></a>

## glPopClientAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 863 · prototype

```
GLAPI void GLAPIENTRY glPopClientAttrib(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900446"></a>

## glRenderMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 866 · prototype

```
GLAPI GLint GLAPIENTRY glRenderMode(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900447"></a>

## glGetError

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 868 · prototype

```
GLAPI GLenum GLAPIENTRY glGetError(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900448"></a>

## glGetString

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 870 · prototype

```
GLAPI const GLubyte * GLAPIENTRY glGetString(GLenum name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900449"></a>

## glFinish

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 872 · prototype

```
GLAPI void GLAPIENTRY glFinish(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900450"></a>

## glFlush

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 874 · prototype

```
GLAPI void GLAPIENTRY glFlush(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900451"></a>

## glHint

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 876 · prototype

```
GLAPI void GLAPIENTRY glHint(GLenum target,GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900452"></a>

## glClearDepth

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 883 · prototype

```
GLAPI void GLAPIENTRY glClearDepth(GLclampd depth)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900453"></a>

## glDepthFunc

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 885 · prototype

```
GLAPI void GLAPIENTRY glDepthFunc(GLenum func)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900454"></a>

## glDepthMask

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 887 · prototype

```
GLAPI void GLAPIENTRY glDepthMask(GLboolean flag)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900455"></a>

## glDepthRange

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 889 · prototype

```
GLAPI void GLAPIENTRY glDepthRange(GLclampd near_val,GLclampd far_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900456"></a>

## glClearAccum

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 896 · prototype

```
GLAPI void GLAPIENTRY glClearAccum(GLfloat red,GLfloat green,GLfloat blue,GLfloat alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900457"></a>

## glAccum

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 898 · prototype

```
GLAPI void GLAPIENTRY glAccum(GLenum op,GLfloat value)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900458"></a>

## glMatrixMode

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 905 · prototype

```
GLAPI void GLAPIENTRY glMatrixMode(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900459"></a>

## glOrtho

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 907 · prototype

```
GLAPI void GLAPIENTRY glOrtho(GLdouble left,GLdouble right,GLdouble bottom,GLdouble top,GLdouble near_val,GLdouble far_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900460"></a>

## glFrustum

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 911 · prototype

```
GLAPI void GLAPIENTRY glFrustum(GLdouble left,GLdouble right,GLdouble bottom,GLdouble top,GLdouble near_val,GLdouble far_val)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900461"></a>

## glViewport

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 915 · prototype

```
GLAPI void GLAPIENTRY glViewport(GLint x,GLint y,GLsizei width,GLsizei height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900462"></a>

## glPushMatrix

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 918 · prototype

```
GLAPI void GLAPIENTRY glPushMatrix(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900463"></a>

## glPopMatrix

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 920 · prototype

```
GLAPI void GLAPIENTRY glPopMatrix(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900464"></a>

## glLoadIdentity

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 922 · prototype

```
GLAPI void GLAPIENTRY glLoadIdentity(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900465"></a>

## glLoadMatrixd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 924 · prototype

```
GLAPI void GLAPIENTRY glLoadMatrixd(const GLdouble * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900466"></a>

## glLoadMatrixf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 925 · prototype

```
GLAPI void GLAPIENTRY glLoadMatrixf(const GLfloat * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900467"></a>

## glMultMatrixd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 927 · prototype

```
GLAPI void GLAPIENTRY glMultMatrixd(const GLdouble * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900468"></a>

## glMultMatrixf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 928 · prototype

```
GLAPI void GLAPIENTRY glMultMatrixf(const GLfloat * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900469"></a>

## glRotated

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 930 · prototype

```
GLAPI void GLAPIENTRY glRotated(GLdouble angle,GLdouble x,GLdouble y,GLdouble z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900470"></a>

## glRotatef

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 932 · prototype

```
GLAPI void GLAPIENTRY glRotatef(GLfloat angle,GLfloat x,GLfloat y,GLfloat z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900471"></a>

## glScaled

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 935 · prototype

```
GLAPI void GLAPIENTRY glScaled(GLdouble x,GLdouble y,GLdouble z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900472"></a>

## glScalef

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 936 · prototype

```
GLAPI void GLAPIENTRY glScalef(GLfloat x,GLfloat y,GLfloat z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900473"></a>

## glTranslated

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 938 · prototype

```
GLAPI void GLAPIENTRY glTranslated(GLdouble x,GLdouble y,GLdouble z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900474"></a>

## glTranslatef

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 939 · prototype

```
GLAPI void GLAPIENTRY glTranslatef(GLfloat x,GLfloat y,GLfloat z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900475"></a>

## glIsList

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 946 · prototype

```
GLAPI GLboolean GLAPIENTRY glIsList(GLuint list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900476"></a>

## glDeleteLists

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 948 · prototype

```
GLAPI void GLAPIENTRY glDeleteLists(GLuint list,GLsizei range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900477"></a>

## glGenLists

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 950 · prototype

```
GLAPI GLuint GLAPIENTRY glGenLists(GLsizei range)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900478"></a>

## glNewList

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 952 · prototype

```
GLAPI void GLAPIENTRY glNewList(GLuint list,GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900479"></a>

## glEndList

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 954 · prototype

```
GLAPI void GLAPIENTRY glEndList(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900480"></a>

## glCallList

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 956 · prototype

```
GLAPI void GLAPIENTRY glCallList(GLuint list)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900481"></a>

## glCallLists

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 958 · prototype

```
GLAPI void GLAPIENTRY glCallLists(GLsizei n,GLenum type,const GLvoid * lists)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900482"></a>

## glListBase

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 961 · prototype

```
GLAPI void GLAPIENTRY glListBase(GLuint base)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900483"></a>

## glBegin

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 968 · prototype

```
GLAPI void GLAPIENTRY glBegin(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900484"></a>

## glEnd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 970 · prototype

```
GLAPI void GLAPIENTRY glEnd(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900485"></a>

## glVertex2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 973 · prototype

```
GLAPI void GLAPIENTRY glVertex2d(GLdouble x,GLdouble y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900486"></a>

## glVertex2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 974 · prototype

```
GLAPI void GLAPIENTRY glVertex2f(GLfloat x,GLfloat y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900487"></a>

## glVertex2i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 975 · prototype

```
GLAPI void GLAPIENTRY glVertex2i(GLint x,GLint y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900488"></a>

## glVertex2s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 976 · prototype

```
GLAPI void GLAPIENTRY glVertex2s(GLshort x,GLshort y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900489"></a>

## glVertex3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 978 · prototype

```
GLAPI void GLAPIENTRY glVertex3d(GLdouble x,GLdouble y,GLdouble z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900490"></a>

## glVertex3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 979 · prototype

```
GLAPI void GLAPIENTRY glVertex3f(GLfloat x,GLfloat y,GLfloat z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900491"></a>

## glVertex3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 980 · prototype

```
GLAPI void GLAPIENTRY glVertex3i(GLint x,GLint y,GLint z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900492"></a>

## glVertex3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 981 · prototype

```
GLAPI void GLAPIENTRY glVertex3s(GLshort x,GLshort y,GLshort z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900493"></a>

## glVertex4d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 983 · prototype

```
GLAPI void GLAPIENTRY glVertex4d(GLdouble x,GLdouble y,GLdouble z,GLdouble w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900494"></a>

## glVertex4f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 984 · prototype

```
GLAPI void GLAPIENTRY glVertex4f(GLfloat x,GLfloat y,GLfloat z,GLfloat w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900495"></a>

## glVertex4i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 985 · prototype

```
GLAPI void GLAPIENTRY glVertex4i(GLint x,GLint y,GLint z,GLint w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900496"></a>

## glVertex4s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 986 · prototype

```
GLAPI void GLAPIENTRY glVertex4s(GLshort x,GLshort y,GLshort z,GLshort w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900497"></a>

## glVertex2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 988 · prototype

```
GLAPI void GLAPIENTRY glVertex2dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900498"></a>

## glVertex2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 989 · prototype

```
GLAPI void GLAPIENTRY glVertex2fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900499"></a>

## glVertex2iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 990 · prototype

```
GLAPI void GLAPIENTRY glVertex2iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900500"></a>

## glVertex2sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 991 · prototype

```
GLAPI void GLAPIENTRY glVertex2sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900501"></a>

## glVertex3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 993 · prototype

```
GLAPI void GLAPIENTRY glVertex3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900502"></a>

## glVertex3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 994 · prototype

```
GLAPI void GLAPIENTRY glVertex3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900503"></a>

## glVertex3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 995 · prototype

```
GLAPI void GLAPIENTRY glVertex3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900504"></a>

## glVertex3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 996 · prototype

```
GLAPI void GLAPIENTRY glVertex3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900505"></a>

## glVertex4dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 998 · prototype

```
GLAPI void GLAPIENTRY glVertex4dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900506"></a>

## glVertex4fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 999 · prototype

```
GLAPI void GLAPIENTRY glVertex4fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900507"></a>

## glVertex4iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1000 · prototype

```
GLAPI void GLAPIENTRY glVertex4iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900508"></a>

## glVertex4sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1001 · prototype

```
GLAPI void GLAPIENTRY glVertex4sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900509"></a>

## glNormal3b

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1004 · prototype

```
GLAPI void GLAPIENTRY glNormal3b(GLbyte nx,GLbyte ny,GLbyte nz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900510"></a>

## glNormal3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1005 · prototype

```
GLAPI void GLAPIENTRY glNormal3d(GLdouble nx,GLdouble ny,GLdouble nz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900511"></a>

## glNormal3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1006 · prototype

```
GLAPI void GLAPIENTRY glNormal3f(GLfloat nx,GLfloat ny,GLfloat nz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900512"></a>

## glNormal3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1007 · prototype

```
GLAPI void GLAPIENTRY glNormal3i(GLint nx,GLint ny,GLint nz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900513"></a>

## glNormal3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1008 · prototype

```
GLAPI void GLAPIENTRY glNormal3s(GLshort nx,GLshort ny,GLshort nz)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900514"></a>

## glNormal3bv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1010 · prototype

```
GLAPI void GLAPIENTRY glNormal3bv(const GLbyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900515"></a>

## glNormal3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1011 · prototype

```
GLAPI void GLAPIENTRY glNormal3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900516"></a>

## glNormal3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1012 · prototype

```
GLAPI void GLAPIENTRY glNormal3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900517"></a>

## glNormal3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1013 · prototype

```
GLAPI void GLAPIENTRY glNormal3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900518"></a>

## glNormal3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1014 · prototype

```
GLAPI void GLAPIENTRY glNormal3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900519"></a>

## glIndexd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1017 · prototype

```
GLAPI void GLAPIENTRY glIndexd(GLdouble c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900520"></a>

## glIndexf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1018 · prototype

```
GLAPI void GLAPIENTRY glIndexf(GLfloat c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900521"></a>

## glIndexi

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1019 · prototype

```
GLAPI void GLAPIENTRY glIndexi(GLint c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900522"></a>

## glIndexs

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1020 · prototype

```
GLAPI void GLAPIENTRY glIndexs(GLshort c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900523"></a>

## glIndexub

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1021 · prototype

```
GLAPI void GLAPIENTRY glIndexub(GLubyte c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900524"></a>

## glIndexdv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1023 · prototype

```
GLAPI void GLAPIENTRY glIndexdv(const GLdouble * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900525"></a>

## glIndexfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1024 · prototype

```
GLAPI void GLAPIENTRY glIndexfv(const GLfloat * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900526"></a>

## glIndexiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1025 · prototype

```
GLAPI void GLAPIENTRY glIndexiv(const GLint * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900527"></a>

## glIndexsv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1026 · prototype

```
GLAPI void GLAPIENTRY glIndexsv(const GLshort * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900528"></a>

## glIndexubv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1027 · prototype

```
GLAPI void GLAPIENTRY glIndexubv(const GLubyte * c)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900529"></a>

## glColor3b

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1029 · prototype

```
GLAPI void GLAPIENTRY glColor3b(GLbyte red,GLbyte green,GLbyte blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900530"></a>

## glColor3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1030 · prototype

```
GLAPI void GLAPIENTRY glColor3d(GLdouble red,GLdouble green,GLdouble blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900531"></a>

## glColor3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1031 · prototype

```
GLAPI void GLAPIENTRY glColor3f(GLfloat red,GLfloat green,GLfloat blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900532"></a>

## glColor3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1032 · prototype

```
GLAPI void GLAPIENTRY glColor3i(GLint red,GLint green,GLint blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900533"></a>

## glColor3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1033 · prototype

```
GLAPI void GLAPIENTRY glColor3s(GLshort red,GLshort green,GLshort blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900534"></a>

## glColor3ub

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1034 · prototype

```
GLAPI void GLAPIENTRY glColor3ub(GLubyte red,GLubyte green,GLubyte blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900535"></a>

## glColor3ui

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1035 · prototype

```
GLAPI void GLAPIENTRY glColor3ui(GLuint red,GLuint green,GLuint blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900536"></a>

## glColor3us

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1036 · prototype

```
GLAPI void GLAPIENTRY glColor3us(GLushort red,GLushort green,GLushort blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900537"></a>

## glColor4b

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1038 · prototype

```
GLAPI void GLAPIENTRY glColor4b(GLbyte red,GLbyte green,GLbyte blue,GLbyte alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900538"></a>

## glColor4d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1040 · prototype

```
GLAPI void GLAPIENTRY glColor4d(GLdouble red,GLdouble green,GLdouble blue,GLdouble alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900539"></a>

## glColor4f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1042 · prototype

```
GLAPI void GLAPIENTRY glColor4f(GLfloat red,GLfloat green,GLfloat blue,GLfloat alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900540"></a>

## glColor4i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1044 · prototype

```
GLAPI void GLAPIENTRY glColor4i(GLint red,GLint green,GLint blue,GLint alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900541"></a>

## glColor4s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1046 · prototype

```
GLAPI void GLAPIENTRY glColor4s(GLshort red,GLshort green,GLshort blue,GLshort alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900542"></a>

## glColor4ub

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1048 · prototype

```
GLAPI void GLAPIENTRY glColor4ub(GLubyte red,GLubyte green,GLubyte blue,GLubyte alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900543"></a>

## glColor4ui

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1050 · prototype

```
GLAPI void GLAPIENTRY glColor4ui(GLuint red,GLuint green,GLuint blue,GLuint alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900544"></a>

## glColor4us

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1052 · prototype

```
GLAPI void GLAPIENTRY glColor4us(GLushort red,GLushort green,GLushort blue,GLushort alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900545"></a>

## glColor3bv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1056 · prototype

```
GLAPI void GLAPIENTRY glColor3bv(const GLbyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900546"></a>

## glColor3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1057 · prototype

```
GLAPI void GLAPIENTRY glColor3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900547"></a>

## glColor3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1058 · prototype

```
GLAPI void GLAPIENTRY glColor3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900548"></a>

## glColor3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1059 · prototype

```
GLAPI void GLAPIENTRY glColor3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900549"></a>

## glColor3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1060 · prototype

```
GLAPI void GLAPIENTRY glColor3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900550"></a>

## glColor3ubv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1061 · prototype

```
GLAPI void GLAPIENTRY glColor3ubv(const GLubyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900551"></a>

## glColor3uiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1062 · prototype

```
GLAPI void GLAPIENTRY glColor3uiv(const GLuint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900552"></a>

## glColor3usv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1063 · prototype

```
GLAPI void GLAPIENTRY glColor3usv(const GLushort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900553"></a>

## glColor4bv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1065 · prototype

```
GLAPI void GLAPIENTRY glColor4bv(const GLbyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900554"></a>

## glColor4dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1066 · prototype

```
GLAPI void GLAPIENTRY glColor4dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900555"></a>

## glColor4fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1067 · prototype

```
GLAPI void GLAPIENTRY glColor4fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900556"></a>

## glColor4iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1068 · prototype

```
GLAPI void GLAPIENTRY glColor4iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900557"></a>

## glColor4sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1069 · prototype

```
GLAPI void GLAPIENTRY glColor4sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900558"></a>

## glColor4ubv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1070 · prototype

```
GLAPI void GLAPIENTRY glColor4ubv(const GLubyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900559"></a>

## glColor4uiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1071 · prototype

```
GLAPI void GLAPIENTRY glColor4uiv(const GLuint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900560"></a>

## glColor4usv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1072 · prototype

```
GLAPI void GLAPIENTRY glColor4usv(const GLushort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900561"></a>

## glTexCoord1d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1075 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1d(GLdouble s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900562"></a>

## glTexCoord1f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1076 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1f(GLfloat s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900563"></a>

## glTexCoord1i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1077 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1i(GLint s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900564"></a>

## glTexCoord1s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1078 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1s(GLshort s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900565"></a>

## glTexCoord2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1080 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2d(GLdouble s,GLdouble t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900566"></a>

## glTexCoord2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1081 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2f(GLfloat s,GLfloat t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900567"></a>

## glTexCoord2i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1082 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2i(GLint s,GLint t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900568"></a>

## glTexCoord2s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1083 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2s(GLshort s,GLshort t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900569"></a>

## glTexCoord3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1085 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3d(GLdouble s,GLdouble t,GLdouble r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900570"></a>

## glTexCoord3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1086 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3f(GLfloat s,GLfloat t,GLfloat r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900571"></a>

## glTexCoord3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1087 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3i(GLint s,GLint t,GLint r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900572"></a>

## glTexCoord3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1088 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3s(GLshort s,GLshort t,GLshort r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900573"></a>

## glTexCoord4d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1090 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4d(GLdouble s,GLdouble t,GLdouble r,GLdouble q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900574"></a>

## glTexCoord4f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1091 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4f(GLfloat s,GLfloat t,GLfloat r,GLfloat q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900575"></a>

## glTexCoord4i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1092 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4i(GLint s,GLint t,GLint r,GLint q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900576"></a>

## glTexCoord4s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1093 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4s(GLshort s,GLshort t,GLshort r,GLshort q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900577"></a>

## glTexCoord1dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1095 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900578"></a>

## glTexCoord1fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1096 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900579"></a>

## glTexCoord1iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1097 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900580"></a>

## glTexCoord1sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1098 · prototype

```
GLAPI void GLAPIENTRY glTexCoord1sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900581"></a>

## glTexCoord2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1100 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900582"></a>

## glTexCoord2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1101 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900583"></a>

## glTexCoord2iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1102 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900584"></a>

## glTexCoord2sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1103 · prototype

```
GLAPI void GLAPIENTRY glTexCoord2sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900585"></a>

## glTexCoord3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1105 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900586"></a>

## glTexCoord3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1106 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900587"></a>

## glTexCoord3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1107 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900588"></a>

## glTexCoord3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1108 · prototype

```
GLAPI void GLAPIENTRY glTexCoord3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900589"></a>

## glTexCoord4dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1110 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900590"></a>

## glTexCoord4fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1111 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900591"></a>

## glTexCoord4iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1112 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900592"></a>

## glTexCoord4sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1113 · prototype

```
GLAPI void GLAPIENTRY glTexCoord4sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900593"></a>

## glRasterPos2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1116 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2d(GLdouble x,GLdouble y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900594"></a>

## glRasterPos2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1117 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2f(GLfloat x,GLfloat y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900595"></a>

## glRasterPos2i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1118 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2i(GLint x,GLint y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900596"></a>

## glRasterPos2s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1119 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2s(GLshort x,GLshort y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900597"></a>

## glRasterPos3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1121 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3d(GLdouble x,GLdouble y,GLdouble z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900598"></a>

## glRasterPos3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1122 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3f(GLfloat x,GLfloat y,GLfloat z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900599"></a>

## glRasterPos3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1123 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3i(GLint x,GLint y,GLint z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900600"></a>

## glRasterPos3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1124 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3s(GLshort x,GLshort y,GLshort z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900601"></a>

## glRasterPos4d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1126 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4d(GLdouble x,GLdouble y,GLdouble z,GLdouble w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900602"></a>

## glRasterPos4f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1127 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4f(GLfloat x,GLfloat y,GLfloat z,GLfloat w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900603"></a>

## glRasterPos4i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1128 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4i(GLint x,GLint y,GLint z,GLint w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900604"></a>

## glRasterPos4s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1129 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4s(GLshort x,GLshort y,GLshort z,GLshort w)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900605"></a>

## glRasterPos2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1131 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900606"></a>

## glRasterPos2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1132 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900607"></a>

## glRasterPos2iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1133 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900608"></a>

## glRasterPos2sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1134 · prototype

```
GLAPI void GLAPIENTRY glRasterPos2sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900609"></a>

## glRasterPos3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1136 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900610"></a>

## glRasterPos3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1137 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900611"></a>

## glRasterPos3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1138 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900612"></a>

## glRasterPos3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1139 · prototype

```
GLAPI void GLAPIENTRY glRasterPos3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900613"></a>

## glRasterPos4dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1141 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900614"></a>

## glRasterPos4fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1142 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900615"></a>

## glRasterPos4iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1143 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900616"></a>

## glRasterPos4sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1144 · prototype

```
GLAPI void GLAPIENTRY glRasterPos4sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900617"></a>

## glRectd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1147 · prototype

```
GLAPI void GLAPIENTRY glRectd(GLdouble x1,GLdouble y1,GLdouble x2,GLdouble y2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900618"></a>

## glRectf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1148 · prototype

```
GLAPI void GLAPIENTRY glRectf(GLfloat x1,GLfloat y1,GLfloat x2,GLfloat y2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900619"></a>

## glRecti

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1149 · prototype

```
GLAPI void GLAPIENTRY glRecti(GLint x1,GLint y1,GLint x2,GLint y2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900620"></a>

## glRects

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1150 · prototype

```
GLAPI void GLAPIENTRY glRects(GLshort x1,GLshort y1,GLshort x2,GLshort y2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900621"></a>

## glRectdv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1153 · prototype

```
GLAPI void GLAPIENTRY glRectdv(const GLdouble * v1,const GLdouble * v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900622"></a>

## glRectfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1154 · prototype

```
GLAPI void GLAPIENTRY glRectfv(const GLfloat * v1,const GLfloat * v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900623"></a>

## glRectiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1155 · prototype

```
GLAPI void GLAPIENTRY glRectiv(const GLint * v1,const GLint * v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900624"></a>

## glRectsv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1156 · prototype

```
GLAPI void GLAPIENTRY glRectsv(const GLshort * v1,const GLshort * v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900625"></a>

## glVertexPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1163 · prototype

```
GLAPI void GLAPIENTRY glVertexPointer(GLint size,GLenum type,GLsizei stride,const GLvoid * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900626"></a>

## glNormalPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1166 · prototype

```
GLAPI void GLAPIENTRY glNormalPointer(GLenum type,GLsizei stride,const GLvoid * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900627"></a>

## glColorPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1169 · prototype

```
GLAPI void GLAPIENTRY glColorPointer(GLint size,GLenum type,GLsizei stride,const GLvoid * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900628"></a>

## glIndexPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1172 · prototype

```
GLAPI void GLAPIENTRY glIndexPointer(GLenum type,GLsizei stride,const GLvoid * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900629"></a>

## glTexCoordPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1175 · prototype

```
GLAPI void GLAPIENTRY glTexCoordPointer(GLint size,GLenum type,GLsizei stride,const GLvoid * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900630"></a>

## glEdgeFlagPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1178 · prototype

```
GLAPI void GLAPIENTRY glEdgeFlagPointer(GLsizei stride,const GLvoid * ptr)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900631"></a>

## glGetPointerv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1180 · prototype

```
GLAPI void GLAPIENTRY glGetPointerv(GLenum pname,GLvoid ** params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900632"></a>

## glArrayElement

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1182 · prototype

```
GLAPI void GLAPIENTRY glArrayElement(GLint i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900633"></a>

## glDrawArrays

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1184 · prototype

```
GLAPI void GLAPIENTRY glDrawArrays(GLenum mode,GLint first,GLsizei count)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900634"></a>

## glDrawElements

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1186 · prototype

```
GLAPI void GLAPIENTRY glDrawElements(GLenum mode,GLsizei count,GLenum type,const GLvoid * indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900635"></a>

## glInterleavedArrays

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1189 · prototype

```
GLAPI void GLAPIENTRY glInterleavedArrays(GLenum format,GLsizei stride,const GLvoid * pointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900636"></a>

## glShadeModel

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1196 · prototype

```
GLAPI void GLAPIENTRY glShadeModel(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900637"></a>

## glLightf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1198 · prototype

```
GLAPI void GLAPIENTRY glLightf(GLenum light,GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900638"></a>

## glLighti

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1199 · prototype

```
GLAPI void GLAPIENTRY glLighti(GLenum light,GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900639"></a>

## glLightfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1200 · prototype

```
GLAPI void GLAPIENTRY glLightfv(GLenum light,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900640"></a>

## glLightiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1202 · prototype

```
GLAPI void GLAPIENTRY glLightiv(GLenum light,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900641"></a>

## glGetLightfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1205 · prototype

```
GLAPI void GLAPIENTRY glGetLightfv(GLenum light,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900642"></a>

## glGetLightiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1207 · prototype

```
GLAPI void GLAPIENTRY glGetLightiv(GLenum light,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900643"></a>

## glLightModelf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1210 · prototype

```
GLAPI void GLAPIENTRY glLightModelf(GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900644"></a>

## glLightModeli

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1211 · prototype

```
GLAPI void GLAPIENTRY glLightModeli(GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900645"></a>

## glLightModelfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1212 · prototype

```
GLAPI void GLAPIENTRY glLightModelfv(GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900646"></a>

## glLightModeliv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1213 · prototype

```
GLAPI void GLAPIENTRY glLightModeliv(GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900647"></a>

## glMaterialf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1215 · prototype

```
GLAPI void GLAPIENTRY glMaterialf(GLenum face,GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900648"></a>

## glMateriali

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1216 · prototype

```
GLAPI void GLAPIENTRY glMateriali(GLenum face,GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900649"></a>

## glMaterialfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1217 · prototype

```
GLAPI void GLAPIENTRY glMaterialfv(GLenum face,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900650"></a>

## glMaterialiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1218 · prototype

```
GLAPI void GLAPIENTRY glMaterialiv(GLenum face,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900651"></a>

## glGetMaterialfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1220 · prototype

```
GLAPI void GLAPIENTRY glGetMaterialfv(GLenum face,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900652"></a>

## glGetMaterialiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1221 · prototype

```
GLAPI void GLAPIENTRY glGetMaterialiv(GLenum face,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900653"></a>

## glColorMaterial

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1223 · prototype

```
GLAPI void GLAPIENTRY glColorMaterial(GLenum face,GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900654"></a>

## glPixelZoom

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1230 · prototype

```
GLAPI void GLAPIENTRY glPixelZoom(GLfloat xfactor,GLfloat yfactor)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900655"></a>

## glPixelStoref

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1232 · prototype

```
GLAPI void GLAPIENTRY glPixelStoref(GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900656"></a>

## glPixelStorei

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1233 · prototype

```
GLAPI void GLAPIENTRY glPixelStorei(GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900657"></a>

## glPixelTransferf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1235 · prototype

```
GLAPI void GLAPIENTRY glPixelTransferf(GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900658"></a>

## glPixelTransferi

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1236 · prototype

```
GLAPI void GLAPIENTRY glPixelTransferi(GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900659"></a>

## glPixelMapfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1238 · prototype

```
GLAPI void GLAPIENTRY glPixelMapfv(GLenum map,GLsizei mapsize,const GLfloat * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900660"></a>

## glPixelMapuiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1240 · prototype

```
GLAPI void GLAPIENTRY glPixelMapuiv(GLenum map,GLsizei mapsize,const GLuint * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900661"></a>

## glPixelMapusv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1242 · prototype

```
GLAPI void GLAPIENTRY glPixelMapusv(GLenum map,GLsizei mapsize,const GLushort * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900662"></a>

## glGetPixelMapfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1245 · prototype

```
GLAPI void GLAPIENTRY glGetPixelMapfv(GLenum map,GLfloat * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900663"></a>

## glGetPixelMapuiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1246 · prototype

```
GLAPI void GLAPIENTRY glGetPixelMapuiv(GLenum map,GLuint * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900664"></a>

## glGetPixelMapusv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1247 · prototype

```
GLAPI void GLAPIENTRY glGetPixelMapusv(GLenum map,GLushort * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900665"></a>

## glBitmap

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1249 · prototype

```
GLAPI void GLAPIENTRY glBitmap(GLsizei width,GLsizei height,GLfloat xorig,GLfloat yorig,GLfloat xmove,GLfloat ymove,const GLubyte * bitmap)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900666"></a>

## glReadPixels

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1254 · prototype

```
GLAPI void GLAPIENTRY glReadPixels(GLint x,GLint y,GLsizei width,GLsizei height,GLenum format,GLenum type,GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900667"></a>

## glDrawPixels

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1259 · prototype

```
GLAPI void GLAPIENTRY glDrawPixels(GLsizei width,GLsizei height,GLenum format,GLenum type,const GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900668"></a>

## glCopyPixels

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1263 · prototype

```
GLAPI void GLAPIENTRY glCopyPixels(GLint x,GLint y,GLsizei width,GLsizei height,GLenum type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900669"></a>

## glStencilFunc

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1271 · prototype

```
GLAPI void GLAPIENTRY glStencilFunc(GLenum func,GLint ref,GLuint mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900670"></a>

## glStencilMask

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1273 · prototype

```
GLAPI void GLAPIENTRY glStencilMask(GLuint mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900671"></a>

## glStencilOp

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1275 · prototype

```
GLAPI void GLAPIENTRY glStencilOp(GLenum fail,GLenum zfail,GLenum zpass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900672"></a>

## glClearStencil

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1277 · prototype

```
GLAPI void GLAPIENTRY glClearStencil(GLint s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900673"></a>

## glTexGend

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1285 · prototype

```
GLAPI void GLAPIENTRY glTexGend(GLenum coord,GLenum pname,GLdouble param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900674"></a>

## glTexGenf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1286 · prototype

```
GLAPI void GLAPIENTRY glTexGenf(GLenum coord,GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900675"></a>

## glTexGeni

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1287 · prototype

```
GLAPI void GLAPIENTRY glTexGeni(GLenum coord,GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900676"></a>

## glTexGendv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1289 · prototype

```
GLAPI void GLAPIENTRY glTexGendv(GLenum coord,GLenum pname,const GLdouble * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900677"></a>

## glTexGenfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1290 · prototype

```
GLAPI void GLAPIENTRY glTexGenfv(GLenum coord,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900678"></a>

## glTexGeniv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1291 · prototype

```
GLAPI void GLAPIENTRY glTexGeniv(GLenum coord,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900679"></a>

## glGetTexGendv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1293 · prototype

```
GLAPI void GLAPIENTRY glGetTexGendv(GLenum coord,GLenum pname,GLdouble * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900680"></a>

## glGetTexGenfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1294 · prototype

```
GLAPI void GLAPIENTRY glGetTexGenfv(GLenum coord,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900681"></a>

## glGetTexGeniv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1295 · prototype

```
GLAPI void GLAPIENTRY glGetTexGeniv(GLenum coord,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900682"></a>

## glTexEnvf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1298 · prototype

```
GLAPI void GLAPIENTRY glTexEnvf(GLenum target,GLenum pname,GLfloat param)
```

[Одноимённые определения макроса](macros.md#macro-2298)

<a id="sym-1900683"></a>

## glTexEnvi

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1299 · prototype

```
GLAPI void GLAPIENTRY glTexEnvi(GLenum target,GLenum pname,GLint param)
```

[Одноимённые определения макроса](macros.md#macro-2299)

<a id="sym-1900684"></a>

## glTexEnvfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1301 · prototype

```
GLAPI void GLAPIENTRY glTexEnvfv(GLenum target,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900685"></a>

## glTexEnviv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1302 · prototype

```
GLAPI void GLAPIENTRY glTexEnviv(GLenum target,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900686"></a>

## glGetTexEnvfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1304 · prototype

```
GLAPI void GLAPIENTRY glGetTexEnvfv(GLenum target,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900687"></a>

## glGetTexEnviv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1305 · prototype

```
GLAPI void GLAPIENTRY glGetTexEnviv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900688"></a>

## glTexParameterf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1308 · prototype

```
GLAPI void GLAPIENTRY glTexParameterf(GLenum target,GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900689"></a>

## glTexParameteri

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1309 · prototype

```
GLAPI void GLAPIENTRY glTexParameteri(GLenum target,GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900690"></a>

## glTexParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1311 · prototype

```
GLAPI void GLAPIENTRY glTexParameterfv(GLenum target,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900691"></a>

## glTexParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1313 · prototype

```
GLAPI void GLAPIENTRY glTexParameteriv(GLenum target,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900692"></a>

## glGetTexParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1316 · prototype

```
GLAPI void GLAPIENTRY glGetTexParameterfv(GLenum target,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900693"></a>

## glGetTexParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1318 · prototype

```
GLAPI void GLAPIENTRY glGetTexParameteriv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900694"></a>

## glGetTexLevelParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1321 · prototype

```
GLAPI void GLAPIENTRY glGetTexLevelParameterfv(GLenum target,GLint level,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900695"></a>

## glGetTexLevelParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1323 · prototype

```
GLAPI void GLAPIENTRY glGetTexLevelParameteriv(GLenum target,GLint level,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900696"></a>

## glTexImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1327 · prototype

```
GLAPI void GLAPIENTRY glTexImage1D(GLenum target,GLint level,GLint internalFormat,GLsizei width,GLint border,GLenum format,GLenum type,const GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900697"></a>

## glTexImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1333 · prototype

```
GLAPI void GLAPIENTRY glTexImage2D(GLenum target,GLint level,GLint internalFormat,GLsizei width,GLsizei height,GLint border,GLenum format,GLenum type,const GLvoid * pixels)
```

[Одноимённые определения макроса](macros.md#macro-2300)

<a id="sym-1900698"></a>

## glGetTexImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1339 · prototype

```
GLAPI void GLAPIENTRY glGetTexImage(GLenum target,GLint level,GLenum format,GLenum type,GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900699"></a>

## glGenTextures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1346 · prototype

```
GLAPI void GLAPIENTRY glGenTextures(GLsizei n,GLuint * textures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900700"></a>

## glDeleteTextures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1348 · prototype

```
GLAPI void GLAPIENTRY glDeleteTextures(GLsizei n,const GLuint * textures)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900701"></a>

## glBindTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1350 · prototype

```
GLAPI void GLAPIENTRY glBindTexture(GLenum target,GLuint texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900702"></a>

## glPrioritizeTextures

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1352 · prototype

```
GLAPI void GLAPIENTRY glPrioritizeTextures(GLsizei n,const GLuint * textures,const GLclampf * priorities)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900703"></a>

## glAreTexturesResident

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1356 · prototype

```
GLAPI GLboolean GLAPIENTRY glAreTexturesResident(GLsizei n,const GLuint * textures,GLboolean * residences)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900704"></a>

## glIsTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1360 · prototype

```
GLAPI GLboolean GLAPIENTRY glIsTexture(GLuint texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900705"></a>

## glTexSubImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1363 · prototype

```
GLAPI void GLAPIENTRY glTexSubImage1D(GLenum target,GLint level,GLint xoffset,GLsizei width,GLenum format,GLenum type,const GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900706"></a>

## glTexSubImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1369 · prototype

```
GLAPI void GLAPIENTRY glTexSubImage2D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLsizei width,GLsizei height,GLenum format,GLenum type,const GLvoid * pixels)
```

[Одноимённые определения макроса](macros.md#macro-2301)

<a id="sym-1900707"></a>

## glCopyTexImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1376 · prototype

```
GLAPI void GLAPIENTRY glCopyTexImage1D(GLenum target,GLint level,GLenum internalformat,GLint x,GLint y,GLsizei width,GLint border)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900708"></a>

## glCopyTexImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1382 · prototype

```
GLAPI void GLAPIENTRY glCopyTexImage2D(GLenum target,GLint level,GLenum internalformat,GLint x,GLint y,GLsizei width,GLsizei height,GLint border)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900709"></a>

## glCopyTexSubImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1389 · prototype

```
GLAPI void GLAPIENTRY glCopyTexSubImage1D(GLenum target,GLint level,GLint xoffset,GLint x,GLint y,GLsizei width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900710"></a>

## glCopyTexSubImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1394 · prototype

```
GLAPI void GLAPIENTRY glCopyTexSubImage2D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint x,GLint y,GLsizei width,GLsizei height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900711"></a>

## glMap1d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1404 · prototype

```
GLAPI void GLAPIENTRY glMap1d(GLenum target,GLdouble u1,GLdouble u2,GLint stride,GLint order,const GLdouble * points)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900712"></a>

## glMap1f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1407 · prototype

```
GLAPI void GLAPIENTRY glMap1f(GLenum target,GLfloat u1,GLfloat u2,GLint stride,GLint order,const GLfloat * points)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900713"></a>

## glMap2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1411 · prototype

```
GLAPI void GLAPIENTRY glMap2d(GLenum target,GLdouble u1,GLdouble u2,GLint ustride,GLint uorder,GLdouble v1,GLdouble v2,GLint vstride,GLint vorder,const GLdouble * points)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900714"></a>

## glMap2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1415 · prototype

```
GLAPI void GLAPIENTRY glMap2f(GLenum target,GLfloat u1,GLfloat u2,GLint ustride,GLint uorder,GLfloat v1,GLfloat v2,GLint vstride,GLint vorder,const GLfloat * points)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900715"></a>

## glGetMapdv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1420 · prototype

```
GLAPI void GLAPIENTRY glGetMapdv(GLenum target,GLenum query,GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900716"></a>

## glGetMapfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1421 · prototype

```
GLAPI void GLAPIENTRY glGetMapfv(GLenum target,GLenum query,GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900717"></a>

## glGetMapiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1422 · prototype

```
GLAPI void GLAPIENTRY glGetMapiv(GLenum target,GLenum query,GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900718"></a>

## glEvalCoord1d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1424 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord1d(GLdouble u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900719"></a>

## glEvalCoord1f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1425 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord1f(GLfloat u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900720"></a>

## glEvalCoord1dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1427 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord1dv(const GLdouble * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900721"></a>

## glEvalCoord1fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1428 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord1fv(const GLfloat * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900722"></a>

## glEvalCoord2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1430 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord2d(GLdouble u,GLdouble v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900723"></a>

## glEvalCoord2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1431 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord2f(GLfloat u,GLfloat v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900724"></a>

## glEvalCoord2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1433 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord2dv(const GLdouble * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900725"></a>

## glEvalCoord2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1434 · prototype

```
GLAPI void GLAPIENTRY glEvalCoord2fv(const GLfloat * u)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900726"></a>

## glMapGrid1d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1436 · prototype

```
GLAPI void GLAPIENTRY glMapGrid1d(GLint un,GLdouble u1,GLdouble u2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900727"></a>

## glMapGrid1f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1437 · prototype

```
GLAPI void GLAPIENTRY glMapGrid1f(GLint un,GLfloat u1,GLfloat u2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900728"></a>

## glMapGrid2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1439 · prototype

```
GLAPI void GLAPIENTRY glMapGrid2d(GLint un,GLdouble u1,GLdouble u2,GLint vn,GLdouble v1,GLdouble v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900729"></a>

## glMapGrid2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1441 · prototype

```
GLAPI void GLAPIENTRY glMapGrid2f(GLint un,GLfloat u1,GLfloat u2,GLint vn,GLfloat v1,GLfloat v2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900730"></a>

## glEvalPoint1

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1444 · prototype

```
GLAPI void GLAPIENTRY glEvalPoint1(GLint i)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900731"></a>

## glEvalPoint2

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1446 · prototype

```
GLAPI void GLAPIENTRY glEvalPoint2(GLint i,GLint j)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900732"></a>

## glEvalMesh1

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1448 · prototype

```
GLAPI void GLAPIENTRY glEvalMesh1(GLenum mode,GLint i1,GLint i2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900733"></a>

## glEvalMesh2

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1450 · prototype

```
GLAPI void GLAPIENTRY glEvalMesh2(GLenum mode,GLint i1,GLint i2,GLint j1,GLint j2)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900734"></a>

## glFogf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1457 · prototype

```
GLAPI void GLAPIENTRY glFogf(GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900735"></a>

## glFogi

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1459 · prototype

```
GLAPI void GLAPIENTRY glFogi(GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900736"></a>

## glFogfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1461 · prototype

```
GLAPI void GLAPIENTRY glFogfv(GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900737"></a>

## glFogiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1463 · prototype

```
GLAPI void GLAPIENTRY glFogiv(GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900738"></a>

## glFeedbackBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1470 · prototype

```
GLAPI void GLAPIENTRY glFeedbackBuffer(GLsizei size,GLenum type,GLfloat * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900739"></a>

## glPassThrough

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1472 · prototype

```
GLAPI void GLAPIENTRY glPassThrough(GLfloat token)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900740"></a>

## glSelectBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1474 · prototype

```
GLAPI void GLAPIENTRY glSelectBuffer(GLsizei size,GLuint * buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900741"></a>

## glInitNames

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1476 · prototype

```
GLAPI void GLAPIENTRY glInitNames(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900742"></a>

## glLoadName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1478 · prototype

```
GLAPI void GLAPIENTRY glLoadName(GLuint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900743"></a>

## glPushName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1480 · prototype

```
GLAPI void GLAPIENTRY glPushName(GLuint name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900744"></a>

## glPopName

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 1482 · prototype

```
GLAPI void GLAPIENTRY glPopName(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900745"></a>

## glDrawRangeElements

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2234 · prototype

```
GLAPI void GLAPIENTRY glDrawRangeElements(GLenum mode,GLuint start,GLuint end,GLsizei count,GLenum type,const GLvoid * indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900746"></a>

## glTexImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2237 · prototype

```
GLAPI void GLAPIENTRY glTexImage3D(GLenum target,GLint level,GLint internalFormat,GLsizei width,GLsizei height,GLsizei depth,GLint border,GLenum format,GLenum type,const GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900747"></a>

## glTexSubImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2244 · prototype

```
GLAPI void GLAPIENTRY glTexSubImage3D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint zoffset,GLsizei width,GLsizei height,GLsizei depth,GLenum format,GLenum type,const GLvoid * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900748"></a>

## glCopyTexSubImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2251 · prototype

```
GLAPI void GLAPIENTRY glCopyTexSubImage3D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint zoffset,GLint x,GLint y,GLsizei width,GLsizei height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900749"></a>

## glColorTable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2374 · prototype

```
GLAPI void GLAPIENTRY glColorTable(GLenum target,GLenum internalformat,GLsizei width,GLenum format,GLenum type,const GLvoid * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900750"></a>

## glColorSubTable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2378 · prototype

```
GLAPI void GLAPIENTRY glColorSubTable(GLenum target,GLsizei start,GLsizei count,GLenum format,GLenum type,const GLvoid * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900751"></a>

## glColorTableParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2383 · prototype

```
GLAPI void GLAPIENTRY glColorTableParameteriv(GLenum target,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900752"></a>

## glColorTableParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2386 · prototype

```
GLAPI void GLAPIENTRY glColorTableParameterfv(GLenum target,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900753"></a>

## glCopyColorSubTable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2389 · prototype

```
GLAPI void GLAPIENTRY glCopyColorSubTable(GLenum target,GLsizei start,GLint x,GLint y,GLsizei width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900754"></a>

## glCopyColorTable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2392 · prototype

```
GLAPI void GLAPIENTRY glCopyColorTable(GLenum target,GLenum internalformat,GLint x,GLint y,GLsizei width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900755"></a>

## glGetColorTable

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2395 · prototype

```
GLAPI void GLAPIENTRY glGetColorTable(GLenum target,GLenum format,GLenum type,GLvoid * table)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900756"></a>

## glGetColorTableParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2398 · prototype

```
GLAPI void GLAPIENTRY glGetColorTableParameterfv(GLenum target,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900757"></a>

## glGetColorTableParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2401 · prototype

```
GLAPI void GLAPIENTRY glGetColorTableParameteriv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900758"></a>

## glBlendEquation

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2404 · prototype

```
GLAPI void GLAPIENTRY glBlendEquation(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900759"></a>

## glBlendColor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2406 · prototype

```
GLAPI void GLAPIENTRY glBlendColor(GLclampf red,GLclampf green,GLclampf blue,GLclampf alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900760"></a>

## glHistogram

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2409 · prototype

```
GLAPI void GLAPIENTRY glHistogram(GLenum target,GLsizei width,GLenum internalformat,GLboolean sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900761"></a>

## glResetHistogram

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2412 · prototype

```
GLAPI void GLAPIENTRY glResetHistogram(GLenum target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900762"></a>

## glGetHistogram

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2414 · prototype

```
GLAPI void GLAPIENTRY glGetHistogram(GLenum target,GLboolean reset,GLenum format,GLenum type,GLvoid * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900763"></a>

## glGetHistogramParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2418 · prototype

```
GLAPI void GLAPIENTRY glGetHistogramParameterfv(GLenum target,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900764"></a>

## glGetHistogramParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2421 · prototype

```
GLAPI void GLAPIENTRY glGetHistogramParameteriv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900765"></a>

## glMinmax

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2424 · prototype

```
GLAPI void GLAPIENTRY glMinmax(GLenum target,GLenum internalformat,GLboolean sink)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900766"></a>

## glResetMinmax

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2427 · prototype

```
GLAPI void GLAPIENTRY glResetMinmax(GLenum target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900767"></a>

## glGetMinmax

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2429 · prototype

```
GLAPI void GLAPIENTRY glGetMinmax(GLenum target,GLboolean reset,GLenum format,GLenum types,GLvoid * values)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900768"></a>

## glGetMinmaxParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2433 · prototype

```
GLAPI void GLAPIENTRY glGetMinmaxParameterfv(GLenum target,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900769"></a>

## glGetMinmaxParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2436 · prototype

```
GLAPI void GLAPIENTRY glGetMinmaxParameteriv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900770"></a>

## glConvolutionFilter1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2439 · prototype

```
GLAPI void GLAPIENTRY glConvolutionFilter1D(GLenum target,GLenum internalformat,GLsizei width,GLenum format,GLenum type,const GLvoid * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900771"></a>

## glConvolutionFilter2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2443 · prototype

```
GLAPI void GLAPIENTRY glConvolutionFilter2D(GLenum target,GLenum internalformat,GLsizei width,GLsizei height,GLenum format,GLenum type,const GLvoid * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900772"></a>

## glConvolutionParameterf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2447 · prototype

```
GLAPI void GLAPIENTRY glConvolutionParameterf(GLenum target,GLenum pname,GLfloat params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900773"></a>

## glConvolutionParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2450 · prototype

```
GLAPI void GLAPIENTRY glConvolutionParameterfv(GLenum target,GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900774"></a>

## glConvolutionParameteri

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2453 · prototype

```
GLAPI void GLAPIENTRY glConvolutionParameteri(GLenum target,GLenum pname,GLint params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900775"></a>

## glConvolutionParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2456 · prototype

```
GLAPI void GLAPIENTRY glConvolutionParameteriv(GLenum target,GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900776"></a>

## glCopyConvolutionFilter1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2459 · prototype

```
GLAPI void GLAPIENTRY glCopyConvolutionFilter1D(GLenum target,GLenum internalformat,GLint x,GLint y,GLsizei width)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900777"></a>

## glCopyConvolutionFilter2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2462 · prototype

```
GLAPI void GLAPIENTRY glCopyConvolutionFilter2D(GLenum target,GLenum internalformat,GLint x,GLint y,GLsizei width,GLsizei height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900778"></a>

## glGetConvolutionFilter

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2466 · prototype

```
GLAPI void GLAPIENTRY glGetConvolutionFilter(GLenum target,GLenum format,GLenum type,GLvoid * image)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900779"></a>

## glGetConvolutionParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2469 · prototype

```
GLAPI void GLAPIENTRY glGetConvolutionParameterfv(GLenum target,GLenum pname,GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900780"></a>

## glGetConvolutionParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2472 · prototype

```
GLAPI void GLAPIENTRY glGetConvolutionParameteriv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900781"></a>

## glSeparableFilter2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2475 · prototype

```
GLAPI void GLAPIENTRY glSeparableFilter2D(GLenum target,GLenum internalformat,GLsizei width,GLsizei height,GLenum format,GLenum type,const GLvoid * row,const GLvoid * column)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900782"></a>

## glGetSeparableFilter

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2479 · prototype

```
GLAPI void GLAPIENTRY glGetSeparableFilter(GLenum target,GLenum format,GLenum type,GLvoid * row,GLvoid * column,GLvoid * span)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900783"></a>

## glActiveTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2709 · prototype

```
GLAPI void GLAPIENTRY glActiveTexture(GLenum texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900784"></a>

## glClientActiveTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2711 · prototype

```
GLAPI void GLAPIENTRY glClientActiveTexture(GLenum texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900785"></a>

## glCompressedTexImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2713 · prototype

```
GLAPI void GLAPIENTRY glCompressedTexImage1D(GLenum target,GLint level,GLenum internalformat,GLsizei width,GLint border,GLsizei imageSize,const GLvoid * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900786"></a>

## glCompressedTexImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2715 · prototype

```
GLAPI void GLAPIENTRY glCompressedTexImage2D(GLenum target,GLint level,GLenum internalformat,GLsizei width,GLsizei height,GLint border,GLsizei imageSize,const GLvoid * data)
```

[Одноимённые определения макроса](macros.md#macro-2297)

<a id="sym-1900787"></a>

## glCompressedTexImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2717 · prototype

```
GLAPI void GLAPIENTRY glCompressedTexImage3D(GLenum target,GLint level,GLenum internalformat,GLsizei width,GLsizei height,GLsizei depth,GLint border,GLsizei imageSize,const GLvoid * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900788"></a>

## glCompressedTexSubImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2719 · prototype

```
GLAPI void GLAPIENTRY glCompressedTexSubImage1D(GLenum target,GLint level,GLint xoffset,GLsizei width,GLenum format,GLsizei imageSize,const GLvoid * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900789"></a>

## glCompressedTexSubImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2721 · prototype

```
GLAPI void GLAPIENTRY glCompressedTexSubImage2D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLsizei width,GLsizei height,GLenum format,GLsizei imageSize,const GLvoid * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900790"></a>

## glCompressedTexSubImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2723 · prototype

```
GLAPI void GLAPIENTRY glCompressedTexSubImage3D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint zoffset,GLsizei width,GLsizei height,GLsizei depth,GLenum format,GLsizei imageSize,const GLvoid * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900791"></a>

## glGetCompressedTexImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2725 · prototype

```
GLAPI void GLAPIENTRY glGetCompressedTexImage(GLenum target,GLint lod,GLvoid * img)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900792"></a>

## glMultiTexCoord1d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2727 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1d(GLenum target,GLdouble s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900793"></a>

## glMultiTexCoord1dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2729 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900794"></a>

## glMultiTexCoord1f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2731 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1f(GLenum target,GLfloat s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900795"></a>

## glMultiTexCoord1fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2733 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900796"></a>

## glMultiTexCoord1i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2735 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1i(GLenum target,GLint s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900797"></a>

## glMultiTexCoord1iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2737 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900798"></a>

## glMultiTexCoord1s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2739 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1s(GLenum target,GLshort s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900799"></a>

## glMultiTexCoord1sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2741 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900800"></a>

## glMultiTexCoord2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2743 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2d(GLenum target,GLdouble s,GLdouble t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900801"></a>

## glMultiTexCoord2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2745 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900802"></a>

## glMultiTexCoord2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2747 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2f(GLenum target,GLfloat s,GLfloat t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900803"></a>

## glMultiTexCoord2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2749 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900804"></a>

## glMultiTexCoord2i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2751 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2i(GLenum target,GLint s,GLint t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900805"></a>

## glMultiTexCoord2iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2753 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900806"></a>

## glMultiTexCoord2s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2755 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2s(GLenum target,GLshort s,GLshort t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900807"></a>

## glMultiTexCoord2sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2757 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900808"></a>

## glMultiTexCoord3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2759 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3d(GLenum target,GLdouble s,GLdouble t,GLdouble r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900809"></a>

## glMultiTexCoord3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2761 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900810"></a>

## glMultiTexCoord3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2763 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3f(GLenum target,GLfloat s,GLfloat t,GLfloat r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900811"></a>

## glMultiTexCoord3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2765 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900812"></a>

## glMultiTexCoord3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2767 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3i(GLenum target,GLint s,GLint t,GLint r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900813"></a>

## glMultiTexCoord3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2769 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900814"></a>

## glMultiTexCoord3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2771 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3s(GLenum target,GLshort s,GLshort t,GLshort r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900815"></a>

## glMultiTexCoord3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2773 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900816"></a>

## glMultiTexCoord4d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2775 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4d(GLenum target,GLdouble s,GLdouble t,GLdouble r,GLdouble q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900817"></a>

## glMultiTexCoord4dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2777 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900818"></a>

## glMultiTexCoord4f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2779 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4f(GLenum target,GLfloat s,GLfloat t,GLfloat r,GLfloat q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900819"></a>

## glMultiTexCoord4fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2781 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900820"></a>

## glMultiTexCoord4i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2783 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4i(GLenum target,GLint s,GLint t,GLint r,GLint q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900821"></a>

## glMultiTexCoord4iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2785 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900822"></a>

## glMultiTexCoord4s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2787 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4s(GLenum target,GLshort s,GLshort t,GLshort r,GLshort q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900823"></a>

## glMultiTexCoord4sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2789 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900824"></a>

## glLoadTransposeMatrixd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2792 · prototype

```
GLAPI void GLAPIENTRY glLoadTransposeMatrixd(const GLdouble m[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-1900825"></a>

## glLoadTransposeMatrixf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2794 · prototype

```
GLAPI void GLAPIENTRY glLoadTransposeMatrixf(const GLfloat m[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-1900826"></a>

## glMultTransposeMatrixd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2796 · prototype

```
GLAPI void GLAPIENTRY glMultTransposeMatrixd(const GLdouble m[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-1900827"></a>

## glMultTransposeMatrixf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2798 · prototype

```
GLAPI void GLAPIENTRY glMultTransposeMatrixf(const GLfloat m[16])
```

Реализация для этой записи пока не установлена.

<a id="sym-1900828"></a>

## glSampleCoverage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2800 · prototype

```
GLAPI void GLAPIENTRY glSampleCoverage(GLclampf value,GLboolean invert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900829"></a>

## glActiveTextureARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2957 · prototype

```
GLAPI void GLAPIENTRY glActiveTextureARB(GLenum texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900830"></a>

## glClientActiveTextureARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2958 · prototype

```
GLAPI void GLAPIENTRY glClientActiveTextureARB(GLenum texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900831"></a>

## glMultiTexCoord1dARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2959 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1dARB(GLenum target,GLdouble s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900832"></a>

## glMultiTexCoord1dvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2960 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1dvARB(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900833"></a>

## glMultiTexCoord1fARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2961 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1fARB(GLenum target,GLfloat s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900834"></a>

## glMultiTexCoord1fvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2962 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1fvARB(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900835"></a>

## glMultiTexCoord1iARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2963 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1iARB(GLenum target,GLint s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900836"></a>

## glMultiTexCoord1ivARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2964 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1ivARB(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900837"></a>

## glMultiTexCoord1sARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2965 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1sARB(GLenum target,GLshort s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900838"></a>

## glMultiTexCoord1svARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2966 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord1svARB(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900839"></a>

## glMultiTexCoord2dARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2967 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2dARB(GLenum target,GLdouble s,GLdouble t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900840"></a>

## glMultiTexCoord2dvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2968 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2dvARB(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900841"></a>

## glMultiTexCoord2fARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2969 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2fARB(GLenum target,GLfloat s,GLfloat t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900842"></a>

## glMultiTexCoord2fvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2970 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2fvARB(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900843"></a>

## glMultiTexCoord2iARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2971 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2iARB(GLenum target,GLint s,GLint t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900844"></a>

## glMultiTexCoord2ivARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2972 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2ivARB(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900845"></a>

## glMultiTexCoord2sARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2973 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2sARB(GLenum target,GLshort s,GLshort t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900846"></a>

## glMultiTexCoord2svARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2974 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord2svARB(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900847"></a>

## glMultiTexCoord3dARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2975 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3dARB(GLenum target,GLdouble s,GLdouble t,GLdouble r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900848"></a>

## glMultiTexCoord3dvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2976 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3dvARB(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900849"></a>

## glMultiTexCoord3fARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2977 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3fARB(GLenum target,GLfloat s,GLfloat t,GLfloat r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900850"></a>

## glMultiTexCoord3fvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2978 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3fvARB(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900851"></a>

## glMultiTexCoord3iARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2979 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3iARB(GLenum target,GLint s,GLint t,GLint r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900852"></a>

## glMultiTexCoord3ivARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2980 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3ivARB(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900853"></a>

## glMultiTexCoord3sARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2981 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3sARB(GLenum target,GLshort s,GLshort t,GLshort r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900854"></a>

## glMultiTexCoord3svARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2982 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord3svARB(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900855"></a>

## glMultiTexCoord4dARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2983 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4dARB(GLenum target,GLdouble s,GLdouble t,GLdouble r,GLdouble q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900856"></a>

## glMultiTexCoord4dvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2984 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4dvARB(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900857"></a>

## glMultiTexCoord4fARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2985 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4fARB(GLenum target,GLfloat s,GLfloat t,GLfloat r,GLfloat q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900858"></a>

## glMultiTexCoord4fvARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2986 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4fvARB(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900859"></a>

## glMultiTexCoord4iARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2987 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4iARB(GLenum target,GLint s,GLint t,GLint r,GLint q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900860"></a>

## glMultiTexCoord4ivARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2988 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4ivARB(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900861"></a>

## glMultiTexCoord4sARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2989 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4sARB(GLenum target,GLshort s,GLshort t,GLshort r,GLshort q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900862"></a>

## glMultiTexCoord4svARB

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl.h, строка 2990 · prototype

```
GLAPI void GLAPIENTRY glMultiTexCoord4svARB(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900863"></a>

## glDrawRangeElements

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 412 · prototype

```
GLAPI void APIENTRY glDrawRangeElements(GLenum mode,GLuint start,GLuint end,GLsizei count,GLenum type,const void * indices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900864"></a>

## glTexImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 413 · prototype

```
GLAPI void APIENTRY glTexImage3D(GLenum target,GLint level,GLint internalformat,GLsizei width,GLsizei height,GLsizei depth,GLint border,GLenum format,GLenum type,const void * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900865"></a>

## glTexSubImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 414 · prototype

```
GLAPI void APIENTRY glTexSubImage3D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint zoffset,GLsizei width,GLsizei height,GLsizei depth,GLenum format,GLenum type,const void * pixels)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900866"></a>

## glCopyTexSubImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 415 · prototype

```
GLAPI void APIENTRY glCopyTexSubImage3D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint zoffset,GLint x,GLint y,GLsizei width,GLsizei height)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900867"></a>

## glActiveTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 564 · prototype

```
GLAPI void APIENTRY glActiveTexture(GLenum texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900868"></a>

## glSampleCoverage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 565 · prototype

```
GLAPI void APIENTRY glSampleCoverage(GLfloat value,GLboolean invert)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900869"></a>

## glCompressedTexImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 566 · prototype

```
GLAPI void APIENTRY glCompressedTexImage3D(GLenum target,GLint level,GLenum internalformat,GLsizei width,GLsizei height,GLsizei depth,GLint border,GLsizei imageSize,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900870"></a>

## glCompressedTexImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 567 · prototype

```
GLAPI void APIENTRY glCompressedTexImage2D(GLenum target,GLint level,GLenum internalformat,GLsizei width,GLsizei height,GLint border,GLsizei imageSize,const void * data)
```

[Одноимённые определения макроса](macros.md#macro-2297)

<a id="sym-1900871"></a>

## glCompressedTexImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 568 · prototype

```
GLAPI void APIENTRY glCompressedTexImage1D(GLenum target,GLint level,GLenum internalformat,GLsizei width,GLint border,GLsizei imageSize,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900872"></a>

## glCompressedTexSubImage3D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 569 · prototype

```
GLAPI void APIENTRY glCompressedTexSubImage3D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLint zoffset,GLsizei width,GLsizei height,GLsizei depth,GLenum format,GLsizei imageSize,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900873"></a>

## glCompressedTexSubImage2D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 570 · prototype

```
GLAPI void APIENTRY glCompressedTexSubImage2D(GLenum target,GLint level,GLint xoffset,GLint yoffset,GLsizei width,GLsizei height,GLenum format,GLsizei imageSize,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900874"></a>

## glCompressedTexSubImage1D

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 571 · prototype

```
GLAPI void APIENTRY glCompressedTexSubImage1D(GLenum target,GLint level,GLint xoffset,GLsizei width,GLenum format,GLsizei imageSize,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900875"></a>

## glGetCompressedTexImage

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 572 · prototype

```
GLAPI void APIENTRY glGetCompressedTexImage(GLenum target,GLint level,void * img)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900876"></a>

## glClientActiveTexture

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 573 · prototype

```
GLAPI void APIENTRY glClientActiveTexture(GLenum texture)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900877"></a>

## glMultiTexCoord1d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 574 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1d(GLenum target,GLdouble s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900878"></a>

## glMultiTexCoord1dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 575 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900879"></a>

## glMultiTexCoord1f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 576 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1f(GLenum target,GLfloat s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900880"></a>

## glMultiTexCoord1fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 577 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900881"></a>

## glMultiTexCoord1i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 578 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1i(GLenum target,GLint s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900882"></a>

## glMultiTexCoord1iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 579 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900883"></a>

## glMultiTexCoord1s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 580 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1s(GLenum target,GLshort s)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900884"></a>

## glMultiTexCoord1sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 581 · prototype

```
GLAPI void APIENTRY glMultiTexCoord1sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900885"></a>

## glMultiTexCoord2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 582 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2d(GLenum target,GLdouble s,GLdouble t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900886"></a>

## glMultiTexCoord2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 583 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900887"></a>

## glMultiTexCoord2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 584 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2f(GLenum target,GLfloat s,GLfloat t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900888"></a>

## glMultiTexCoord2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 585 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900889"></a>

## glMultiTexCoord2i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 586 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2i(GLenum target,GLint s,GLint t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900890"></a>

## glMultiTexCoord2iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 587 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900891"></a>

## glMultiTexCoord2s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 588 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2s(GLenum target,GLshort s,GLshort t)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900892"></a>

## glMultiTexCoord2sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 589 · prototype

```
GLAPI void APIENTRY glMultiTexCoord2sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900893"></a>

## glMultiTexCoord3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 590 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3d(GLenum target,GLdouble s,GLdouble t,GLdouble r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900894"></a>

## glMultiTexCoord3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 591 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900895"></a>

## glMultiTexCoord3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 592 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3f(GLenum target,GLfloat s,GLfloat t,GLfloat r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900896"></a>

## glMultiTexCoord3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 593 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900897"></a>

## glMultiTexCoord3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 594 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3i(GLenum target,GLint s,GLint t,GLint r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900898"></a>

## glMultiTexCoord3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 595 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900899"></a>

## glMultiTexCoord3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 596 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3s(GLenum target,GLshort s,GLshort t,GLshort r)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900900"></a>

## glMultiTexCoord3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 597 · prototype

```
GLAPI void APIENTRY glMultiTexCoord3sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900901"></a>

## glMultiTexCoord4d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 598 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4d(GLenum target,GLdouble s,GLdouble t,GLdouble r,GLdouble q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900902"></a>

## glMultiTexCoord4dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 599 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4dv(GLenum target,const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900903"></a>

## glMultiTexCoord4f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 600 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4f(GLenum target,GLfloat s,GLfloat t,GLfloat r,GLfloat q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900904"></a>

## glMultiTexCoord4fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 601 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4fv(GLenum target,const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900905"></a>

## glMultiTexCoord4i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 602 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4i(GLenum target,GLint s,GLint t,GLint r,GLint q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900906"></a>

## glMultiTexCoord4iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 603 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4iv(GLenum target,const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900907"></a>

## glMultiTexCoord4s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 604 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4s(GLenum target,GLshort s,GLshort t,GLshort r,GLshort q)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900908"></a>

## glMultiTexCoord4sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 605 · prototype

```
GLAPI void APIENTRY glMultiTexCoord4sv(GLenum target,const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900909"></a>

## glLoadTransposeMatrixf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 606 · prototype

```
GLAPI void APIENTRY glLoadTransposeMatrixf(const GLfloat * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900910"></a>

## glLoadTransposeMatrixd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 607 · prototype

```
GLAPI void APIENTRY glLoadTransposeMatrixd(const GLdouble * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900911"></a>

## glMultTransposeMatrixf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 608 · prototype

```
GLAPI void APIENTRY glMultTransposeMatrixf(const GLfloat * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900912"></a>

## glMultTransposeMatrixd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 609 · prototype

```
GLAPI void APIENTRY glMultTransposeMatrixd(const GLdouble * m)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900913"></a>

## glBlendFuncSeparate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 713 · prototype

```
GLAPI void APIENTRY glBlendFuncSeparate(GLenum sfactorRGB,GLenum dfactorRGB,GLenum sfactorAlpha,GLenum dfactorAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900914"></a>

## glMultiDrawArrays

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 714 · prototype

```
GLAPI void APIENTRY glMultiDrawArrays(GLenum mode,const GLint * first,const GLsizei * count,GLsizei drawcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900915"></a>

## glMultiDrawElements

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 715 · prototype

```
GLAPI void APIENTRY glMultiDrawElements(GLenum mode,const GLsizei * count,GLenum type,const void * const * indices,GLsizei drawcount)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900916"></a>

## glPointParameterf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 716 · prototype

```
GLAPI void APIENTRY glPointParameterf(GLenum pname,GLfloat param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900917"></a>

## glPointParameterfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 717 · prototype

```
GLAPI void APIENTRY glPointParameterfv(GLenum pname,const GLfloat * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900918"></a>

## glPointParameteri

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 718 · prototype

```
GLAPI void APIENTRY glPointParameteri(GLenum pname,GLint param)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900919"></a>

## glPointParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 719 · prototype

```
GLAPI void APIENTRY glPointParameteriv(GLenum pname,const GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900920"></a>

## glFogCoordf

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 720 · prototype

```
GLAPI void APIENTRY glFogCoordf(GLfloat coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900921"></a>

## glFogCoordfv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 721 · prototype

```
GLAPI void APIENTRY glFogCoordfv(const GLfloat * coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900922"></a>

## glFogCoordd

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 722 · prototype

```
GLAPI void APIENTRY glFogCoordd(GLdouble coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900923"></a>

## glFogCoorddv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 723 · prototype

```
GLAPI void APIENTRY glFogCoorddv(const GLdouble * coord)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900924"></a>

## glFogCoordPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 724 · prototype

```
GLAPI void APIENTRY glFogCoordPointer(GLenum type,GLsizei stride,const void * pointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900925"></a>

## glSecondaryColor3b

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 725 · prototype

```
GLAPI void APIENTRY glSecondaryColor3b(GLbyte red,GLbyte green,GLbyte blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900926"></a>

## glSecondaryColor3bv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 726 · prototype

```
GLAPI void APIENTRY glSecondaryColor3bv(const GLbyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900927"></a>

## glSecondaryColor3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 727 · prototype

```
GLAPI void APIENTRY glSecondaryColor3d(GLdouble red,GLdouble green,GLdouble blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900928"></a>

## glSecondaryColor3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 728 · prototype

```
GLAPI void APIENTRY glSecondaryColor3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900929"></a>

## glSecondaryColor3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 729 · prototype

```
GLAPI void APIENTRY glSecondaryColor3f(GLfloat red,GLfloat green,GLfloat blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900930"></a>

## glSecondaryColor3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 730 · prototype

```
GLAPI void APIENTRY glSecondaryColor3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900931"></a>

## glSecondaryColor3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 731 · prototype

```
GLAPI void APIENTRY glSecondaryColor3i(GLint red,GLint green,GLint blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900932"></a>

## glSecondaryColor3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 732 · prototype

```
GLAPI void APIENTRY glSecondaryColor3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900933"></a>

## glSecondaryColor3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 733 · prototype

```
GLAPI void APIENTRY glSecondaryColor3s(GLshort red,GLshort green,GLshort blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900934"></a>

## glSecondaryColor3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 734 · prototype

```
GLAPI void APIENTRY glSecondaryColor3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900935"></a>

## glSecondaryColor3ub

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 735 · prototype

```
GLAPI void APIENTRY glSecondaryColor3ub(GLubyte red,GLubyte green,GLubyte blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900936"></a>

## glSecondaryColor3ubv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 736 · prototype

```
GLAPI void APIENTRY glSecondaryColor3ubv(const GLubyte * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900937"></a>

## glSecondaryColor3ui

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 737 · prototype

```
GLAPI void APIENTRY glSecondaryColor3ui(GLuint red,GLuint green,GLuint blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900938"></a>

## glSecondaryColor3uiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 738 · prototype

```
GLAPI void APIENTRY glSecondaryColor3uiv(const GLuint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900939"></a>

## glSecondaryColor3us

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 739 · prototype

```
GLAPI void APIENTRY glSecondaryColor3us(GLushort red,GLushort green,GLushort blue)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900940"></a>

## glSecondaryColor3usv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 740 · prototype

```
GLAPI void APIENTRY glSecondaryColor3usv(const GLushort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900941"></a>

## glSecondaryColorPointer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 741 · prototype

```
GLAPI void APIENTRY glSecondaryColorPointer(GLint size,GLenum type,GLsizei stride,const void * pointer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900942"></a>

## glWindowPos2d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 742 · prototype

```
GLAPI void APIENTRY glWindowPos2d(GLdouble x,GLdouble y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900943"></a>

## glWindowPos2dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 743 · prototype

```
GLAPI void APIENTRY glWindowPos2dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900944"></a>

## glWindowPos2f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 744 · prototype

```
GLAPI void APIENTRY glWindowPos2f(GLfloat x,GLfloat y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900945"></a>

## glWindowPos2fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 745 · prototype

```
GLAPI void APIENTRY glWindowPos2fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900946"></a>

## glWindowPos2i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 746 · prototype

```
GLAPI void APIENTRY glWindowPos2i(GLint x,GLint y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900947"></a>

## glWindowPos2iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 747 · prototype

```
GLAPI void APIENTRY glWindowPos2iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900948"></a>

## glWindowPos2s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 748 · prototype

```
GLAPI void APIENTRY glWindowPos2s(GLshort x,GLshort y)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900949"></a>

## glWindowPos2sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 749 · prototype

```
GLAPI void APIENTRY glWindowPos2sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900950"></a>

## glWindowPos3d

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 750 · prototype

```
GLAPI void APIENTRY glWindowPos3d(GLdouble x,GLdouble y,GLdouble z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900951"></a>

## glWindowPos3dv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 751 · prototype

```
GLAPI void APIENTRY glWindowPos3dv(const GLdouble * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900952"></a>

## glWindowPos3f

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 752 · prototype

```
GLAPI void APIENTRY glWindowPos3f(GLfloat x,GLfloat y,GLfloat z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900953"></a>

## glWindowPos3fv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 753 · prototype

```
GLAPI void APIENTRY glWindowPos3fv(const GLfloat * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900954"></a>

## glWindowPos3i

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 754 · prototype

```
GLAPI void APIENTRY glWindowPos3i(GLint x,GLint y,GLint z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900955"></a>

## glWindowPos3iv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 755 · prototype

```
GLAPI void APIENTRY glWindowPos3iv(const GLint * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900956"></a>

## glWindowPos3s

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 756 · prototype

```
GLAPI void APIENTRY glWindowPos3s(GLshort x,GLshort y,GLshort z)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900957"></a>

## glWindowPos3sv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 757 · prototype

```
GLAPI void APIENTRY glWindowPos3sv(const GLshort * v)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900958"></a>

## glBlendColor

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 758 · prototype

```
GLAPI void APIENTRY glBlendColor(GLfloat red,GLfloat green,GLfloat blue,GLfloat alpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900959"></a>

## glBlendEquation

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 759 · prototype

```
GLAPI void APIENTRY glBlendEquation(GLenum mode)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900960"></a>

## glGenQueries

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 837 · prototype

```
GLAPI void APIENTRY glGenQueries(GLsizei n,GLuint * ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900961"></a>

## glDeleteQueries

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 838 · prototype

```
GLAPI void APIENTRY glDeleteQueries(GLsizei n,const GLuint * ids)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900962"></a>

## glIsQuery

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 839 · prototype

```
GLAPI GLboolean APIENTRY glIsQuery(GLuint id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900963"></a>

## glBeginQuery

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 840 · prototype

```
GLAPI void APIENTRY glBeginQuery(GLenum target,GLuint id)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900964"></a>

## glEndQuery

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 841 · prototype

```
GLAPI void APIENTRY glEndQuery(GLenum target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900965"></a>

## glGetQueryiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 842 · prototype

```
GLAPI void APIENTRY glGetQueryiv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900966"></a>

## glGetQueryObjectiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 843 · prototype

```
GLAPI void APIENTRY glGetQueryObjectiv(GLuint id,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900967"></a>

## glGetQueryObjectuiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 844 · prototype

```
GLAPI void APIENTRY glGetQueryObjectuiv(GLuint id,GLenum pname,GLuint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900968"></a>

## glBindBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 845 · prototype

```
GLAPI void APIENTRY glBindBuffer(GLenum target,GLuint buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900969"></a>

## glDeleteBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 846 · prototype

```
GLAPI void APIENTRY glDeleteBuffers(GLsizei n,const GLuint * buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900970"></a>

## glGenBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 847 · prototype

```
GLAPI void APIENTRY glGenBuffers(GLsizei n,GLuint * buffers)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900971"></a>

## glIsBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 848 · prototype

```
GLAPI GLboolean APIENTRY glIsBuffer(GLuint buffer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900972"></a>

## glBufferData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 849 · prototype

```
GLAPI void APIENTRY glBufferData(GLenum target,GLsizeiptr size,const void * data,GLenum usage)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900973"></a>

## glBufferSubData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 850 · prototype

```
GLAPI void APIENTRY glBufferSubData(GLenum target,GLintptr offset,GLsizeiptr size,const void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900974"></a>

## glGetBufferSubData

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 851 · prototype

```
GLAPI void APIENTRY glGetBufferSubData(GLenum target,GLintptr offset,GLsizeiptr size,void * data)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900975"></a>

## glMapBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 852 · prototype

```
GLAPI void * APIENTRY glMapBuffer(GLenum target,GLenum access)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900976"></a>

## glUnmapBuffer

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 853 · prototype

```
GLAPI GLboolean APIENTRY glUnmapBuffer(GLenum target)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900977"></a>

## glGetBufferParameteriv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 854 · prototype

```
GLAPI void APIENTRY glGetBufferParameteriv(GLenum target,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900978"></a>

## glGetBufferPointerv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 855 · prototype

```
GLAPI void APIENTRY glGetBufferPointerv(GLenum target,GLenum pname,void ** params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900979"></a>

## glBlendEquationSeparate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1040 · prototype

```
GLAPI void APIENTRY glBlendEquationSeparate(GLenum modeRGB,GLenum modeAlpha)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900980"></a>

## glDrawBuffers

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1041 · prototype

```
GLAPI void APIENTRY glDrawBuffers(GLsizei n,const GLenum * bufs)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900981"></a>

## glStencilOpSeparate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1042 · prototype

```
GLAPI void APIENTRY glStencilOpSeparate(GLenum face,GLenum sfail,GLenum dpfail,GLenum dppass)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900982"></a>

## glStencilFuncSeparate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1043 · prototype

```
GLAPI void APIENTRY glStencilFuncSeparate(GLenum face,GLenum func,GLint ref,GLuint mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900983"></a>

## glStencilMaskSeparate

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1044 · prototype

```
GLAPI void APIENTRY glStencilMaskSeparate(GLenum face,GLuint mask)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900984"></a>

## glAttachShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1045 · prototype

```
GLAPI void APIENTRY glAttachShader(GLuint program,GLuint shader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900985"></a>

## glBindAttribLocation

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1046 · prototype

```
GLAPI void APIENTRY glBindAttribLocation(GLuint program,GLuint index,const GLchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900986"></a>

## glCompileShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1047 · prototype

```
GLAPI void APIENTRY glCompileShader(GLuint shader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900987"></a>

## glCreateProgram

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1048 · prototype

```
GLAPI GLuint APIENTRY glCreateProgram(void)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900988"></a>

## glCreateShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1049 · prototype

```
GLAPI GLuint APIENTRY glCreateShader(GLenum type)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900989"></a>

## glDeleteProgram

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1050 · prototype

```
GLAPI void APIENTRY glDeleteProgram(GLuint program)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900990"></a>

## glDeleteShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1051 · prototype

```
GLAPI void APIENTRY glDeleteShader(GLuint shader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900991"></a>

## glDetachShader

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1052 · prototype

```
GLAPI void APIENTRY glDetachShader(GLuint program,GLuint shader)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900992"></a>

## glDisableVertexAttribArray

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1053 · prototype

```
GLAPI void APIENTRY glDisableVertexAttribArray(GLuint index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900993"></a>

## glEnableVertexAttribArray

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1054 · prototype

```
GLAPI void APIENTRY glEnableVertexAttribArray(GLuint index)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900994"></a>

## glGetActiveAttrib

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1055 · prototype

```
GLAPI void APIENTRY glGetActiveAttrib(GLuint program,GLuint index,GLsizei bufSize,GLsizei * length,GLint * size,GLenum * type,GLchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900995"></a>

## glGetActiveUniform

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1056 · prototype

```
GLAPI void APIENTRY glGetActiveUniform(GLuint program,GLuint index,GLsizei bufSize,GLsizei * length,GLint * size,GLenum * type,GLchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900996"></a>

## glGetAttachedShaders

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1057 · prototype

```
GLAPI void APIENTRY glGetAttachedShaders(GLuint program,GLsizei maxCount,GLsizei * count,GLuint * shaders)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900997"></a>

## glGetAttribLocation

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1058 · prototype

```
GLAPI GLint APIENTRY glGetAttribLocation(GLuint program,const GLchar * name)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900998"></a>

## glGetProgramiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1059 · prototype

```
GLAPI void APIENTRY glGetProgramiv(GLuint program,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

<a id="sym-1900999"></a>

## glGetProgramInfoLog

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1060 · prototype

```
GLAPI void APIENTRY glGetProgramInfoLog(GLuint program,GLsizei bufSize,GLsizei * length,GLchar * infoLog)
```

Реализация для этой записи пока не установлена.

<a id="sym-1901000"></a>

## glGetShaderiv

Source/ThirdParty/SDL3/SDL-gui-backend/include/SDL3/SDL_opengl_glext.h, строка 1061 · prototype

```
GLAPI void APIENTRY glGetShaderiv(GLuint shader,GLenum pname,GLint * params)
```

Реализация для этой записи пока не установлена.

