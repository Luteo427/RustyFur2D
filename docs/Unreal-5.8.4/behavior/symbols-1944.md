# Записи 1943001–1944000

[По модулям](README.md) · [Предыдущий том](symbols-1943.md) · [Следующий том](symbols-1945.md)

<a id="sym-1943001"></a>

## string_VkDeviceQueueCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6364 · function

```
std::string string_VkDeviceQueueCreateFlags(VkDeviceQueueCreateFlags input_value)
```

AST · строки 6364–6377

```
6365 Объявляет — std::string ret;
6366 Объявляет — int index = 0;
6367 Цикл с условием — while(input_value)
6368   Если (input_value & 1)
6369     Если ( !ret.empty())
6369       Вызывает ret.append("|")
6370     Вызывает ret.append(string_VkDeviceQueueCreateFlagBits(static_cast<VkDeviceQueueCreateFlagBits>(1U << index)))
6372   Операция — ++index
6373   Обновляет input_value операцией >>= с 1
6375 Если (ret.empty())
6375   Вызывает ret.append("VkDeviceQueueCreateFlags(0)")
6376 Возвращает ret
```

<a id="sym-1943002"></a>

## string_VkPipelineStageFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6379 · function

```
const char * string_VkPipelineStageFlagBits(VkPipelineStageFlagBits input_value)
```

AST · строки 6379–6438

```
6380 Выбор ветви — switch (input_value)
6381   Ветка VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT
6382     Возвращает "VK_PIPELINE_STAGE_TOP_OF_PIPE_BIT"
6383   Ветка VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT
6384     Возвращает "VK_PIPELINE_STAGE_DRAW_INDIRECT_BIT"
6385   Ветка VK_PIPELINE_STAGE_VERTEX_INPUT_BIT
6386     Возвращает "VK_PIPELINE_STAGE_VERTEX_INPUT_BIT"
6387   Ветка VK_PIPELINE_STAGE_VERTEX_SHADER_BIT
6388     Возвращает "VK_PIPELINE_STAGE_VERTEX_SHADER_BIT"
6389   Ветка VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT
6390     Возвращает "VK_PIPELINE_STAGE_TESSELLATION_CONTROL_SHADER_BIT"
6391   Ветка VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT
6392     Возвращает "VK_PIPELINE_STAGE_TESSELLATION_EVALUATION_SHADER_BIT"
6393   Ветка VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT
6394     Возвращает "VK_PIPELINE_STAGE_GEOMETRY_SHADER_BIT"
6395   Ветка VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT
6396     Возвращает "VK_PIPELINE_STAGE_FRAGMENT_SHADER_BIT"
6397   Ветка VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT
6398     Возвращает "VK_PIPELINE_STAGE_EARLY_FRAGMENT_TESTS_BIT"
6399   Ветка VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT
6400     Возвращает "VK_PIPELINE_STAGE_LATE_FRAGMENT_TESTS_BIT"
6401   Ветка VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT
6402     Возвращает "VK_PIPELINE_STAGE_COLOR_ATTACHMENT_OUTPUT_BIT"
6403   Ветка VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT
6404     Возвращает "VK_PIPELINE_STAGE_COMPUTE_SHADER_BIT"
6405   Ветка VK_PIPELINE_STAGE_TRANSFER_BIT
6406     Возвращает "VK_PIPELINE_STAGE_TRANSFER_BIT"
6407   Ветка VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT
6408     Возвращает "VK_PIPELINE_STAGE_BOTTOM_OF_PIPE_BIT"
6409   Ветка VK_PIPELINE_STAGE_HOST_BIT
6410     Возвращает "VK_PIPELINE_STAGE_HOST_BIT"
6411   Ветка VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT
6412     Возвращает "VK_PIPELINE_STAGE_ALL_GRAPHICS_BIT"
6413   Ветка VK_PIPELINE_STAGE_ALL_COMMANDS_BIT
6414     Возвращает "VK_PIPELINE_STAGE_ALL_COMMANDS_BIT"
6415   Ветка VK_PIPELINE_STAGE_NONE
6416     Возвращает "VK_PIPELINE_STAGE_NONE"
6417   Ветка VK_PIPELINE_STAGE_TRANSFORM_FEEDBACK_BIT_EXT
6418     Возвращает "VK_PIPELINE_STAGE_TRANSFORM_FEEDBACK_BIT_EXT"
6419   Ветка VK_PIPELINE_STAGE_CONDITIONAL_RENDERING_BIT_EXT
6420     Возвращает "VK_PIPELINE_STAGE_CONDITIONAL_RENDERING_BIT_EXT"
6421   Ветка VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR
6422     Возвращает "VK_PIPELINE_STAGE_ACCELERATION_STRUCTURE_BUILD_BIT_KHR"
6423   Ветка VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR
6424     Возвращает "VK_PIPELINE_STAGE_RAY_TRACING_SHADER_BIT_KHR"
6425   Ветка VK_PIPELINE_STAGE_FRAGMENT_DENSITY_PROCESS_BIT_EXT
6426     Возвращает "VK_PIPELINE_STAGE_FRAGMENT_DENSITY_PROCESS_BIT_EXT"
6427   Ветка VK_PIPELINE_STAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
6428     Возвращает "VK_PIPELINE_STAGE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
6429   Ветка VK_PIPELINE_STAGE_TASK_SHADER_BIT_EXT
6430     Возвращает "VK_PIPELINE_STAGE_TASK_SHADER_BIT_EXT"
6431   Ветка VK_PIPELINE_STAGE_MESH_SHADER_BIT_EXT
6432     Возвращает "VK_PIPELINE_STAGE_MESH_SHADER_BIT_EXT"
6433   Ветка VK_PIPELINE_STAGE_COMMAND_PREPROCESS_BIT_EXT
6434     Возвращает "VK_PIPELINE_STAGE_COMMAND_PREPROCESS_BIT_EXT"
6435   Ветка default
6436     Возвращает "Unhandled VkPipelineStageFlagBits"
```

<a id="sym-1943003"></a>

## string_VkPipelineStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6441 · function

```
std::string string_VkPipelineStageFlags(VkPipelineStageFlags input_value)
```

AST · строки 6441–6454

```
6442 Объявляет — std::string ret;
6443 Объявляет — int index = 0;
6444 Цикл с условием — while(input_value)
6445   Если (input_value & 1)
6446     Если ( !ret.empty())
6446       Вызывает ret.append("|")
6447     Вызывает ret.append(string_VkPipelineStageFlagBits(static_cast<VkPipelineStageFlagBits>(1U << index)))
6449   Операция — ++index
6450   Обновляет input_value операцией >>= с 1
6452 Если (ret.empty())
6452   Вызывает ret.append("VkPipelineStageFlags(0)")
6453 Возвращает ret
```

<a id="sym-1943004"></a>

## string_VkMemoryMapFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6456 · function

```
const char * string_VkMemoryMapFlagBits(VkMemoryMapFlagBits input_value)
```

AST · строки 6456–6463

```
6457 Выбор ветви — switch (input_value)
6458   Ветка VK_MEMORY_MAP_PLACED_BIT_EXT
6459     Возвращает "VK_MEMORY_MAP_PLACED_BIT_EXT"
6460   Ветка default
6461     Возвращает "Unhandled VkMemoryMapFlagBits"
```

<a id="sym-1943005"></a>

## string_VkMemoryMapFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6466 · function

```
std::string string_VkMemoryMapFlags(VkMemoryMapFlags input_value)
```

AST · строки 6466–6479

```
6467 Объявляет — std::string ret;
6468 Объявляет — int index = 0;
6469 Цикл с условием — while(input_value)
6470   Если (input_value & 1)
6471     Если ( !ret.empty())
6471       Вызывает ret.append("|")
6472     Вызывает ret.append(string_VkMemoryMapFlagBits(static_cast<VkMemoryMapFlagBits>(1U << index)))
6474   Операция — ++index
6475   Обновляет input_value операцией >>= с 1
6477 Если (ret.empty())
6477   Вызывает ret.append("VkMemoryMapFlags(0)")
6478 Возвращает ret
```

<a id="sym-1943006"></a>

## string_VkSparseMemoryBindFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6481 · function

```
const char * string_VkSparseMemoryBindFlagBits(VkSparseMemoryBindFlagBits input_value)
```

AST · строки 6481–6488

```
6482 Выбор ветви — switch (input_value)
6483   Ветка VK_SPARSE_MEMORY_BIND_METADATA_BIT
6484     Возвращает "VK_SPARSE_MEMORY_BIND_METADATA_BIT"
6485   Ветка default
6486     Возвращает "Unhandled VkSparseMemoryBindFlagBits"
```

<a id="sym-1943007"></a>

## string_VkSparseMemoryBindFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6491 · function

```
std::string string_VkSparseMemoryBindFlags(VkSparseMemoryBindFlags input_value)
```

AST · строки 6491–6504

```
6492 Объявляет — std::string ret;
6493 Объявляет — int index = 0;
6494 Цикл с условием — while(input_value)
6495   Если (input_value & 1)
6496     Если ( !ret.empty())
6496       Вызывает ret.append("|")
6497     Вызывает ret.append(string_VkSparseMemoryBindFlagBits(static_cast<VkSparseMemoryBindFlagBits>(1U << index)))
6499   Операция — ++index
6500   Обновляет input_value операцией >>= с 1
6502 Если (ret.empty())
6502   Вызывает ret.append("VkSparseMemoryBindFlags(0)")
6503 Возвращает ret
```

<a id="sym-1943008"></a>

## string_VkSparseImageFormatFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6506 · function

```
const char * string_VkSparseImageFormatFlagBits(VkSparseImageFormatFlagBits input_value)
```

AST · строки 6506–6517

```
6507 Выбор ветви — switch (input_value)
6508   Ветка VK_SPARSE_IMAGE_FORMAT_SINGLE_MIPTAIL_BIT
6509     Возвращает "VK_SPARSE_IMAGE_FORMAT_SINGLE_MIPTAIL_BIT"
6510   Ветка VK_SPARSE_IMAGE_FORMAT_ALIGNED_MIP_SIZE_BIT
6511     Возвращает "VK_SPARSE_IMAGE_FORMAT_ALIGNED_MIP_SIZE_BIT"
6512   Ветка VK_SPARSE_IMAGE_FORMAT_NONSTANDARD_BLOCK_SIZE_BIT
6513     Возвращает "VK_SPARSE_IMAGE_FORMAT_NONSTANDARD_BLOCK_SIZE_BIT"
6514   Ветка default
6515     Возвращает "Unhandled VkSparseImageFormatFlagBits"
```

<a id="sym-1943009"></a>

## string_VkSparseImageFormatFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6520 · function

```
std::string string_VkSparseImageFormatFlags(VkSparseImageFormatFlags input_value)
```

AST · строки 6520–6533

```
6521 Объявляет — std::string ret;
6522 Объявляет — int index = 0;
6523 Цикл с условием — while(input_value)
6524   Если (input_value & 1)
6525     Если ( !ret.empty())
6525       Вызывает ret.append("|")
6526     Вызывает ret.append(string_VkSparseImageFormatFlagBits(static_cast<VkSparseImageFormatFlagBits>(1U << index)))
6528   Операция — ++index
6529   Обновляет input_value операцией >>= с 1
6531 Если (ret.empty())
6531   Вызывает ret.append("VkSparseImageFormatFlags(0)")
6532 Возвращает ret
```

<a id="sym-1943010"></a>

## string_VkFenceCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6535 · function

```
const char * string_VkFenceCreateFlagBits(VkFenceCreateFlagBits input_value)
```

AST · строки 6535–6542

```
6536 Выбор ветви — switch (input_value)
6537   Ветка VK_FENCE_CREATE_SIGNALED_BIT
6538     Возвращает "VK_FENCE_CREATE_SIGNALED_BIT"
6539   Ветка default
6540     Возвращает "Unhandled VkFenceCreateFlagBits"
```

<a id="sym-1943011"></a>

## string_VkFenceCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6545 · function

```
std::string string_VkFenceCreateFlags(VkFenceCreateFlags input_value)
```

AST · строки 6545–6558

```
6546 Объявляет — std::string ret;
6547 Объявляет — int index = 0;
6548 Цикл с условием — while(input_value)
6549   Если (input_value & 1)
6550     Если ( !ret.empty())
6550       Вызывает ret.append("|")
6551     Вызывает ret.append(string_VkFenceCreateFlagBits(static_cast<VkFenceCreateFlagBits>(1U << index)))
6553   Операция — ++index
6554   Обновляет input_value операцией >>= с 1
6556 Если (ret.empty())
6556   Вызывает ret.append("VkFenceCreateFlags(0)")
6557 Возвращает ret
```

<a id="sym-1943012"></a>

## string_VkQueryPoolCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6560 · function

```
const char * string_VkQueryPoolCreateFlagBits(VkQueryPoolCreateFlagBits input_value)
```

AST · строки 6560–6567

```
6561 Выбор ветви — switch (input_value)
6562   Ветка VK_QUERY_POOL_CREATE_RESET_BIT_KHR
6563     Возвращает "VK_QUERY_POOL_CREATE_RESET_BIT_KHR"
6564   Ветка default
6565     Возвращает "Unhandled VkQueryPoolCreateFlagBits"
```

<a id="sym-1943013"></a>

## string_VkQueryPoolCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6570 · function

```
std::string string_VkQueryPoolCreateFlags(VkQueryPoolCreateFlags input_value)
```

AST · строки 6570–6583

```
6571 Объявляет — std::string ret;
6572 Объявляет — int index = 0;
6573 Цикл с условием — while(input_value)
6574   Если (input_value & 1)
6575     Если ( !ret.empty())
6575       Вызывает ret.append("|")
6576     Вызывает ret.append(string_VkQueryPoolCreateFlagBits(static_cast<VkQueryPoolCreateFlagBits>(1U << index)))
6578   Операция — ++index
6579   Обновляет input_value операцией >>= с 1
6581 Если (ret.empty())
6581   Вызывает ret.append("VkQueryPoolCreateFlags(0)")
6582 Возвращает ret
```

<a id="sym-1943014"></a>

## string_VkQueryPipelineStatisticFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6585 · function

```
const char * string_VkQueryPipelineStatisticFlagBits(VkQueryPipelineStatisticFlagBits input_value)
```

AST · строки 6585–6618

```
6586 Выбор ветви — switch (input_value)
6587   Ветка VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_VERTICES_BIT
6588     Возвращает "VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_VERTICES_BIT"
6589   Ветка VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_PRIMITIVES_BIT
6590     Возвращает "VK_QUERY_PIPELINE_STATISTIC_INPUT_ASSEMBLY_PRIMITIVES_BIT"
6591   Ветка VK_QUERY_PIPELINE_STATISTIC_VERTEX_SHADER_INVOCATIONS_BIT
6592     Возвращает "VK_QUERY_PIPELINE_STATISTIC_VERTEX_SHADER_INVOCATIONS_BIT"
6593   Ветка VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_INVOCATIONS_BIT
6594     Возвращает "VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_INVOCATIONS_BIT"
6595   Ветка VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_PRIMITIVES_BIT
6596     Возвращает "VK_QUERY_PIPELINE_STATISTIC_GEOMETRY_SHADER_PRIMITIVES_BIT"
6597   Ветка VK_QUERY_PIPELINE_STATISTIC_CLIPPING_INVOCATIONS_BIT
6598     Возвращает "VK_QUERY_PIPELINE_STATISTIC_CLIPPING_INVOCATIONS_BIT"
6599   Ветка VK_QUERY_PIPELINE_STATISTIC_CLIPPING_PRIMITIVES_BIT
6600     Возвращает "VK_QUERY_PIPELINE_STATISTIC_CLIPPING_PRIMITIVES_BIT"
6601   Ветка VK_QUERY_PIPELINE_STATISTIC_FRAGMENT_SHADER_INVOCATIONS_BIT
6602     Возвращает "VK_QUERY_PIPELINE_STATISTIC_FRAGMENT_SHADER_INVOCATIONS_BIT"
6603   Ветка VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_CONTROL_SHADER_PATCHES_BIT
6604     Возвращает "VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_CONTROL_SHADER_PATCHES_BIT"
6605   Ветка VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_EVALUATION_SHADER_INVOCATIONS_BIT
6606     Возвращает "VK_QUERY_PIPELINE_STATISTIC_TESSELLATION_EVALUATION_SHADER_INVOCATIONS_BIT"
6607   Ветка VK_QUERY_PIPELINE_STATISTIC_COMPUTE_SHADER_INVOCATIONS_BIT
6608     Возвращает "VK_QUERY_PIPELINE_STATISTIC_COMPUTE_SHADER_INVOCATIONS_BIT"
6609   Ветка VK_QUERY_PIPELINE_STATISTIC_TASK_SHADER_INVOCATIONS_BIT_EXT
6610     Возвращает "VK_QUERY_PIPELINE_STATISTIC_TASK_SHADER_INVOCATIONS_BIT_EXT"
6611   Ветка VK_QUERY_PIPELINE_STATISTIC_MESH_SHADER_INVOCATIONS_BIT_EXT
6612     Возвращает "VK_QUERY_PIPELINE_STATISTIC_MESH_SHADER_INVOCATIONS_BIT_EXT"
6613   Ветка VK_QUERY_PIPELINE_STATISTIC_CLUSTER_CULLING_SHADER_INVOCATIONS_BIT_HUAWEI
6614     Возвращает "VK_QUERY_PIPELINE_STATISTIC_CLUSTER_CULLING_SHADER_INVOCATIONS_BIT_HUAWEI"
6615   Ветка default
6616     Возвращает "Unhandled VkQueryPipelineStatisticFlagBits"
```

<a id="sym-1943015"></a>

## string_VkQueryPipelineStatisticFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6621 · function

```
std::string string_VkQueryPipelineStatisticFlags(VkQueryPipelineStatisticFlags input_value)
```

AST · строки 6621–6634

```
6622 Объявляет — std::string ret;
6623 Объявляет — int index = 0;
6624 Цикл с условием — while(input_value)
6625   Если (input_value & 1)
6626     Если ( !ret.empty())
6626       Вызывает ret.append("|")
6627     Вызывает ret.append(string_VkQueryPipelineStatisticFlagBits(static_cast<VkQueryPipelineStatisticFlagBits>(1U << index)))
6629   Операция — ++index
6630   Обновляет input_value операцией >>= с 1
6632 Если (ret.empty())
6632   Вызывает ret.append("VkQueryPipelineStatisticFlags(0)")
6633 Возвращает ret
```

<a id="sym-1943016"></a>

## string_VkQueryResultFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6636 · function

```
const char * string_VkQueryResultFlagBits(VkQueryResultFlagBits input_value)
```

AST · строки 6636–6651

```
6637 Выбор ветви — switch (input_value)
6638   Ветка VK_QUERY_RESULT_64_BIT
6639     Возвращает "VK_QUERY_RESULT_64_BIT"
6640   Ветка VK_QUERY_RESULT_WAIT_BIT
6641     Возвращает "VK_QUERY_RESULT_WAIT_BIT"
6642   Ветка VK_QUERY_RESULT_WITH_AVAILABILITY_BIT
6643     Возвращает "VK_QUERY_RESULT_WITH_AVAILABILITY_BIT"
6644   Ветка VK_QUERY_RESULT_PARTIAL_BIT
6645     Возвращает "VK_QUERY_RESULT_PARTIAL_BIT"
6646   Ветка VK_QUERY_RESULT_WITH_STATUS_BIT_KHR
6647     Возвращает "VK_QUERY_RESULT_WITH_STATUS_BIT_KHR"
6648   Ветка default
6649     Возвращает "Unhandled VkQueryResultFlagBits"
```

<a id="sym-1943017"></a>

## string_VkQueryResultFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6654 · function

```
std::string string_VkQueryResultFlags(VkQueryResultFlags input_value)
```

AST · строки 6654–6667

```
6655 Объявляет — std::string ret;
6656 Объявляет — int index = 0;
6657 Цикл с условием — while(input_value)
6658   Если (input_value & 1)
6659     Если ( !ret.empty())
6659       Вызывает ret.append("|")
6660     Вызывает ret.append(string_VkQueryResultFlagBits(static_cast<VkQueryResultFlagBits>(1U << index)))
6662   Операция — ++index
6663   Обновляет input_value операцией >>= с 1
6665 Если (ret.empty())
6665   Вызывает ret.append("VkQueryResultFlags(0)")
6666 Возвращает ret
```

<a id="sym-1943018"></a>

## string_VkBufferCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6669 · function

```
const char * string_VkBufferCreateFlagBits(VkBufferCreateFlagBits input_value)
```

AST · строки 6669–6688

```
6670 Выбор ветви — switch (input_value)
6671   Ветка VK_BUFFER_CREATE_SPARSE_BINDING_BIT
6672     Возвращает "VK_BUFFER_CREATE_SPARSE_BINDING_BIT"
6673   Ветка VK_BUFFER_CREATE_SPARSE_RESIDENCY_BIT
6674     Возвращает "VK_BUFFER_CREATE_SPARSE_RESIDENCY_BIT"
6675   Ветка VK_BUFFER_CREATE_SPARSE_ALIASED_BIT
6676     Возвращает "VK_BUFFER_CREATE_SPARSE_ALIASED_BIT"
6677   Ветка VK_BUFFER_CREATE_PROTECTED_BIT
6678     Возвращает "VK_BUFFER_CREATE_PROTECTED_BIT"
6679   Ветка VK_BUFFER_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT
6680     Возвращает "VK_BUFFER_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT"
6681   Ветка VK_BUFFER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT
6682     Возвращает "VK_BUFFER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT"
6683   Ветка VK_BUFFER_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR
6684     Возвращает "VK_BUFFER_CREATE_VIDEO_PROFILE_INDEPENDENT_BIT_KHR"
6685   Ветка default
6686     Возвращает "Unhandled VkBufferCreateFlagBits"
```

<a id="sym-1943019"></a>

## string_VkBufferCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6691 · function

```
std::string string_VkBufferCreateFlags(VkBufferCreateFlags input_value)
```

AST · строки 6691–6704

```
6692 Объявляет — std::string ret;
6693 Объявляет — int index = 0;
6694 Цикл с условием — while(input_value)
6695   Если (input_value & 1)
6696     Если ( !ret.empty())
6696       Вызывает ret.append("|")
6697     Вызывает ret.append(string_VkBufferCreateFlagBits(static_cast<VkBufferCreateFlagBits>(1U << index)))
6699   Операция — ++index
6700   Обновляет input_value операцией >>= с 1
6702 Если (ret.empty())
6702   Вызывает ret.append("VkBufferCreateFlags(0)")
6703 Возвращает ret
```

<a id="sym-1943020"></a>

## string_VkBufferUsageFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6706 · function

```
const char * string_VkBufferUsageFlagBits(VkBufferUsageFlagBits input_value)
```

AST · строки 6706–6769

```
6707 Выбор ветви — switch (input_value)
6708   Ветка VK_BUFFER_USAGE_TRANSFER_SRC_BIT
6709     Возвращает "VK_BUFFER_USAGE_TRANSFER_SRC_BIT"
6710   Ветка VK_BUFFER_USAGE_TRANSFER_DST_BIT
6711     Возвращает "VK_BUFFER_USAGE_TRANSFER_DST_BIT"
6712   Ветка VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT
6713     Возвращает "VK_BUFFER_USAGE_UNIFORM_TEXEL_BUFFER_BIT"
6714   Ветка VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT
6715     Возвращает "VK_BUFFER_USAGE_STORAGE_TEXEL_BUFFER_BIT"
6716   Ветка VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT
6717     Возвращает "VK_BUFFER_USAGE_UNIFORM_BUFFER_BIT"
6718   Ветка VK_BUFFER_USAGE_STORAGE_BUFFER_BIT
6719     Возвращает "VK_BUFFER_USAGE_STORAGE_BUFFER_BIT"
6720   Ветка VK_BUFFER_USAGE_INDEX_BUFFER_BIT
6721     Возвращает "VK_BUFFER_USAGE_INDEX_BUFFER_BIT"
6722   Ветка VK_BUFFER_USAGE_VERTEX_BUFFER_BIT
6723     Возвращает "VK_BUFFER_USAGE_VERTEX_BUFFER_BIT"
6724   Ветка VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT
6725     Возвращает "VK_BUFFER_USAGE_INDIRECT_BUFFER_BIT"
6726   Ветка VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT
6727     Возвращает "VK_BUFFER_USAGE_SHADER_DEVICE_ADDRESS_BIT"
6728   Ветка VK_BUFFER_USAGE_VIDEO_DECODE_SRC_BIT_KHR
6729     Возвращает "VK_BUFFER_USAGE_VIDEO_DECODE_SRC_BIT_KHR"
6730   Ветка VK_BUFFER_USAGE_VIDEO_DECODE_DST_BIT_KHR
6731     Возвращает "VK_BUFFER_USAGE_VIDEO_DECODE_DST_BIT_KHR"
6732   Ветка VK_BUFFER_USAGE_TRANSFORM_FEEDBACK_BUFFER_BIT_EXT
6733     Возвращает "VK_BUFFER_USAGE_TRANSFORM_FEEDBACK_BUFFER_BIT_EXT"
6734   Ветка VK_BUFFER_USAGE_TRANSFORM_FEEDBACK_COUNTER_BUFFER_BIT_EXT
6735     Возвращает "VK_BUFFER_USAGE_TRANSFORM_FEEDBACK_COUNTER_BUFFER_BIT_EXT"
6736   Ветка VK_BUFFER_USAGE_CONDITIONAL_RENDERING_BIT_EXT
6737     Возвращает "VK_BUFFER_USAGE_CONDITIONAL_RENDERING_BIT_EXT"
6738   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
6739     Ветка VK_BUFFER_USAGE_EXECUTION_GRAPH_SCRATCH_BIT_AMDX
6740       Возвращает "VK_BUFFER_USAGE_EXECUTION_GRAPH_SCRATCH_BIT_AMDX"
6742   Ветка VK_BUFFER_USAGE_DESCRIPTOR_HEAP_BIT_EXT
6743     Возвращает "VK_BUFFER_USAGE_DESCRIPTOR_HEAP_BIT_EXT"
6744   Ветка VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR
6745     Возвращает "VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR"
6746   Ветка VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR
6747     Возвращает "VK_BUFFER_USAGE_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR"
6748   Ветка VK_BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR
6749     Возвращает "VK_BUFFER_USAGE_SHADER_BINDING_TABLE_BIT_KHR"
6750   Ветка VK_BUFFER_USAGE_VIDEO_ENCODE_DST_BIT_KHR
6751     Возвращает "VK_BUFFER_USAGE_VIDEO_ENCODE_DST_BIT_KHR"
6752   Ветка VK_BUFFER_USAGE_VIDEO_ENCODE_SRC_BIT_KHR
6753     Возвращает "VK_BUFFER_USAGE_VIDEO_ENCODE_SRC_BIT_KHR"
6754   Ветка VK_BUFFER_USAGE_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT
6755     Возвращает "VK_BUFFER_USAGE_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT"
6756   Ветка VK_BUFFER_USAGE_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT
6757     Возвращает "VK_BUFFER_USAGE_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT"
6758   Ветка VK_BUFFER_USAGE_PUSH_DESCRIPTORS_DESCRIPTOR_BUFFER_BIT_EXT
6759     Возвращает "VK_BUFFER_USAGE_PUSH_DESCRIPTORS_DESCRIPTOR_BUFFER_BIT_EXT"
6760   Ветка VK_BUFFER_USAGE_MICROMAP_BUILD_INPUT_READ_ONLY_BIT_EXT
6761     Возвращает "VK_BUFFER_USAGE_MICROMAP_BUILD_INPUT_READ_ONLY_BIT_EXT"
6762   Ветка VK_BUFFER_USAGE_MICROMAP_STORAGE_BIT_EXT
6763     Возвращает "VK_BUFFER_USAGE_MICROMAP_STORAGE_BIT_EXT"
6764   Ветка VK_BUFFER_USAGE_TILE_MEMORY_BIT_QCOM
6765     Возвращает "VK_BUFFER_USAGE_TILE_MEMORY_BIT_QCOM"
6766   Ветка default
6767     Возвращает "Unhandled VkBufferUsageFlagBits"
```

<a id="sym-1943021"></a>

## string_VkBufferUsageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6772 · function

```
std::string string_VkBufferUsageFlags(VkBufferUsageFlags input_value)
```

AST · строки 6772–6785

```
6773 Объявляет — std::string ret;
6774 Объявляет — int index = 0;
6775 Цикл с условием — while(input_value)
6776   Если (input_value & 1)
6777     Если ( !ret.empty())
6777       Вызывает ret.append("|")
6778     Вызывает ret.append(string_VkBufferUsageFlagBits(static_cast<VkBufferUsageFlagBits>(1U << index)))
6780   Операция — ++index
6781   Обновляет input_value операцией >>= с 1
6783 Если (ret.empty())
6783   Вызывает ret.append("VkBufferUsageFlags(0)")
6784 Возвращает ret
```

<a id="sym-1943022"></a>

## string_VkImageViewCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6787 · function

```
const char * string_VkImageViewCreateFlagBits(VkImageViewCreateFlagBits input_value)
```

AST · строки 6787–6798

```
6788 Выбор ветви — switch (input_value)
6789   Ветка VK_IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DYNAMIC_BIT_EXT
6790     Возвращает "VK_IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DYNAMIC_BIT_EXT"
6791   Ветка VK_IMAGE_VIEW_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT
6792     Возвращает "VK_IMAGE_VIEW_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT"
6793   Ветка VK_IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DEFERRED_BIT_EXT
6794     Возвращает "VK_IMAGE_VIEW_CREATE_FRAGMENT_DENSITY_MAP_DEFERRED_BIT_EXT"
6795   Ветка default
6796     Возвращает "Unhandled VkImageViewCreateFlagBits"
```

<a id="sym-1943023"></a>

## string_VkImageViewCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6801 · function

```
std::string string_VkImageViewCreateFlags(VkImageViewCreateFlags input_value)
```

AST · строки 6801–6814

```
6802 Объявляет — std::string ret;
6803 Объявляет — int index = 0;
6804 Цикл с условием — while(input_value)
6805   Если (input_value & 1)
6806     Если ( !ret.empty())
6806       Вызывает ret.append("|")
6807     Вызывает ret.append(string_VkImageViewCreateFlagBits(static_cast<VkImageViewCreateFlagBits>(1U << index)))
6809   Операция — ++index
6810   Обновляет input_value операцией >>= с 1
6812 Если (ret.empty())
6812   Вызывает ret.append("VkImageViewCreateFlags(0)")
6813 Возвращает ret
```

<a id="sym-1943024"></a>

## string_VkDependencyFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6816 · function

```
const char * string_VkDependencyFlagBits(VkDependencyFlagBits input_value)
```

AST · строки 6816–6833

```
6817 Выбор ветви — switch (input_value)
6818   Ветка VK_DEPENDENCY_BY_REGION_BIT
6819     Возвращает "VK_DEPENDENCY_BY_REGION_BIT"
6820   Ветка VK_DEPENDENCY_DEVICE_GROUP_BIT
6821     Возвращает "VK_DEPENDENCY_DEVICE_GROUP_BIT"
6822   Ветка VK_DEPENDENCY_VIEW_LOCAL_BIT
6823     Возвращает "VK_DEPENDENCY_VIEW_LOCAL_BIT"
6824   Ветка VK_DEPENDENCY_FEEDBACK_LOOP_BIT_EXT
6825     Возвращает "VK_DEPENDENCY_FEEDBACK_LOOP_BIT_EXT"
6826   Ветка VK_DEPENDENCY_QUEUE_FAMILY_OWNERSHIP_TRANSFER_USE_ALL_STAGES_BIT_KHR
6827     Возвращает "VK_DEPENDENCY_QUEUE_FAMILY_OWNERSHIP_TRANSFER_USE_ALL_STAGES_BIT_KHR"
6828   Ветка VK_DEPENDENCY_ASYMMETRIC_EVENT_BIT_KHR
6829     Возвращает "VK_DEPENDENCY_ASYMMETRIC_EVENT_BIT_KHR"
6830   Ветка default
6831     Возвращает "Unhandled VkDependencyFlagBits"
```

<a id="sym-1943025"></a>

## string_VkDependencyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6836 · function

```
std::string string_VkDependencyFlags(VkDependencyFlags input_value)
```

AST · строки 6836–6849

```
6837 Объявляет — std::string ret;
6838 Объявляет — int index = 0;
6839 Цикл с условием — while(input_value)
6840   Если (input_value & 1)
6841     Если ( !ret.empty())
6841       Вызывает ret.append("|")
6842     Вызывает ret.append(string_VkDependencyFlagBits(static_cast<VkDependencyFlagBits>(1U << index)))
6844   Операция — ++index
6845   Обновляет input_value операцией >>= с 1
6847 Если (ret.empty())
6847   Вызывает ret.append("VkDependencyFlags(0)")
6848 Возвращает ret
```

<a id="sym-1943026"></a>

## string_VkCommandPoolCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6851 · function

```
const char * string_VkCommandPoolCreateFlagBits(VkCommandPoolCreateFlagBits input_value)
```

AST · строки 6851–6862

```
6852 Выбор ветви — switch (input_value)
6853   Ветка VK_COMMAND_POOL_CREATE_TRANSIENT_BIT
6854     Возвращает "VK_COMMAND_POOL_CREATE_TRANSIENT_BIT"
6855   Ветка VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT
6856     Возвращает "VK_COMMAND_POOL_CREATE_RESET_COMMAND_BUFFER_BIT"
6857   Ветка VK_COMMAND_POOL_CREATE_PROTECTED_BIT
6858     Возвращает "VK_COMMAND_POOL_CREATE_PROTECTED_BIT"
6859   Ветка default
6860     Возвращает "Unhandled VkCommandPoolCreateFlagBits"
```

<a id="sym-1943027"></a>

## string_VkCommandPoolCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6865 · function

```
std::string string_VkCommandPoolCreateFlags(VkCommandPoolCreateFlags input_value)
```

AST · строки 6865–6878

```
6866 Объявляет — std::string ret;
6867 Объявляет — int index = 0;
6868 Цикл с условием — while(input_value)
6869   Если (input_value & 1)
6870     Если ( !ret.empty())
6870       Вызывает ret.append("|")
6871     Вызывает ret.append(string_VkCommandPoolCreateFlagBits(static_cast<VkCommandPoolCreateFlagBits>(1U << index)))
6873   Операция — ++index
6874   Обновляет input_value операцией >>= с 1
6876 Если (ret.empty())
6876   Вызывает ret.append("VkCommandPoolCreateFlags(0)")
6877 Возвращает ret
```

<a id="sym-1943028"></a>

## string_VkCommandPoolResetFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6880 · function

```
const char * string_VkCommandPoolResetFlagBits(VkCommandPoolResetFlagBits input_value)
```

AST · строки 6880–6887

```
6881 Выбор ветви — switch (input_value)
6882   Ветка VK_COMMAND_POOL_RESET_RELEASE_RESOURCES_BIT
6883     Возвращает "VK_COMMAND_POOL_RESET_RELEASE_RESOURCES_BIT"
6884   Ветка default
6885     Возвращает "Unhandled VkCommandPoolResetFlagBits"
```

<a id="sym-1943029"></a>

## string_VkCommandPoolResetFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6890 · function

```
std::string string_VkCommandPoolResetFlags(VkCommandPoolResetFlags input_value)
```

AST · строки 6890–6903

```
6891 Объявляет — std::string ret;
6892 Объявляет — int index = 0;
6893 Цикл с условием — while(input_value)
6894   Если (input_value & 1)
6895     Если ( !ret.empty())
6895       Вызывает ret.append("|")
6896     Вызывает ret.append(string_VkCommandPoolResetFlagBits(static_cast<VkCommandPoolResetFlagBits>(1U << index)))
6898   Операция — ++index
6899   Обновляет input_value операцией >>= с 1
6901 Если (ret.empty())
6901   Вызывает ret.append("VkCommandPoolResetFlags(0)")
6902 Возвращает ret
```

<a id="sym-1943030"></a>

## string_VkCommandBufferUsageFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6905 · function

```
const char * string_VkCommandBufferUsageFlagBits(VkCommandBufferUsageFlagBits input_value)
```

AST · строки 6905–6916

```
6906 Выбор ветви — switch (input_value)
6907   Ветка VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT
6908     Возвращает "VK_COMMAND_BUFFER_USAGE_ONE_TIME_SUBMIT_BIT"
6909   Ветка VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT
6910     Возвращает "VK_COMMAND_BUFFER_USAGE_RENDER_PASS_CONTINUE_BIT"
6911   Ветка VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT
6912     Возвращает "VK_COMMAND_BUFFER_USAGE_SIMULTANEOUS_USE_BIT"
6913   Ветка default
6914     Возвращает "Unhandled VkCommandBufferUsageFlagBits"
```

<a id="sym-1943031"></a>

## string_VkCommandBufferUsageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6919 · function

```
std::string string_VkCommandBufferUsageFlags(VkCommandBufferUsageFlags input_value)
```

AST · строки 6919–6932

```
6920 Объявляет — std::string ret;
6921 Объявляет — int index = 0;
6922 Цикл с условием — while(input_value)
6923   Если (input_value & 1)
6924     Если ( !ret.empty())
6924       Вызывает ret.append("|")
6925     Вызывает ret.append(string_VkCommandBufferUsageFlagBits(static_cast<VkCommandBufferUsageFlagBits>(1U << index)))
6927   Операция — ++index
6928   Обновляет input_value операцией >>= с 1
6930 Если (ret.empty())
6930   Вызывает ret.append("VkCommandBufferUsageFlags(0)")
6931 Возвращает ret
```

<a id="sym-1943032"></a>

## string_VkQueryControlFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6934 · function

```
const char * string_VkQueryControlFlagBits(VkQueryControlFlagBits input_value)
```

AST · строки 6934–6941

```
6935 Выбор ветви — switch (input_value)
6936   Ветка VK_QUERY_CONTROL_PRECISE_BIT
6937     Возвращает "VK_QUERY_CONTROL_PRECISE_BIT"
6938   Ветка default
6939     Возвращает "Unhandled VkQueryControlFlagBits"
```

<a id="sym-1943033"></a>

## string_VkQueryControlFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6944 · function

```
std::string string_VkQueryControlFlags(VkQueryControlFlags input_value)
```

AST · строки 6944–6957

```
6945 Объявляет — std::string ret;
6946 Объявляет — int index = 0;
6947 Цикл с условием — while(input_value)
6948   Если (input_value & 1)
6949     Если ( !ret.empty())
6949       Вызывает ret.append("|")
6950     Вызывает ret.append(string_VkQueryControlFlagBits(static_cast<VkQueryControlFlagBits>(1U << index)))
6952   Операция — ++index
6953   Обновляет input_value операцией >>= с 1
6955 Если (ret.empty())
6955   Вызывает ret.append("VkQueryControlFlags(0)")
6956 Возвращает ret
```

<a id="sym-1943034"></a>

## string_VkCommandBufferResetFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6959 · function

```
const char * string_VkCommandBufferResetFlagBits(VkCommandBufferResetFlagBits input_value)
```

AST · строки 6959–6966

```
6960 Выбор ветви — switch (input_value)
6961   Ветка VK_COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT
6962     Возвращает "VK_COMMAND_BUFFER_RESET_RELEASE_RESOURCES_BIT"
6963   Ветка default
6964     Возвращает "Unhandled VkCommandBufferResetFlagBits"
```

<a id="sym-1943035"></a>

## string_VkCommandBufferResetFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6969 · function

```
std::string string_VkCommandBufferResetFlags(VkCommandBufferResetFlags input_value)
```

AST · строки 6969–6982

```
6970 Объявляет — std::string ret;
6971 Объявляет — int index = 0;
6972 Цикл с условием — while(input_value)
6973   Если (input_value & 1)
6974     Если ( !ret.empty())
6974       Вызывает ret.append("|")
6975     Вызывает ret.append(string_VkCommandBufferResetFlagBits(static_cast<VkCommandBufferResetFlagBits>(1U << index)))
6977   Операция — ++index
6978   Обновляет input_value операцией >>= с 1
6980 Если (ret.empty())
6980   Вызывает ret.append("VkCommandBufferResetFlags(0)")
6981 Возвращает ret
```

<a id="sym-1943036"></a>

## string_VkEventCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6984 · function

```
const char * string_VkEventCreateFlagBits(VkEventCreateFlagBits input_value)
```

AST · строки 6984–6991

```
6985 Выбор ветви — switch (input_value)
6986   Ветка VK_EVENT_CREATE_DEVICE_ONLY_BIT
6987     Возвращает "VK_EVENT_CREATE_DEVICE_ONLY_BIT"
6988   Ветка default
6989     Возвращает "Unhandled VkEventCreateFlagBits"
```

<a id="sym-1943037"></a>

## string_VkEventCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 6994 · function

```
std::string string_VkEventCreateFlags(VkEventCreateFlags input_value)
```

AST · строки 6994–7007

```
6995 Объявляет — std::string ret;
6996 Объявляет — int index = 0;
6997 Цикл с условием — while(input_value)
6998   Если (input_value & 1)
6999     Если ( !ret.empty())
6999       Вызывает ret.append("|")
7000     Вызывает ret.append(string_VkEventCreateFlagBits(static_cast<VkEventCreateFlagBits>(1U << index)))
7002   Операция — ++index
7003   Обновляет input_value операцией >>= с 1
7005 Если (ret.empty())
7005   Вызывает ret.append("VkEventCreateFlags(0)")
7006 Возвращает ret
```

<a id="sym-1943038"></a>

## string_VkPipelineCacheCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7009 · function

```
const char * string_VkPipelineCacheCreateFlagBits(VkPipelineCacheCreateFlagBits input_value)
```

AST · строки 7009–7018

```
7010 Выбор ветви — switch (input_value)
7011   Ветка VK_PIPELINE_CACHE_CREATE_EXTERNALLY_SYNCHRONIZED_BIT
7012     Возвращает "VK_PIPELINE_CACHE_CREATE_EXTERNALLY_SYNCHRONIZED_BIT"
7013   Ветка VK_PIPELINE_CACHE_CREATE_INTERNALLY_SYNCHRONIZED_MERGE_BIT_KHR
7014     Возвращает "VK_PIPELINE_CACHE_CREATE_INTERNALLY_SYNCHRONIZED_MERGE_BIT_KHR"
7015   Ветка default
7016     Возвращает "Unhandled VkPipelineCacheCreateFlagBits"
```

<a id="sym-1943039"></a>

## string_VkPipelineCacheCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7021 · function

```
std::string string_VkPipelineCacheCreateFlags(VkPipelineCacheCreateFlags input_value)
```

AST · строки 7021–7034

```
7022 Объявляет — std::string ret;
7023 Объявляет — int index = 0;
7024 Цикл с условием — while(input_value)
7025   Если (input_value & 1)
7026     Если ( !ret.empty())
7026       Вызывает ret.append("|")
7027     Вызывает ret.append(string_VkPipelineCacheCreateFlagBits(static_cast<VkPipelineCacheCreateFlagBits>(1U << index)))
7029   Операция — ++index
7030   Обновляет input_value операцией >>= с 1
7032 Если (ret.empty())
7032   Вызывает ret.append("VkPipelineCacheCreateFlags(0)")
7033 Возвращает ret
```

<a id="sym-1943040"></a>

## string_VkPipelineCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7036 · function

```
const char * string_VkPipelineCreateFlagBits(VkPipelineCreateFlagBits input_value)
```

AST · строки 7036–7105

```
7037 Выбор ветви — switch (input_value)
7038   Ветка VK_PIPELINE_CREATE_DISABLE_OPTIMIZATION_BIT
7039     Возвращает "VK_PIPELINE_CREATE_DISABLE_OPTIMIZATION_BIT"
7040   Ветка VK_PIPELINE_CREATE_ALLOW_DERIVATIVES_BIT
7041     Возвращает "VK_PIPELINE_CREATE_ALLOW_DERIVATIVES_BIT"
7042   Ветка VK_PIPELINE_CREATE_DERIVATIVE_BIT
7043     Возвращает "VK_PIPELINE_CREATE_DERIVATIVE_BIT"
7044   Ветка VK_PIPELINE_CREATE_DISPATCH_BASE_BIT
7045     Возвращает "VK_PIPELINE_CREATE_DISPATCH_BASE_BIT"
7046   Ветка VK_PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT
7047     Возвращает "VK_PIPELINE_CREATE_VIEW_INDEX_FROM_DEVICE_INDEX_BIT"
7048   Ветка VK_PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT
7049     Возвращает "VK_PIPELINE_CREATE_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT"
7050   Ветка VK_PIPELINE_CREATE_EARLY_RETURN_ON_FAILURE_BIT
7051     Возвращает "VK_PIPELINE_CREATE_EARLY_RETURN_ON_FAILURE_BIT"
7052   Ветка VK_PIPELINE_CREATE_NO_PROTECTED_ACCESS_BIT
7053     Возвращает "VK_PIPELINE_CREATE_NO_PROTECTED_ACCESS_BIT"
7054   Ветка VK_PIPELINE_CREATE_PROTECTED_ACCESS_ONLY_BIT
7055     Возвращает "VK_PIPELINE_CREATE_PROTECTED_ACCESS_ONLY_BIT"
7056   Ветка VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_ANY_HIT_SHADERS_BIT_KHR
7057     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_ANY_HIT_SHADERS_BIT_KHR"
7058   Ветка VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_CLOSEST_HIT_SHADERS_BIT_KHR
7059     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_CLOSEST_HIT_SHADERS_BIT_KHR"
7060   Ветка VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_MISS_SHADERS_BIT_KHR
7061     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_MISS_SHADERS_BIT_KHR"
7062   Ветка VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_INTERSECTION_SHADERS_BIT_KHR
7063     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_NO_NULL_INTERSECTION_SHADERS_BIT_KHR"
7064   Ветка VK_PIPELINE_CREATE_RAY_TRACING_SKIP_TRIANGLES_BIT_KHR
7065     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_SKIP_TRIANGLES_BIT_KHR"
7066   Ветка VK_PIPELINE_CREATE_RAY_TRACING_SKIP_AABBS_BIT_KHR
7067     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_SKIP_AABBS_BIT_KHR"
7068   Ветка VK_PIPELINE_CREATE_RAY_TRACING_SHADER_GROUP_HANDLE_CAPTURE_REPLAY_BIT_KHR
7069     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_SHADER_GROUP_HANDLE_CAPTURE_REPLAY_BIT_KHR"
7070   Ветка VK_PIPELINE_CREATE_DEFER_COMPILE_BIT_NV
7071     Возвращает "VK_PIPELINE_CREATE_DEFER_COMPILE_BIT_NV"
7072   Ветка VK_PIPELINE_CREATE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT
7073     Возвращает "VK_PIPELINE_CREATE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT"
7074   Ветка VK_PIPELINE_CREATE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR
7075     Возвращает "VK_PIPELINE_CREATE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
7076   Ветка VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR
7077     Возвращает "VK_PIPELINE_CREATE_CAPTURE_STATISTICS_BIT_KHR"
7078   Ветка VK_PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR
7079     Возвращает "VK_PIPELINE_CREATE_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR"
7080   Ветка VK_PIPELINE_CREATE_INDIRECT_BINDABLE_BIT_NV
7081     Возвращает "VK_PIPELINE_CREATE_INDIRECT_BINDABLE_BIT_NV"
7082   Ветка VK_PIPELINE_CREATE_LIBRARY_BIT_KHR
7083     Возвращает "VK_PIPELINE_CREATE_LIBRARY_BIT_KHR"
7084   Ветка VK_PIPELINE_CREATE_DESCRIPTOR_BUFFER_BIT_EXT
7085     Возвращает "VK_PIPELINE_CREATE_DESCRIPTOR_BUFFER_BIT_EXT"
7086   Ветка VK_PIPELINE_CREATE_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT
7087     Возвращает "VK_PIPELINE_CREATE_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT"
7088   Ветка VK_PIPELINE_CREATE_LINK_TIME_OPTIMIZATION_BIT_EXT
7089     Возвращает "VK_PIPELINE_CREATE_LINK_TIME_OPTIMIZATION_BIT_EXT"
7090   Ветка VK_PIPELINE_CREATE_RAY_TRACING_ALLOW_MOTION_BIT_NV
7091     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_ALLOW_MOTION_BIT_NV"
7092   Ветка VK_PIPELINE_CREATE_COLOR_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT
7093     Возвращает "VK_PIPELINE_CREATE_COLOR_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT"
7094   Ветка VK_PIPELINE_CREATE_DEPTH_STENCIL_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT
7095     Возвращает "VK_PIPELINE_CREATE_DEPTH_STENCIL_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT"
7096   Ветка VK_PIPELINE_CREATE_RAY_TRACING_OPACITY_MICROMAP_BIT_EXT
7097     Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_OPACITY_MICROMAP_BIT_EXT"
7098   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
7099     Ветка VK_PIPELINE_CREATE_RAY_TRACING_DISPLACEMENT_MICROMAP_BIT_NV
7100       Возвращает "VK_PIPELINE_CREATE_RAY_TRACING_DISPLACEMENT_MICROMAP_BIT_NV"
7102   Ветка default
7103     Возвращает "Unhandled VkPipelineCreateFlagBits"
```

<a id="sym-1943041"></a>

## string_VkPipelineCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7108 · function

```
std::string string_VkPipelineCreateFlags(VkPipelineCreateFlags input_value)
```

AST · строки 7108–7121

```
7109 Объявляет — std::string ret;
7110 Объявляет — int index = 0;
7111 Цикл с условием — while(input_value)
7112   Если (input_value & 1)
7113     Если ( !ret.empty())
7113       Вызывает ret.append("|")
7114     Вызывает ret.append(string_VkPipelineCreateFlagBits(static_cast<VkPipelineCreateFlagBits>(1U << index)))
7116   Операция — ++index
7117   Обновляет input_value операцией >>= с 1
7119 Если (ret.empty())
7119   Вызывает ret.append("VkPipelineCreateFlags(0)")
7120 Возвращает ret
```

<a id="sym-1943042"></a>

## string_VkPipelineShaderStageCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7123 · function

```
const char * string_VkPipelineShaderStageCreateFlagBits(VkPipelineShaderStageCreateFlagBits input_value)
```

AST · строки 7123–7132

```
7124 Выбор ветви — switch (input_value)
7125   Ветка VK_PIPELINE_SHADER_STAGE_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT
7126     Возвращает "VK_PIPELINE_SHADER_STAGE_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT"
7127   Ветка VK_PIPELINE_SHADER_STAGE_CREATE_REQUIRE_FULL_SUBGROUPS_BIT
7128     Возвращает "VK_PIPELINE_SHADER_STAGE_CREATE_REQUIRE_FULL_SUBGROUPS_BIT"
7129   Ветка default
7130     Возвращает "Unhandled VkPipelineShaderStageCreateFlagBits"
```

<a id="sym-1943043"></a>

## string_VkPipelineShaderStageCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7135 · function

```
std::string string_VkPipelineShaderStageCreateFlags(VkPipelineShaderStageCreateFlags input_value)
```

AST · строки 7135–7148

```
7136 Объявляет — std::string ret;
7137 Объявляет — int index = 0;
7138 Цикл с условием — while(input_value)
7139   Если (input_value & 1)
7140     Если ( !ret.empty())
7140       Вызывает ret.append("|")
7141     Вызывает ret.append(string_VkPipelineShaderStageCreateFlagBits(static_cast<VkPipelineShaderStageCreateFlagBits>(1U << index)))
7143   Операция — ++index
7144   Обновляет input_value операцией >>= с 1
7146 Если (ret.empty())
7146   Вызывает ret.append("VkPipelineShaderStageCreateFlags(0)")
7147 Возвращает ret
```

<a id="sym-1943044"></a>

## string_VkShaderStageFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7150 · function

```
const char * string_VkShaderStageFlagBits(VkShaderStageFlagBits input_value)
```

AST · строки 7150–7187

```
7151 Выбор ветви — switch (input_value)
7152   Ветка VK_SHADER_STAGE_VERTEX_BIT
7153     Возвращает "VK_SHADER_STAGE_VERTEX_BIT"
7154   Ветка VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT
7155     Возвращает "VK_SHADER_STAGE_TESSELLATION_CONTROL_BIT"
7156   Ветка VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT
7157     Возвращает "VK_SHADER_STAGE_TESSELLATION_EVALUATION_BIT"
7158   Ветка VK_SHADER_STAGE_GEOMETRY_BIT
7159     Возвращает "VK_SHADER_STAGE_GEOMETRY_BIT"
7160   Ветка VK_SHADER_STAGE_FRAGMENT_BIT
7161     Возвращает "VK_SHADER_STAGE_FRAGMENT_BIT"
7162   Ветка VK_SHADER_STAGE_COMPUTE_BIT
7163     Возвращает "VK_SHADER_STAGE_COMPUTE_BIT"
7164   Ветка VK_SHADER_STAGE_RAYGEN_BIT_KHR
7165     Возвращает "VK_SHADER_STAGE_RAYGEN_BIT_KHR"
7166   Ветка VK_SHADER_STAGE_ANY_HIT_BIT_KHR
7167     Возвращает "VK_SHADER_STAGE_ANY_HIT_BIT_KHR"
7168   Ветка VK_SHADER_STAGE_CLOSEST_HIT_BIT_KHR
7169     Возвращает "VK_SHADER_STAGE_CLOSEST_HIT_BIT_KHR"
7170   Ветка VK_SHADER_STAGE_MISS_BIT_KHR
7171     Возвращает "VK_SHADER_STAGE_MISS_BIT_KHR"
7172   Ветка VK_SHADER_STAGE_INTERSECTION_BIT_KHR
7173     Возвращает "VK_SHADER_STAGE_INTERSECTION_BIT_KHR"
7174   Ветка VK_SHADER_STAGE_CALLABLE_BIT_KHR
7175     Возвращает "VK_SHADER_STAGE_CALLABLE_BIT_KHR"
7176   Ветка VK_SHADER_STAGE_TASK_BIT_EXT
7177     Возвращает "VK_SHADER_STAGE_TASK_BIT_EXT"
7178   Ветка VK_SHADER_STAGE_MESH_BIT_EXT
7179     Возвращает "VK_SHADER_STAGE_MESH_BIT_EXT"
7180   Ветка VK_SHADER_STAGE_SUBPASS_SHADING_BIT_HUAWEI
7181     Возвращает "VK_SHADER_STAGE_SUBPASS_SHADING_BIT_HUAWEI"
7182   Ветка VK_SHADER_STAGE_CLUSTER_CULLING_BIT_HUAWEI
7183     Возвращает "VK_SHADER_STAGE_CLUSTER_CULLING_BIT_HUAWEI"
7184   Ветка default
7185     Возвращает "Unhandled VkShaderStageFlagBits"
```

<a id="sym-1943045"></a>

## string_VkShaderStageFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7190 · function

```
std::string string_VkShaderStageFlags(VkShaderStageFlags input_value)
```

AST · строки 7190–7205

```
7191 Если (input_value == VK_SHADER_STAGE_ALL_GRAPHICS)
7191   Возвращает "VK_SHADER_STAGE_ALL_GRAPHICS"
7192 Если (input_value == VK_SHADER_STAGE_ALL)
7192   Возвращает "VK_SHADER_STAGE_ALL"
7193 Объявляет — std::string ret;
7194 Объявляет — int index = 0;
7195 Цикл с условием — while(input_value)
7196   Если (input_value & 1)
7197     Если ( !ret.empty())
7197       Вызывает ret.append("|")
7198     Вызывает ret.append(string_VkShaderStageFlagBits(static_cast<VkShaderStageFlagBits>(1U << index)))
7200   Операция — ++index
7201   Обновляет input_value операцией >>= с 1
7203 Если (ret.empty())
7203   Вызывает ret.append("VkShaderStageFlags(0)")
7204 Возвращает ret
```

<a id="sym-1943046"></a>

## string_VkPipelineLayoutCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7207 · function

```
const char * string_VkPipelineLayoutCreateFlagBits(VkPipelineLayoutCreateFlagBits input_value)
```

AST · строки 7207–7214

```
7208 Выбор ветви — switch (input_value)
7209   Ветка VK_PIPELINE_LAYOUT_CREATE_INDEPENDENT_SETS_BIT_EXT
7210     Возвращает "VK_PIPELINE_LAYOUT_CREATE_INDEPENDENT_SETS_BIT_EXT"
7211   Ветка default
7212     Возвращает "Unhandled VkPipelineLayoutCreateFlagBits"
```

<a id="sym-1943047"></a>

## string_VkPipelineLayoutCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7217 · function

```
std::string string_VkPipelineLayoutCreateFlags(VkPipelineLayoutCreateFlags input_value)
```

AST · строки 7217–7230

```
7218 Объявляет — std::string ret;
7219 Объявляет — int index = 0;
7220 Цикл с условием — while(input_value)
7221   Если (input_value & 1)
7222     Если ( !ret.empty())
7222       Вызывает ret.append("|")
7223     Вызывает ret.append(string_VkPipelineLayoutCreateFlagBits(static_cast<VkPipelineLayoutCreateFlagBits>(1U << index)))
7225   Операция — ++index
7226   Обновляет input_value операцией >>= с 1
7228 Если (ret.empty())
7228   Вызывает ret.append("VkPipelineLayoutCreateFlags(0)")
7229 Возвращает ret
```

<a id="sym-1943048"></a>

## string_VkSamplerCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7232 · function

```
const char * string_VkSamplerCreateFlagBits(VkSamplerCreateFlagBits input_value)
```

AST · строки 7232–7247

```
7233 Выбор ветви — switch (input_value)
7234   Ветка VK_SAMPLER_CREATE_SUBSAMPLED_BIT_EXT
7235     Возвращает "VK_SAMPLER_CREATE_SUBSAMPLED_BIT_EXT"
7236   Ветка VK_SAMPLER_CREATE_SUBSAMPLED_COARSE_RECONSTRUCTION_BIT_EXT
7237     Возвращает "VK_SAMPLER_CREATE_SUBSAMPLED_COARSE_RECONSTRUCTION_BIT_EXT"
7238   Ветка VK_SAMPLER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT
7239     Возвращает "VK_SAMPLER_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT"
7240   Ветка VK_SAMPLER_CREATE_NON_SEAMLESS_CUBE_MAP_BIT_EXT
7241     Возвращает "VK_SAMPLER_CREATE_NON_SEAMLESS_CUBE_MAP_BIT_EXT"
7242   Ветка VK_SAMPLER_CREATE_IMAGE_PROCESSING_BIT_QCOM
7243     Возвращает "VK_SAMPLER_CREATE_IMAGE_PROCESSING_BIT_QCOM"
7244   Ветка default
7245     Возвращает "Unhandled VkSamplerCreateFlagBits"
```

<a id="sym-1943049"></a>

## string_VkSamplerCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7250 · function

```
std::string string_VkSamplerCreateFlags(VkSamplerCreateFlags input_value)
```

AST · строки 7250–7263

```
7251 Объявляет — std::string ret;
7252 Объявляет — int index = 0;
7253 Цикл с условием — while(input_value)
7254   Если (input_value & 1)
7255     Если ( !ret.empty())
7255       Вызывает ret.append("|")
7256     Вызывает ret.append(string_VkSamplerCreateFlagBits(static_cast<VkSamplerCreateFlagBits>(1U << index)))
7258   Операция — ++index
7259   Обновляет input_value операцией >>= с 1
7261 Если (ret.empty())
7261   Вызывает ret.append("VkSamplerCreateFlags(0)")
7262 Возвращает ret
```

<a id="sym-1943050"></a>

## string_VkDescriptorPoolCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7265 · function

```
const char * string_VkDescriptorPoolCreateFlagBits(VkDescriptorPoolCreateFlagBits input_value)
```

AST · строки 7265–7280

```
7266 Выбор ветви — switch (input_value)
7267   Ветка VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT
7268     Возвращает "VK_DESCRIPTOR_POOL_CREATE_FREE_DESCRIPTOR_SET_BIT"
7269   Ветка VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT
7270     Возвращает "VK_DESCRIPTOR_POOL_CREATE_UPDATE_AFTER_BIND_BIT"
7271   Ветка VK_DESCRIPTOR_POOL_CREATE_HOST_ONLY_BIT_EXT
7272     Возвращает "VK_DESCRIPTOR_POOL_CREATE_HOST_ONLY_BIT_EXT"
7273   Ветка VK_DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_SETS_BIT_NV
7274     Возвращает "VK_DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_SETS_BIT_NV"
7275   Ветка VK_DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_POOLS_BIT_NV
7276     Возвращает "VK_DESCRIPTOR_POOL_CREATE_ALLOW_OVERALLOCATION_POOLS_BIT_NV"
7277   Ветка default
7278     Возвращает "Unhandled VkDescriptorPoolCreateFlagBits"
```

<a id="sym-1943051"></a>

## string_VkDescriptorPoolCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7283 · function

```
std::string string_VkDescriptorPoolCreateFlags(VkDescriptorPoolCreateFlags input_value)
```

AST · строки 7283–7296

```
7284 Объявляет — std::string ret;
7285 Объявляет — int index = 0;
7286 Цикл с условием — while(input_value)
7287   Если (input_value & 1)
7288     Если ( !ret.empty())
7288       Вызывает ret.append("|")
7289     Вызывает ret.append(string_VkDescriptorPoolCreateFlagBits(static_cast<VkDescriptorPoolCreateFlagBits>(1U << index)))
7291   Операция — ++index
7292   Обновляет input_value операцией >>= с 1
7294 Если (ret.empty())
7294   Вызывает ret.append("VkDescriptorPoolCreateFlags(0)")
7295 Возвращает ret
```

<a id="sym-1943052"></a>

## string_VkDescriptorSetLayoutCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7298 · function

```
const char * string_VkDescriptorSetLayoutCreateFlagBits(VkDescriptorSetLayoutCreateFlagBits input_value)
```

AST · строки 7298–7317

```
7299 Выбор ветви — switch (input_value)
7300   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT
7301     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_UPDATE_AFTER_BIND_POOL_BIT"
7302   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_PUSH_DESCRIPTOR_BIT
7303     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_PUSH_DESCRIPTOR_BIT"
7304   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT
7305     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_DESCRIPTOR_BUFFER_BIT_EXT"
7306   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_EMBEDDED_IMMUTABLE_SAMPLERS_BIT_EXT
7307     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_EMBEDDED_IMMUTABLE_SAMPLERS_BIT_EXT"
7308   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_INDIRECT_BINDABLE_BIT_NV
7309     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_INDIRECT_BINDABLE_BIT_NV"
7310   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_HOST_ONLY_POOL_BIT_EXT
7311     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_HOST_ONLY_POOL_BIT_EXT"
7312   Ветка VK_DESCRIPTOR_SET_LAYOUT_CREATE_PER_STAGE_BIT_NV
7313     Возвращает "VK_DESCRIPTOR_SET_LAYOUT_CREATE_PER_STAGE_BIT_NV"
7314   Ветка default
7315     Возвращает "Unhandled VkDescriptorSetLayoutCreateFlagBits"
```

<a id="sym-1943053"></a>

## string_VkDescriptorSetLayoutCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7320 · function

```
std::string string_VkDescriptorSetLayoutCreateFlags(VkDescriptorSetLayoutCreateFlags input_value)
```

AST · строки 7320–7333

```
7321 Объявляет — std::string ret;
7322 Объявляет — int index = 0;
7323 Цикл с условием — while(input_value)
7324   Если (input_value & 1)
7325     Если ( !ret.empty())
7325       Вызывает ret.append("|")
7326     Вызывает ret.append(string_VkDescriptorSetLayoutCreateFlagBits(static_cast<VkDescriptorSetLayoutCreateFlagBits>(1U << index)))
7328   Операция — ++index
7329   Обновляет input_value операцией >>= с 1
7331 Если (ret.empty())
7331   Вызывает ret.append("VkDescriptorSetLayoutCreateFlags(0)")
7332 Возвращает ret
```

<a id="sym-1943054"></a>

## string_VkColorComponentFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7335 · function

```
const char * string_VkColorComponentFlagBits(VkColorComponentFlagBits input_value)
```

AST · строки 7335–7348

```
7336 Выбор ветви — switch (input_value)
7337   Ветка VK_COLOR_COMPONENT_R_BIT
7338     Возвращает "VK_COLOR_COMPONENT_R_BIT"
7339   Ветка VK_COLOR_COMPONENT_G_BIT
7340     Возвращает "VK_COLOR_COMPONENT_G_BIT"
7341   Ветка VK_COLOR_COMPONENT_B_BIT
7342     Возвращает "VK_COLOR_COMPONENT_B_BIT"
7343   Ветка VK_COLOR_COMPONENT_A_BIT
7344     Возвращает "VK_COLOR_COMPONENT_A_BIT"
7345   Ветка default
7346     Возвращает "Unhandled VkColorComponentFlagBits"
```

<a id="sym-1943055"></a>

## string_VkColorComponentFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7351 · function

```
std::string string_VkColorComponentFlags(VkColorComponentFlags input_value)
```

AST · строки 7351–7364

```
7352 Объявляет — std::string ret;
7353 Объявляет — int index = 0;
7354 Цикл с условием — while(input_value)
7355   Если (input_value & 1)
7356     Если ( !ret.empty())
7356       Вызывает ret.append("|")
7357     Вызывает ret.append(string_VkColorComponentFlagBits(static_cast<VkColorComponentFlagBits>(1U << index)))
7359   Операция — ++index
7360   Обновляет input_value операцией >>= с 1
7362 Если (ret.empty())
7362   Вызывает ret.append("VkColorComponentFlags(0)")
7363 Возвращает ret
```

<a id="sym-1943056"></a>

## string_VkCullModeFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7366 · function

```
const char * string_VkCullModeFlagBits(VkCullModeFlagBits input_value)
```

AST · строки 7366–7377

```
7367 Выбор ветви — switch (input_value)
7368   Ветка VK_CULL_MODE_NONE
7369     Возвращает "VK_CULL_MODE_NONE"
7370   Ветка VK_CULL_MODE_FRONT_BIT
7371     Возвращает "VK_CULL_MODE_FRONT_BIT"
7372   Ветка VK_CULL_MODE_BACK_BIT
7373     Возвращает "VK_CULL_MODE_BACK_BIT"
7374   Ветка default
7375     Возвращает "Unhandled VkCullModeFlagBits"
```

<a id="sym-1943057"></a>

## string_VkCullModeFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7380 · function

```
std::string string_VkCullModeFlags(VkCullModeFlags input_value)
```

AST · строки 7380–7394

```
7381 Если (input_value == VK_CULL_MODE_FRONT_AND_BACK)
7381   Возвращает "VK_CULL_MODE_FRONT_AND_BACK"
7382 Объявляет — std::string ret;
7383 Объявляет — int index = 0;
7384 Цикл с условием — while(input_value)
7385   Если (input_value & 1)
7386     Если ( !ret.empty())
7386       Вызывает ret.append("|")
7387     Вызывает ret.append(string_VkCullModeFlagBits(static_cast<VkCullModeFlagBits>(1U << index)))
7389   Операция — ++index
7390   Обновляет input_value операцией >>= с 1
7392 Если (ret.empty())
7392   Вызывает ret.append("VkCullModeFlags(0)")
7393 Возвращает ret
```

<a id="sym-1943058"></a>

## string_VkPipelineDepthStencilStateCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7396 · function

```
const char * string_VkPipelineDepthStencilStateCreateFlagBits(VkPipelineDepthStencilStateCreateFlagBits input_value)
```

AST · строки 7396–7405

```
7397 Выбор ветви — switch (input_value)
7398   Ветка VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT
7399     Возвращает "VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT"
7400   Ветка VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT
7401     Возвращает "VK_PIPELINE_DEPTH_STENCIL_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT"
7402   Ветка default
7403     Возвращает "Unhandled VkPipelineDepthStencilStateCreateFlagBits"
```

<a id="sym-1943059"></a>

## string_VkPipelineDepthStencilStateCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7408 · function

```
std::string string_VkPipelineDepthStencilStateCreateFlags(VkPipelineDepthStencilStateCreateFlags input_value)
```

AST · строки 7408–7421

```
7409 Объявляет — std::string ret;
7410 Объявляет — int index = 0;
7411 Цикл с условием — while(input_value)
7412   Если (input_value & 1)
7413     Если ( !ret.empty())
7413       Вызывает ret.append("|")
7414     Вызывает ret.append(string_VkPipelineDepthStencilStateCreateFlagBits(static_cast<VkPipelineDepthStencilStateCreateFlagBits>(1U << index)))
7416   Операция — ++index
7417   Обновляет input_value операцией >>= с 1
7419 Если (ret.empty())
7419   Вызывает ret.append("VkPipelineDepthStencilStateCreateFlags(0)")
7420 Возвращает ret
```

<a id="sym-1943060"></a>

## string_VkPipelineColorBlendStateCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7423 · function

```
const char * string_VkPipelineColorBlendStateCreateFlagBits(VkPipelineColorBlendStateCreateFlagBits input_value)
```

AST · строки 7423–7430

```
7424 Выбор ветви — switch (input_value)
7425   Ветка VK_PIPELINE_COLOR_BLEND_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_BIT_EXT
7426     Возвращает "VK_PIPELINE_COLOR_BLEND_STATE_CREATE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_BIT_EXT"
7427   Ветка default
7428     Возвращает "Unhandled VkPipelineColorBlendStateCreateFlagBits"
```

<a id="sym-1943061"></a>

## string_VkPipelineColorBlendStateCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7433 · function

```
std::string string_VkPipelineColorBlendStateCreateFlags(VkPipelineColorBlendStateCreateFlags input_value)
```

AST · строки 7433–7446

```
7434 Объявляет — std::string ret;
7435 Объявляет — int index = 0;
7436 Цикл с условием — while(input_value)
7437   Если (input_value & 1)
7438     Если ( !ret.empty())
7438       Вызывает ret.append("|")
7439     Вызывает ret.append(string_VkPipelineColorBlendStateCreateFlagBits(static_cast<VkPipelineColorBlendStateCreateFlagBits>(1U << index)))
7441   Операция — ++index
7442   Обновляет input_value операцией >>= с 1
7444 Если (ret.empty())
7444   Вызывает ret.append("VkPipelineColorBlendStateCreateFlags(0)")
7445 Возвращает ret
```

<a id="sym-1943062"></a>

## string_VkAttachmentDescriptionFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7448 · function

```
const char * string_VkAttachmentDescriptionFlagBits(VkAttachmentDescriptionFlagBits input_value)
```

AST · строки 7448–7459

```
7449 Выбор ветви — switch (input_value)
7450   Ветка VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT
7451     Возвращает "VK_ATTACHMENT_DESCRIPTION_MAY_ALIAS_BIT"
7452   Ветка VK_ATTACHMENT_DESCRIPTION_RESOLVE_SKIP_TRANSFER_FUNCTION_BIT_KHR
7453     Возвращает "VK_ATTACHMENT_DESCRIPTION_RESOLVE_SKIP_TRANSFER_FUNCTION_BIT_KHR"
7454   Ветка VK_ATTACHMENT_DESCRIPTION_RESOLVE_ENABLE_TRANSFER_FUNCTION_BIT_KHR
7455     Возвращает "VK_ATTACHMENT_DESCRIPTION_RESOLVE_ENABLE_TRANSFER_FUNCTION_BIT_KHR"
7456   Ветка default
7457     Возвращает "Unhandled VkAttachmentDescriptionFlagBits"
```

<a id="sym-1943063"></a>

## string_VkAttachmentDescriptionFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7462 · function

```
std::string string_VkAttachmentDescriptionFlags(VkAttachmentDescriptionFlags input_value)
```

AST · строки 7462–7475

```
7463 Объявляет — std::string ret;
7464 Объявляет — int index = 0;
7465 Цикл с условием — while(input_value)
7466   Если (input_value & 1)
7467     Если ( !ret.empty())
7467       Вызывает ret.append("|")
7468     Вызывает ret.append(string_VkAttachmentDescriptionFlagBits(static_cast<VkAttachmentDescriptionFlagBits>(1U << index)))
7470   Операция — ++index
7471   Обновляет input_value операцией >>= с 1
7473 Если (ret.empty())
7473   Вызывает ret.append("VkAttachmentDescriptionFlags(0)")
7474 Возвращает ret
```

<a id="sym-1943064"></a>

## string_VkFramebufferCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7477 · function

```
const char * string_VkFramebufferCreateFlagBits(VkFramebufferCreateFlagBits input_value)
```

AST · строки 7477–7484

```
7478 Выбор ветви — switch (input_value)
7479   Ветка VK_FRAMEBUFFER_CREATE_IMAGELESS_BIT
7480     Возвращает "VK_FRAMEBUFFER_CREATE_IMAGELESS_BIT"
7481   Ветка default
7482     Возвращает "Unhandled VkFramebufferCreateFlagBits"
```

<a id="sym-1943065"></a>

## string_VkFramebufferCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7487 · function

```
std::string string_VkFramebufferCreateFlags(VkFramebufferCreateFlags input_value)
```

AST · строки 7487–7500

```
7488 Объявляет — std::string ret;
7489 Объявляет — int index = 0;
7490 Цикл с условием — while(input_value)
7491   Если (input_value & 1)
7492     Если ( !ret.empty())
7492       Вызывает ret.append("|")
7493     Вызывает ret.append(string_VkFramebufferCreateFlagBits(static_cast<VkFramebufferCreateFlagBits>(1U << index)))
7495   Операция — ++index
7496   Обновляет input_value операцией >>= с 1
7498 Если (ret.empty())
7498   Вызывает ret.append("VkFramebufferCreateFlags(0)")
7499 Возвращает ret
```

<a id="sym-1943066"></a>

## string_VkRenderPassCreateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7502 · function

```
const char * string_VkRenderPassCreateFlagBits(VkRenderPassCreateFlagBits input_value)
```

AST · строки 7502–7511

```
7503 Выбор ветви — switch (input_value)
7504   Ветка VK_RENDER_PASS_CREATE_TRANSFORM_BIT_QCOM
7505     Возвращает "VK_RENDER_PASS_CREATE_TRANSFORM_BIT_QCOM"
7506   Ветка VK_RENDER_PASS_CREATE_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE
7507     Возвращает "VK_RENDER_PASS_CREATE_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE"
7508   Ветка default
7509     Возвращает "Unhandled VkRenderPassCreateFlagBits"
```

<a id="sym-1943067"></a>

## string_VkRenderPassCreateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7514 · function

```
std::string string_VkRenderPassCreateFlags(VkRenderPassCreateFlags input_value)
```

AST · строки 7514–7527

```
7515 Объявляет — std::string ret;
7516 Объявляет — int index = 0;
7517 Цикл с условием — while(input_value)
7518   Если (input_value & 1)
7519     Если ( !ret.empty())
7519       Вызывает ret.append("|")
7520     Вызывает ret.append(string_VkRenderPassCreateFlagBits(static_cast<VkRenderPassCreateFlagBits>(1U << index)))
7522   Операция — ++index
7523   Обновляет input_value операцией >>= с 1
7525 Если (ret.empty())
7525   Вызывает ret.append("VkRenderPassCreateFlags(0)")
7526 Возвращает ret
```

<a id="sym-1943068"></a>

## string_VkSubpassDescriptionFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7529 · function

```
const char * string_VkSubpassDescriptionFlagBits(VkSubpassDescriptionFlagBits input_value)
```

AST · строки 7529–7552

```
7530 Выбор ветви — switch (input_value)
7531   Ветка VK_SUBPASS_DESCRIPTION_PER_VIEW_ATTRIBUTES_BIT_NVX
7532     Возвращает "VK_SUBPASS_DESCRIPTION_PER_VIEW_ATTRIBUTES_BIT_NVX"
7533   Ветка VK_SUBPASS_DESCRIPTION_PER_VIEW_POSITION_X_ONLY_BIT_NVX
7534     Возвращает "VK_SUBPASS_DESCRIPTION_PER_VIEW_POSITION_X_ONLY_BIT_NVX"
7535   Ветка VK_SUBPASS_DESCRIPTION_TILE_SHADING_APRON_BIT_QCOM
7536     Возвращает "VK_SUBPASS_DESCRIPTION_TILE_SHADING_APRON_BIT_QCOM"
7537   Ветка VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_COLOR_ACCESS_BIT_EXT
7538     Возвращает "VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_COLOR_ACCESS_BIT_EXT"
7539   Ветка VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT
7540     Возвращает "VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_DEPTH_ACCESS_BIT_EXT"
7541   Ветка VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT
7542     Возвращает "VK_SUBPASS_DESCRIPTION_RASTERIZATION_ORDER_ATTACHMENT_STENCIL_ACCESS_BIT_EXT"
7543   Ветка VK_SUBPASS_DESCRIPTION_ENABLE_LEGACY_DITHERING_BIT_EXT
7544     Возвращает "VK_SUBPASS_DESCRIPTION_ENABLE_LEGACY_DITHERING_BIT_EXT"
7545   Ветка VK_SUBPASS_DESCRIPTION_FRAGMENT_REGION_BIT_EXT
7546     Возвращает "VK_SUBPASS_DESCRIPTION_FRAGMENT_REGION_BIT_EXT"
7547   Ветка VK_SUBPASS_DESCRIPTION_CUSTOM_RESOLVE_BIT_EXT
7548     Возвращает "VK_SUBPASS_DESCRIPTION_CUSTOM_RESOLVE_BIT_EXT"
7549   Ветка default
7550     Возвращает "Unhandled VkSubpassDescriptionFlagBits"
```

<a id="sym-1943069"></a>

## string_VkSubpassDescriptionFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7555 · function

```
std::string string_VkSubpassDescriptionFlags(VkSubpassDescriptionFlags input_value)
```

AST · строки 7555–7568

```
7556 Объявляет — std::string ret;
7557 Объявляет — int index = 0;
7558 Цикл с условием — while(input_value)
7559   Если (input_value & 1)
7560     Если ( !ret.empty())
7560       Вызывает ret.append("|")
7561     Вызывает ret.append(string_VkSubpassDescriptionFlagBits(static_cast<VkSubpassDescriptionFlagBits>(1U << index)))
7563   Операция — ++index
7564   Обновляет input_value операцией >>= с 1
7566 Если (ret.empty())
7566   Вызывает ret.append("VkSubpassDescriptionFlags(0)")
7567 Возвращает ret
```

<a id="sym-1943070"></a>

## string_VkStencilFaceFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7570 · function

```
const char * string_VkStencilFaceFlagBits(VkStencilFaceFlagBits input_value)
```

AST · строки 7570–7579

```
7571 Выбор ветви — switch (input_value)
7572   Ветка VK_STENCIL_FACE_FRONT_BIT
7573     Возвращает "VK_STENCIL_FACE_FRONT_BIT"
7574   Ветка VK_STENCIL_FACE_BACK_BIT
7575     Возвращает "VK_STENCIL_FACE_BACK_BIT"
7576   Ветка default
7577     Возвращает "Unhandled VkStencilFaceFlagBits"
```

<a id="sym-1943071"></a>

## string_VkStencilFaceFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7582 · function

```
std::string string_VkStencilFaceFlags(VkStencilFaceFlags input_value)
```

AST · строки 7582–7596

```
7583 Если (input_value == VK_STENCIL_FACE_FRONT_AND_BACK)
7583   Возвращает "VK_STENCIL_FACE_FRONT_AND_BACK"
7584 Объявляет — std::string ret;
7585 Объявляет — int index = 0;
7586 Цикл с условием — while(input_value)
7587   Если (input_value & 1)
7588     Если ( !ret.empty())
7588       Вызывает ret.append("|")
7589     Вызывает ret.append(string_VkStencilFaceFlagBits(static_cast<VkStencilFaceFlagBits>(1U << index)))
7591   Операция — ++index
7592   Обновляет input_value операцией >>= с 1
7594 Если (ret.empty())
7594   Вызывает ret.append("VkStencilFaceFlags(0)")
7595 Возвращает ret
```

<a id="sym-1943072"></a>

## string_VkPeerMemoryFeatureFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7598 · function

```
const char * string_VkPeerMemoryFeatureFlagBits(VkPeerMemoryFeatureFlagBits input_value)
```

AST · строки 7598–7611

```
7599 Выбор ветви — switch (input_value)
7600   Ветка VK_PEER_MEMORY_FEATURE_COPY_SRC_BIT
7601     Возвращает "VK_PEER_MEMORY_FEATURE_COPY_SRC_BIT"
7602   Ветка VK_PEER_MEMORY_FEATURE_COPY_DST_BIT
7603     Возвращает "VK_PEER_MEMORY_FEATURE_COPY_DST_BIT"
7604   Ветка VK_PEER_MEMORY_FEATURE_GENERIC_SRC_BIT
7605     Возвращает "VK_PEER_MEMORY_FEATURE_GENERIC_SRC_BIT"
7606   Ветка VK_PEER_MEMORY_FEATURE_GENERIC_DST_BIT
7607     Возвращает "VK_PEER_MEMORY_FEATURE_GENERIC_DST_BIT"
7608   Ветка default
7609     Возвращает "Unhandled VkPeerMemoryFeatureFlagBits"
```

<a id="sym-1943073"></a>

## string_VkPeerMemoryFeatureFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7614 · function

```
std::string string_VkPeerMemoryFeatureFlags(VkPeerMemoryFeatureFlags input_value)
```

AST · строки 7614–7627

```
7615 Объявляет — std::string ret;
7616 Объявляет — int index = 0;
7617 Цикл с условием — while(input_value)
7618   Если (input_value & 1)
7619     Если ( !ret.empty())
7619       Вызывает ret.append("|")
7620     Вызывает ret.append(string_VkPeerMemoryFeatureFlagBits(static_cast<VkPeerMemoryFeatureFlagBits>(1U << index)))
7622   Операция — ++index
7623   Обновляет input_value операцией >>= с 1
7625 Если (ret.empty())
7625   Вызывает ret.append("VkPeerMemoryFeatureFlags(0)")
7626 Возвращает ret
```

<a id="sym-1943074"></a>

## string_VkMemoryAllocateFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7629 · function

```
const char * string_VkMemoryAllocateFlagBits(VkMemoryAllocateFlagBits input_value)
```

AST · строки 7629–7642

```
7630 Выбор ветви — switch (input_value)
7631   Ветка VK_MEMORY_ALLOCATE_DEVICE_MASK_BIT
7632     Возвращает "VK_MEMORY_ALLOCATE_DEVICE_MASK_BIT"
7633   Ветка VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT
7634     Возвращает "VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_BIT"
7635   Ветка VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT
7636     Возвращает "VK_MEMORY_ALLOCATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT"
7637   Ветка VK_MEMORY_ALLOCATE_ZERO_INITIALIZE_BIT_EXT
7638     Возвращает "VK_MEMORY_ALLOCATE_ZERO_INITIALIZE_BIT_EXT"
7639   Ветка default
7640     Возвращает "Unhandled VkMemoryAllocateFlagBits"
```

<a id="sym-1943075"></a>

## string_VkMemoryAllocateFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7645 · function

```
std::string string_VkMemoryAllocateFlags(VkMemoryAllocateFlags input_value)
```

AST · строки 7645–7658

```
7646 Объявляет — std::string ret;
7647 Объявляет — int index = 0;
7648 Цикл с условием — while(input_value)
7649   Если (input_value & 1)
7650     Если ( !ret.empty())
7650       Вызывает ret.append("|")
7651     Вызывает ret.append(string_VkMemoryAllocateFlagBits(static_cast<VkMemoryAllocateFlagBits>(1U << index)))
7653   Операция — ++index
7654   Обновляет input_value операцией >>= с 1
7656 Если (ret.empty())
7656   Вызывает ret.append("VkMemoryAllocateFlags(0)")
7657 Возвращает ret
```

<a id="sym-1943076"></a>

## string_VkExternalMemoryHandleTypeFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7660 · function

```
const char * string_VkExternalMemoryHandleTypeFlagBits(VkExternalMemoryHandleTypeFlagBits input_value)
```

AST · строки 7660–7701

```
7661 Выбор ветви — switch (input_value)
7662   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT
7663     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_FD_BIT"
7664   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT
7665     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT"
7666   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT
7667     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT"
7668   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_BIT
7669     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_BIT"
7670   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_KMT_BIT
7671     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_TEXTURE_KMT_BIT"
7672   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_HEAP_BIT
7673     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_HEAP_BIT"
7674   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT
7675     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D12_RESOURCE_BIT"
7676   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_DMA_BUF_BIT_EXT
7677     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_DMA_BUF_BIT_EXT"
7678   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_ANDROID_HARDWARE_BUFFER_BIT_ANDROID
7679     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_ANDROID_HARDWARE_BUFFER_BIT_ANDROID"
7680   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_HOST_ALLOCATION_BIT_EXT
7681     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_HOST_ALLOCATION_BIT_EXT"
7682   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_HOST_MAPPED_FOREIGN_MEMORY_BIT_EXT
7683     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_HOST_MAPPED_FOREIGN_MEMORY_BIT_EXT"
7684   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_ZIRCON_VMO_BIT_FUCHSIA
7685     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_ZIRCON_VMO_BIT_FUCHSIA"
7686   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_RDMA_ADDRESS_BIT_NV
7687     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_RDMA_ADDRESS_BIT_NV"
7688   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_OH_NATIVE_BUFFER_BIT_OHOS
7689     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_OH_NATIVE_BUFFER_BIT_OHOS"
7690   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_SCREEN_BUFFER_BIT_QNX
7691     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_SCREEN_BUFFER_BIT_QNX"
7692   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_MTLBUFFER_BIT_EXT
7693     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_MTLBUFFER_BIT_EXT"
7694   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_MTLTEXTURE_BIT_EXT
7695     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_MTLTEXTURE_BIT_EXT"
7696   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_MTLHEAP_BIT_EXT
7697     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_MTLHEAP_BIT_EXT"
7698   Ветка default
7699     Возвращает "Unhandled VkExternalMemoryHandleTypeFlagBits"
```

<a id="sym-1943077"></a>

## string_VkExternalMemoryHandleTypeFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7704 · function

```
std::string string_VkExternalMemoryHandleTypeFlags(VkExternalMemoryHandleTypeFlags input_value)
```

AST · строки 7704–7717

```
7705 Объявляет — std::string ret;
7706 Объявляет — int index = 0;
7707 Цикл с условием — while(input_value)
7708   Если (input_value & 1)
7709     Если ( !ret.empty())
7709       Вызывает ret.append("|")
7710     Вызывает ret.append(string_VkExternalMemoryHandleTypeFlagBits(static_cast<VkExternalMemoryHandleTypeFlagBits>(1U << index)))
7712   Операция — ++index
7713   Обновляет input_value операцией >>= с 1
7715 Если (ret.empty())
7715   Вызывает ret.append("VkExternalMemoryHandleTypeFlags(0)")
7716 Возвращает ret
```

<a id="sym-1943078"></a>

## string_VkExternalMemoryFeatureFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7719 · function

```
const char * string_VkExternalMemoryFeatureFlagBits(VkExternalMemoryFeatureFlagBits input_value)
```

AST · строки 7719–7730

```
7720 Выбор ветви — switch (input_value)
7721   Ветка VK_EXTERNAL_MEMORY_FEATURE_DEDICATED_ONLY_BIT
7722     Возвращает "VK_EXTERNAL_MEMORY_FEATURE_DEDICATED_ONLY_BIT"
7723   Ветка VK_EXTERNAL_MEMORY_FEATURE_EXPORTABLE_BIT
7724     Возвращает "VK_EXTERNAL_MEMORY_FEATURE_EXPORTABLE_BIT"
7725   Ветка VK_EXTERNAL_MEMORY_FEATURE_IMPORTABLE_BIT
7726     Возвращает "VK_EXTERNAL_MEMORY_FEATURE_IMPORTABLE_BIT"
7727   Ветка default
7728     Возвращает "Unhandled VkExternalMemoryFeatureFlagBits"
```

<a id="sym-1943079"></a>

## string_VkExternalMemoryFeatureFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7733 · function

```
std::string string_VkExternalMemoryFeatureFlags(VkExternalMemoryFeatureFlags input_value)
```

AST · строки 7733–7746

```
7734 Объявляет — std::string ret;
7735 Объявляет — int index = 0;
7736 Цикл с условием — while(input_value)
7737   Если (input_value & 1)
7738     Если ( !ret.empty())
7738       Вызывает ret.append("|")
7739     Вызывает ret.append(string_VkExternalMemoryFeatureFlagBits(static_cast<VkExternalMemoryFeatureFlagBits>(1U << index)))
7741   Операция — ++index
7742   Обновляет input_value операцией >>= с 1
7744 Если (ret.empty())
7744   Вызывает ret.append("VkExternalMemoryFeatureFlags(0)")
7745 Возвращает ret
```

<a id="sym-1943080"></a>

## string_VkExternalFenceHandleTypeFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7748 · function

```
const char * string_VkExternalFenceHandleTypeFlagBits(VkExternalFenceHandleTypeFlagBits input_value)
```

AST · строки 7748–7761

```
7749 Выбор ветви — switch (input_value)
7750   Ветка VK_EXTERNAL_FENCE_HANDLE_TYPE_OPAQUE_FD_BIT
7751     Возвращает "VK_EXTERNAL_FENCE_HANDLE_TYPE_OPAQUE_FD_BIT"
7752   Ветка VK_EXTERNAL_FENCE_HANDLE_TYPE_OPAQUE_WIN32_BIT
7753     Возвращает "VK_EXTERNAL_FENCE_HANDLE_TYPE_OPAQUE_WIN32_BIT"
7754   Ветка VK_EXTERNAL_FENCE_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT
7755     Возвращает "VK_EXTERNAL_FENCE_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT"
7756   Ветка VK_EXTERNAL_FENCE_HANDLE_TYPE_SYNC_FD_BIT
7757     Возвращает "VK_EXTERNAL_FENCE_HANDLE_TYPE_SYNC_FD_BIT"
7758   Ветка default
7759     Возвращает "Unhandled VkExternalFenceHandleTypeFlagBits"
```

<a id="sym-1943081"></a>

## string_VkExternalFenceHandleTypeFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7764 · function

```
std::string string_VkExternalFenceHandleTypeFlags(VkExternalFenceHandleTypeFlags input_value)
```

AST · строки 7764–7777

```
7765 Объявляет — std::string ret;
7766 Объявляет — int index = 0;
7767 Цикл с условием — while(input_value)
7768   Если (input_value & 1)
7769     Если ( !ret.empty())
7769       Вызывает ret.append("|")
7770     Вызывает ret.append(string_VkExternalFenceHandleTypeFlagBits(static_cast<VkExternalFenceHandleTypeFlagBits>(1U << index)))
7772   Операция — ++index
7773   Обновляет input_value операцией >>= с 1
7775 Если (ret.empty())
7775   Вызывает ret.append("VkExternalFenceHandleTypeFlags(0)")
7776 Возвращает ret
```

<a id="sym-1943082"></a>

## string_VkExternalFenceFeatureFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7779 · function

```
const char * string_VkExternalFenceFeatureFlagBits(VkExternalFenceFeatureFlagBits input_value)
```

AST · строки 7779–7788

```
7780 Выбор ветви — switch (input_value)
7781   Ветка VK_EXTERNAL_FENCE_FEATURE_EXPORTABLE_BIT
7782     Возвращает "VK_EXTERNAL_FENCE_FEATURE_EXPORTABLE_BIT"
7783   Ветка VK_EXTERNAL_FENCE_FEATURE_IMPORTABLE_BIT
7784     Возвращает "VK_EXTERNAL_FENCE_FEATURE_IMPORTABLE_BIT"
7785   Ветка default
7786     Возвращает "Unhandled VkExternalFenceFeatureFlagBits"
```

<a id="sym-1943083"></a>

## string_VkExternalFenceFeatureFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7791 · function

```
std::string string_VkExternalFenceFeatureFlags(VkExternalFenceFeatureFlags input_value)
```

AST · строки 7791–7804

```
7792 Объявляет — std::string ret;
7793 Объявляет — int index = 0;
7794 Цикл с условием — while(input_value)
7795   Если (input_value & 1)
7796     Если ( !ret.empty())
7796       Вызывает ret.append("|")
7797     Вызывает ret.append(string_VkExternalFenceFeatureFlagBits(static_cast<VkExternalFenceFeatureFlagBits>(1U << index)))
7799   Операция — ++index
7800   Обновляет input_value операцией >>= с 1
7802 Если (ret.empty())
7802   Вызывает ret.append("VkExternalFenceFeatureFlags(0)")
7803 Возвращает ret
```

<a id="sym-1943084"></a>

## string_VkFenceImportFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7806 · function

```
const char * string_VkFenceImportFlagBits(VkFenceImportFlagBits input_value)
```

AST · строки 7806–7813

```
7807 Выбор ветви — switch (input_value)
7808   Ветка VK_FENCE_IMPORT_TEMPORARY_BIT
7809     Возвращает "VK_FENCE_IMPORT_TEMPORARY_BIT"
7810   Ветка default
7811     Возвращает "Unhandled VkFenceImportFlagBits"
```

<a id="sym-1943085"></a>

## string_VkFenceImportFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7816 · function

```
std::string string_VkFenceImportFlags(VkFenceImportFlags input_value)
```

AST · строки 7816–7829

```
7817 Объявляет — std::string ret;
7818 Объявляет — int index = 0;
7819 Цикл с условием — while(input_value)
7820   Если (input_value & 1)
7821     Если ( !ret.empty())
7821       Вызывает ret.append("|")
7822     Вызывает ret.append(string_VkFenceImportFlagBits(static_cast<VkFenceImportFlagBits>(1U << index)))
7824   Операция — ++index
7825   Обновляет input_value операцией >>= с 1
7827 Если (ret.empty())
7827   Вызывает ret.append("VkFenceImportFlags(0)")
7828 Возвращает ret
```

<a id="sym-1943086"></a>

## string_VkSemaphoreImportFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7831 · function

```
const char * string_VkSemaphoreImportFlagBits(VkSemaphoreImportFlagBits input_value)
```

AST · строки 7831–7838

```
7832 Выбор ветви — switch (input_value)
7833   Ветка VK_SEMAPHORE_IMPORT_TEMPORARY_BIT
7834     Возвращает "VK_SEMAPHORE_IMPORT_TEMPORARY_BIT"
7835   Ветка default
7836     Возвращает "Unhandled VkSemaphoreImportFlagBits"
```

<a id="sym-1943087"></a>

## string_VkSemaphoreImportFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7841 · function

```
std::string string_VkSemaphoreImportFlags(VkSemaphoreImportFlags input_value)
```

AST · строки 7841–7854

```
7842 Объявляет — std::string ret;
7843 Объявляет — int index = 0;
7844 Цикл с условием — while(input_value)
7845   Если (input_value & 1)
7846     Если ( !ret.empty())
7846       Вызывает ret.append("|")
7847     Вызывает ret.append(string_VkSemaphoreImportFlagBits(static_cast<VkSemaphoreImportFlagBits>(1U << index)))
7849   Операция — ++index
7850   Обновляет input_value операцией >>= с 1
7852 Если (ret.empty())
7852   Вызывает ret.append("VkSemaphoreImportFlags(0)")
7853 Возвращает ret
```

<a id="sym-1943088"></a>

## string_VkExternalSemaphoreHandleTypeFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7856 · function

```
const char * string_VkExternalSemaphoreHandleTypeFlagBits(VkExternalSemaphoreHandleTypeFlagBits input_value)
```

AST · строки 7856–7873

```
7857 Выбор ветви — switch (input_value)
7858   Ветка VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD_BIT
7859     Возвращает "VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_FD_BIT"
7860   Ветка VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_WIN32_BIT
7861     Возвращает "VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_WIN32_BIT"
7862   Ветка VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT
7863     Возвращает "VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT"
7864   Ветка VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_D3D12_FENCE_BIT
7865     Возвращает "VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_D3D12_FENCE_BIT"
7866   Ветка VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT
7867     Возвращает "VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_SYNC_FD_BIT"
7868   Ветка VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_ZIRCON_EVENT_BIT_FUCHSIA
7869     Возвращает "VK_EXTERNAL_SEMAPHORE_HANDLE_TYPE_ZIRCON_EVENT_BIT_FUCHSIA"
7870   Ветка default
7871     Возвращает "Unhandled VkExternalSemaphoreHandleTypeFlagBits"
```

<a id="sym-1943089"></a>

## string_VkExternalSemaphoreHandleTypeFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7876 · function

```
std::string string_VkExternalSemaphoreHandleTypeFlags(VkExternalSemaphoreHandleTypeFlags input_value)
```

AST · строки 7876–7889

```
7877 Объявляет — std::string ret;
7878 Объявляет — int index = 0;
7879 Цикл с условием — while(input_value)
7880   Если (input_value & 1)
7881     Если ( !ret.empty())
7881       Вызывает ret.append("|")
7882     Вызывает ret.append(string_VkExternalSemaphoreHandleTypeFlagBits(static_cast<VkExternalSemaphoreHandleTypeFlagBits>(1U << index)))
7884   Операция — ++index
7885   Обновляет input_value операцией >>= с 1
7887 Если (ret.empty())
7887   Вызывает ret.append("VkExternalSemaphoreHandleTypeFlags(0)")
7888 Возвращает ret
```

<a id="sym-1943090"></a>

## string_VkExternalSemaphoreFeatureFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7891 · function

```
const char * string_VkExternalSemaphoreFeatureFlagBits(VkExternalSemaphoreFeatureFlagBits input_value)
```

AST · строки 7891–7900

```
7892 Выбор ветви — switch (input_value)
7893   Ветка VK_EXTERNAL_SEMAPHORE_FEATURE_EXPORTABLE_BIT
7894     Возвращает "VK_EXTERNAL_SEMAPHORE_FEATURE_EXPORTABLE_BIT"
7895   Ветка VK_EXTERNAL_SEMAPHORE_FEATURE_IMPORTABLE_BIT
7896     Возвращает "VK_EXTERNAL_SEMAPHORE_FEATURE_IMPORTABLE_BIT"
7897   Ветка default
7898     Возвращает "Unhandled VkExternalSemaphoreFeatureFlagBits"
```

<a id="sym-1943091"></a>

## string_VkExternalSemaphoreFeatureFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7903 · function

```
std::string string_VkExternalSemaphoreFeatureFlags(VkExternalSemaphoreFeatureFlags input_value)
```

AST · строки 7903–7916

```
7904 Объявляет — std::string ret;
7905 Объявляет — int index = 0;
7906 Цикл с условием — while(input_value)
7907   Если (input_value & 1)
7908     Если ( !ret.empty())
7908       Вызывает ret.append("|")
7909     Вызывает ret.append(string_VkExternalSemaphoreFeatureFlagBits(static_cast<VkExternalSemaphoreFeatureFlagBits>(1U << index)))
7911   Операция — ++index
7912   Обновляет input_value операцией >>= с 1
7914 Если (ret.empty())
7914   Вызывает ret.append("VkExternalSemaphoreFeatureFlags(0)")
7915 Возвращает ret
```

<a id="sym-1943092"></a>

## string_VkSubgroupFeatureFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7918 · function

```
const char * string_VkSubgroupFeatureFlagBits(VkSubgroupFeatureFlagBits input_value)
```

AST · строки 7918–7945

```
7919 Выбор ветви — switch (input_value)
7920   Ветка VK_SUBGROUP_FEATURE_BASIC_BIT
7921     Возвращает "VK_SUBGROUP_FEATURE_BASIC_BIT"
7922   Ветка VK_SUBGROUP_FEATURE_VOTE_BIT
7923     Возвращает "VK_SUBGROUP_FEATURE_VOTE_BIT"
7924   Ветка VK_SUBGROUP_FEATURE_ARITHMETIC_BIT
7925     Возвращает "VK_SUBGROUP_FEATURE_ARITHMETIC_BIT"
7926   Ветка VK_SUBGROUP_FEATURE_BALLOT_BIT
7927     Возвращает "VK_SUBGROUP_FEATURE_BALLOT_BIT"
7928   Ветка VK_SUBGROUP_FEATURE_SHUFFLE_BIT
7929     Возвращает "VK_SUBGROUP_FEATURE_SHUFFLE_BIT"
7930   Ветка VK_SUBGROUP_FEATURE_SHUFFLE_RELATIVE_BIT
7931     Возвращает "VK_SUBGROUP_FEATURE_SHUFFLE_RELATIVE_BIT"
7932   Ветка VK_SUBGROUP_FEATURE_CLUSTERED_BIT
7933     Возвращает "VK_SUBGROUP_FEATURE_CLUSTERED_BIT"
7934   Ветка VK_SUBGROUP_FEATURE_QUAD_BIT
7935     Возвращает "VK_SUBGROUP_FEATURE_QUAD_BIT"
7936   Ветка VK_SUBGROUP_FEATURE_ROTATE_BIT
7937     Возвращает "VK_SUBGROUP_FEATURE_ROTATE_BIT"
7938   Ветка VK_SUBGROUP_FEATURE_ROTATE_CLUSTERED_BIT
7939     Возвращает "VK_SUBGROUP_FEATURE_ROTATE_CLUSTERED_BIT"
7940   Ветка VK_SUBGROUP_FEATURE_PARTITIONED_BIT_EXT
7941     Возвращает "VK_SUBGROUP_FEATURE_PARTITIONED_BIT_EXT"
7942   Ветка default
7943     Возвращает "Unhandled VkSubgroupFeatureFlagBits"
```

<a id="sym-1943093"></a>

## string_VkSubgroupFeatureFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7948 · function

```
std::string string_VkSubgroupFeatureFlags(VkSubgroupFeatureFlags input_value)
```

AST · строки 7948–7961

```
7949 Объявляет — std::string ret;
7950 Объявляет — int index = 0;
7951 Цикл с условием — while(input_value)
7952   Если (input_value & 1)
7953     Если ( !ret.empty())
7953       Вызывает ret.append("|")
7954     Вызывает ret.append(string_VkSubgroupFeatureFlagBits(static_cast<VkSubgroupFeatureFlagBits>(1U << index)))
7956   Операция — ++index
7957   Обновляет input_value операцией >>= с 1
7959 Если (ret.empty())
7959   Вызывает ret.append("VkSubgroupFeatureFlags(0)")
7960 Возвращает ret
```

<a id="sym-1943094"></a>

## string_VkResolveModeFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7963 · function

```
const char * string_VkResolveModeFlagBits(VkResolveModeFlagBits input_value)
```

AST · строки 7963–7982

```
7964 Выбор ветви — switch (input_value)
7965   Ветка VK_RESOLVE_MODE_NONE
7966     Возвращает "VK_RESOLVE_MODE_NONE"
7967   Ветка VK_RESOLVE_MODE_SAMPLE_ZERO_BIT
7968     Возвращает "VK_RESOLVE_MODE_SAMPLE_ZERO_BIT"
7969   Ветка VK_RESOLVE_MODE_AVERAGE_BIT
7970     Возвращает "VK_RESOLVE_MODE_AVERAGE_BIT"
7971   Ветка VK_RESOLVE_MODE_MIN_BIT
7972     Возвращает "VK_RESOLVE_MODE_MIN_BIT"
7973   Ветка VK_RESOLVE_MODE_MAX_BIT
7974     Возвращает "VK_RESOLVE_MODE_MAX_BIT"
7975   Ветка VK_RESOLVE_MODE_EXTERNAL_FORMAT_DOWNSAMPLE_BIT_ANDROID
7976     Возвращает "VK_RESOLVE_MODE_EXTERNAL_FORMAT_DOWNSAMPLE_BIT_ANDROID"
7977   Ветка VK_RESOLVE_MODE_CUSTOM_BIT_EXT
7978     Возвращает "VK_RESOLVE_MODE_CUSTOM_BIT_EXT"
7979   Ветка default
7980     Возвращает "Unhandled VkResolveModeFlagBits"
```

<a id="sym-1943095"></a>

## string_VkResolveModeFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 7985 · function

```
std::string string_VkResolveModeFlags(VkResolveModeFlags input_value)
```

AST · строки 7985–7998

```
7986 Объявляет — std::string ret;
7987 Объявляет — int index = 0;
7988 Цикл с условием — while(input_value)
7989   Если (input_value & 1)
7990     Если ( !ret.empty())
7990       Вызывает ret.append("|")
7991     Вызывает ret.append(string_VkResolveModeFlagBits(static_cast<VkResolveModeFlagBits>(1U << index)))
7993   Операция — ++index
7994   Обновляет input_value операцией >>= с 1
7996 Если (ret.empty())
7996   Вызывает ret.append("VkResolveModeFlags(0)")
7997 Возвращает ret
```

<a id="sym-1943096"></a>

## string_VkSemaphoreWaitFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8000 · function

```
const char * string_VkSemaphoreWaitFlagBits(VkSemaphoreWaitFlagBits input_value)
```

AST · строки 8000–8007

```
8001 Выбор ветви — switch (input_value)
8002   Ветка VK_SEMAPHORE_WAIT_ANY_BIT
8003     Возвращает "VK_SEMAPHORE_WAIT_ANY_BIT"
8004   Ветка default
8005     Возвращает "Unhandled VkSemaphoreWaitFlagBits"
```

<a id="sym-1943097"></a>

## string_VkSemaphoreWaitFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8010 · function

```
std::string string_VkSemaphoreWaitFlags(VkSemaphoreWaitFlags input_value)
```

AST · строки 8010–8023

```
8011 Объявляет — std::string ret;
8012 Объявляет — int index = 0;
8013 Цикл с условием — while(input_value)
8014   Если (input_value & 1)
8015     Если ( !ret.empty())
8015       Вызывает ret.append("|")
8016     Вызывает ret.append(string_VkSemaphoreWaitFlagBits(static_cast<VkSemaphoreWaitFlagBits>(1U << index)))
8018   Операция — ++index
8019   Обновляет input_value операцией >>= с 1
8021 Если (ret.empty())
8021   Вызывает ret.append("VkSemaphoreWaitFlags(0)")
8022 Возвращает ret
```

<a id="sym-1943098"></a>

## string_VkDescriptorBindingFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8025 · function

```
const char * string_VkDescriptorBindingFlagBits(VkDescriptorBindingFlagBits input_value)
```

AST · строки 8025–8038

```
8026 Выбор ветви — switch (input_value)
8027   Ветка VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT
8028     Возвращает "VK_DESCRIPTOR_BINDING_UPDATE_AFTER_BIND_BIT"
8029   Ветка VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT
8030     Возвращает "VK_DESCRIPTOR_BINDING_UPDATE_UNUSED_WHILE_PENDING_BIT"
8031   Ветка VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT
8032     Возвращает "VK_DESCRIPTOR_BINDING_PARTIALLY_BOUND_BIT"
8033   Ветка VK_DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT
8034     Возвращает "VK_DESCRIPTOR_BINDING_VARIABLE_DESCRIPTOR_COUNT_BIT"
8035   Ветка default
8036     Возвращает "Unhandled VkDescriptorBindingFlagBits"
```

<a id="sym-1943099"></a>

## string_VkDescriptorBindingFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8041 · function

```
std::string string_VkDescriptorBindingFlags(VkDescriptorBindingFlags input_value)
```

AST · строки 8041–8054

```
8042 Объявляет — std::string ret;
8043 Объявляет — int index = 0;
8044 Цикл с условием — while(input_value)
8045   Если (input_value & 1)
8046     Если ( !ret.empty())
8046       Вызывает ret.append("|")
8047     Вызывает ret.append(string_VkDescriptorBindingFlagBits(static_cast<VkDescriptorBindingFlagBits>(1U << index)))
8049   Операция — ++index
8050   Обновляет input_value операцией >>= с 1
8052 Если (ret.empty())
8052   Вызывает ret.append("VkDescriptorBindingFlags(0)")
8053 Возвращает ret
```

<a id="sym-1943100"></a>

## string_VkToolPurposeFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8056 · function

```
const char * string_VkToolPurposeFlagBits(VkToolPurposeFlagBits input_value)
```

AST · строки 8056–8075

```
8057 Выбор ветви — switch (input_value)
8058   Ветка VK_TOOL_PURPOSE_VALIDATION_BIT
8059     Возвращает "VK_TOOL_PURPOSE_VALIDATION_BIT"
8060   Ветка VK_TOOL_PURPOSE_PROFILING_BIT
8061     Возвращает "VK_TOOL_PURPOSE_PROFILING_BIT"
8062   Ветка VK_TOOL_PURPOSE_TRACING_BIT
8063     Возвращает "VK_TOOL_PURPOSE_TRACING_BIT"
8064   Ветка VK_TOOL_PURPOSE_ADDITIONAL_FEATURES_BIT
8065     Возвращает "VK_TOOL_PURPOSE_ADDITIONAL_FEATURES_BIT"
8066   Ветка VK_TOOL_PURPOSE_MODIFYING_FEATURES_BIT
8067     Возвращает "VK_TOOL_PURPOSE_MODIFYING_FEATURES_BIT"
8068   Ветка VK_TOOL_PURPOSE_DEBUG_REPORTING_BIT_EXT
8069     Возвращает "VK_TOOL_PURPOSE_DEBUG_REPORTING_BIT_EXT"
8070   Ветка VK_TOOL_PURPOSE_DEBUG_MARKERS_BIT_EXT
8071     Возвращает "VK_TOOL_PURPOSE_DEBUG_MARKERS_BIT_EXT"
8072   Ветка default
8073     Возвращает "Unhandled VkToolPurposeFlagBits"
```

<a id="sym-1943101"></a>

## string_VkToolPurposeFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8078 · function

```
std::string string_VkToolPurposeFlags(VkToolPurposeFlags input_value)
```

AST · строки 8078–8091

```
8079 Объявляет — std::string ret;
8080 Объявляет — int index = 0;
8081 Цикл с условием — while(input_value)
8082   Если (input_value & 1)
8083     Если ( !ret.empty())
8083       Вызывает ret.append("|")
8084     Вызывает ret.append(string_VkToolPurposeFlagBits(static_cast<VkToolPurposeFlagBits>(1U << index)))
8086   Операция — ++index
8087   Обновляет input_value операцией >>= с 1
8089 Если (ret.empty())
8089   Вызывает ret.append("VkToolPurposeFlags(0)")
8090 Возвращает ret
```

<a id="sym-1943102"></a>

## string_VkPipelineStageFlagBits2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8093 · function

```
const char * string_VkPipelineStageFlagBits2(uint64_t input_value)
```

AST · строки 8093–8141

```
8094 Если (input_value == VK_PIPELINE_STAGE_2_NONE)
8094   Возвращает "VK_PIPELINE_STAGE_2_NONE"
8095 Если (input_value == VK_PIPELINE_STAGE_2_TOP_OF_PIPE_BIT)
8095   Возвращает "VK_PIPELINE_STAGE_2_TOP_OF_PIPE_BIT"
8096 Если (input_value == VK_PIPELINE_STAGE_2_DRAW_INDIRECT_BIT)
8096   Возвращает "VK_PIPELINE_STAGE_2_DRAW_INDIRECT_BIT"
8097 Если (input_value == VK_PIPELINE_STAGE_2_VERTEX_INPUT_BIT)
8097   Возвращает "VK_PIPELINE_STAGE_2_VERTEX_INPUT_BIT"
8098 Если (input_value == VK_PIPELINE_STAGE_2_VERTEX_SHADER_BIT)
8098   Возвращает "VK_PIPELINE_STAGE_2_VERTEX_SHADER_BIT"
8099 Если (input_value == VK_PIPELINE_STAGE_2_TESSELLATION_CONTROL_SHADER_BIT)
8099   Возвращает "VK_PIPELINE_STAGE_2_TESSELLATION_CONTROL_SHADER_BIT"
8100 Если (input_value == VK_PIPELINE_STAGE_2_TESSELLATION_EVALUATION_SHADER_BIT)
8100   Возвращает "VK_PIPELINE_STAGE_2_TESSELLATION_EVALUATION_SHADER_BIT"
8101 Если (input_value == VK_PIPELINE_STAGE_2_GEOMETRY_SHADER_BIT)
8101   Возвращает "VK_PIPELINE_STAGE_2_GEOMETRY_SHADER_BIT"
8102 Если (input_value == VK_PIPELINE_STAGE_2_FRAGMENT_SHADER_BIT)
8102   Возвращает "VK_PIPELINE_STAGE_2_FRAGMENT_SHADER_BIT"
8103 Если (input_value == VK_PIPELINE_STAGE_2_EARLY_FRAGMENT_TESTS_BIT)
8103   Возвращает "VK_PIPELINE_STAGE_2_EARLY_FRAGMENT_TESTS_BIT"
8104 Если (input_value == VK_PIPELINE_STAGE_2_LATE_FRAGMENT_TESTS_BIT)
8104   Возвращает "VK_PIPELINE_STAGE_2_LATE_FRAGMENT_TESTS_BIT"
8105 Если (input_value == VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT)
8105   Возвращает "VK_PIPELINE_STAGE_2_COLOR_ATTACHMENT_OUTPUT_BIT"
8106 Если (input_value == VK_PIPELINE_STAGE_2_COMPUTE_SHADER_BIT)
8106   Возвращает "VK_PIPELINE_STAGE_2_COMPUTE_SHADER_BIT"
8107 Если (input_value == VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT)
8107   Возвращает "VK_PIPELINE_STAGE_2_ALL_TRANSFER_BIT"
8108 Если (input_value == VK_PIPELINE_STAGE_2_BOTTOM_OF_PIPE_BIT)
8108   Возвращает "VK_PIPELINE_STAGE_2_BOTTOM_OF_PIPE_BIT"
8109 Если (input_value == VK_PIPELINE_STAGE_2_HOST_BIT)
8109   Возвращает "VK_PIPELINE_STAGE_2_HOST_BIT"
8110 Если (input_value == VK_PIPELINE_STAGE_2_ALL_GRAPHICS_BIT)
8110   Возвращает "VK_PIPELINE_STAGE_2_ALL_GRAPHICS_BIT"
8111 Если (input_value == VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT)
8111   Возвращает "VK_PIPELINE_STAGE_2_ALL_COMMANDS_BIT"
8112 Если (input_value == VK_PIPELINE_STAGE_2_COPY_BIT)
8112   Возвращает "VK_PIPELINE_STAGE_2_COPY_BIT"
8113 Если (input_value == VK_PIPELINE_STAGE_2_RESOLVE_BIT)
8113   Возвращает "VK_PIPELINE_STAGE_2_RESOLVE_BIT"
8114 Если (input_value == VK_PIPELINE_STAGE_2_BLIT_BIT)
8114   Возвращает "VK_PIPELINE_STAGE_2_BLIT_BIT"
8115 Если (input_value == VK_PIPELINE_STAGE_2_CLEAR_BIT)
8115   Возвращает "VK_PIPELINE_STAGE_2_CLEAR_BIT"
8116 Если (input_value == VK_PIPELINE_STAGE_2_INDEX_INPUT_BIT)
8116   Возвращает "VK_PIPELINE_STAGE_2_INDEX_INPUT_BIT"
8117 Если (input_value == VK_PIPELINE_STAGE_2_VERTEX_ATTRIBUTE_INPUT_BIT)
8117   Возвращает "VK_PIPELINE_STAGE_2_VERTEX_ATTRIBUTE_INPUT_BIT"
8118 Если (input_value == VK_PIPELINE_STAGE_2_PRE_RASTERIZATION_SHADERS_BIT)
8118   Возвращает "VK_PIPELINE_STAGE_2_PRE_RASTERIZATION_SHADERS_BIT"
8119 Если (input_value == VK_PIPELINE_STAGE_2_VIDEO_DECODE_BIT_KHR)
8119   Возвращает "VK_PIPELINE_STAGE_2_VIDEO_DECODE_BIT_KHR"
8120 Если (input_value == VK_PIPELINE_STAGE_2_VIDEO_ENCODE_BIT_KHR)
8120   Возвращает "VK_PIPELINE_STAGE_2_VIDEO_ENCODE_BIT_KHR"
8121 Если (input_value == VK_PIPELINE_STAGE_2_TRANSFORM_FEEDBACK_BIT_EXT)
8121   Возвращает "VK_PIPELINE_STAGE_2_TRANSFORM_FEEDBACK_BIT_EXT"
8122 Если (input_value == VK_PIPELINE_STAGE_2_CONDITIONAL_RENDERING_BIT_EXT)
8122   Возвращает "VK_PIPELINE_STAGE_2_CONDITIONAL_RENDERING_BIT_EXT"
8123 Если (input_value == VK_PIPELINE_STAGE_2_COMMAND_PREPROCESS_BIT_EXT)
8123   Возвращает "VK_PIPELINE_STAGE_2_COMMAND_PREPROCESS_BIT_EXT"
8124 Если (input_value == VK_PIPELINE_STAGE_2_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR)
8124   Возвращает "VK_PIPELINE_STAGE_2_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
8125 Если (input_value == VK_PIPELINE_STAGE_2_ACCELERATION_STRUCTURE_BUILD_BIT_KHR)
8125   Возвращает "VK_PIPELINE_STAGE_2_ACCELERATION_STRUCTURE_BUILD_BIT_KHR"
8126 Если (input_value == VK_PIPELINE_STAGE_2_RAY_TRACING_SHADER_BIT_KHR)
8126   Возвращает "VK_PIPELINE_STAGE_2_RAY_TRACING_SHADER_BIT_KHR"
8127 Если (input_value == VK_PIPELINE_STAGE_2_FRAGMENT_DENSITY_PROCESS_BIT_EXT)
8127   Возвращает "VK_PIPELINE_STAGE_2_FRAGMENT_DENSITY_PROCESS_BIT_EXT"
8128 Если (input_value == VK_PIPELINE_STAGE_2_TASK_SHADER_BIT_EXT)
8128   Возвращает "VK_PIPELINE_STAGE_2_TASK_SHADER_BIT_EXT"
8129 Если (input_value == VK_PIPELINE_STAGE_2_MESH_SHADER_BIT_EXT)
8129   Возвращает "VK_PIPELINE_STAGE_2_MESH_SHADER_BIT_EXT"
8130 Если (input_value == VK_PIPELINE_STAGE_2_SUBPASS_SHADER_BIT_HUAWEI)
8130   Возвращает "VK_PIPELINE_STAGE_2_SUBPASS_SHADER_BIT_HUAWEI"
8131 Если (input_value == VK_PIPELINE_STAGE_2_INVOCATION_MASK_BIT_HUAWEI)
8131   Возвращает "VK_PIPELINE_STAGE_2_INVOCATION_MASK_BIT_HUAWEI"
8132 Если (input_value == VK_PIPELINE_STAGE_2_ACCELERATION_STRUCTURE_COPY_BIT_KHR)
8132   Возвращает "VK_PIPELINE_STAGE_2_ACCELERATION_STRUCTURE_COPY_BIT_KHR"
8133 Если (input_value == VK_PIPELINE_STAGE_2_MICROMAP_BUILD_BIT_EXT)
8133   Возвращает "VK_PIPELINE_STAGE_2_MICROMAP_BUILD_BIT_EXT"
8134 Если (input_value == VK_PIPELINE_STAGE_2_CLUSTER_CULLING_SHADER_BIT_HUAWEI)
8134   Возвращает "VK_PIPELINE_STAGE_2_CLUSTER_CULLING_SHADER_BIT_HUAWEI"
8135 Если (input_value == VK_PIPELINE_STAGE_2_OPTICAL_FLOW_BIT_NV)
8135   Возвращает "VK_PIPELINE_STAGE_2_OPTICAL_FLOW_BIT_NV"
8136 Если (input_value == VK_PIPELINE_STAGE_2_CONVERT_COOPERATIVE_VECTOR_MATRIX_BIT_NV)
8136   Возвращает "VK_PIPELINE_STAGE_2_CONVERT_COOPERATIVE_VECTOR_MATRIX_BIT_NV"
8137 Если (input_value == VK_PIPELINE_STAGE_2_DATA_GRAPH_BIT_ARM)
8137   Возвращает "VK_PIPELINE_STAGE_2_DATA_GRAPH_BIT_ARM"
8138 Если (input_value == VK_PIPELINE_STAGE_2_COPY_INDIRECT_BIT_KHR)
8138   Возвращает "VK_PIPELINE_STAGE_2_COPY_INDIRECT_BIT_KHR"
8139 Если (input_value == VK_PIPELINE_STAGE_2_MEMORY_DECOMPRESSION_BIT_EXT)
8139   Возвращает "VK_PIPELINE_STAGE_2_MEMORY_DECOMPRESSION_BIT_EXT"
8140 Возвращает "Unhandled VkPipelineStageFlagBits2"
```

<a id="sym-1943103"></a>

## string_VkPipelineStageFlags2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8144 · function

```
std::string string_VkPipelineStageFlags2(VkPipelineStageFlags2 input_value)
```

AST · строки 8144–8157

```
8145 Объявляет — std::string ret;
8146 Объявляет — int index = 0;
8147 Цикл с условием — while(input_value)
8148   Если (input_value & 1)
8149     Если ( !ret.empty())
8149       Вызывает ret.append("|")
8150     Вызывает ret.append(string_VkPipelineStageFlagBits2(static_cast<uint64_t>(1ULL << index)))
8152   Операция — ++index
8153   Обновляет input_value операцией >>= с 1
8155 Если (ret.empty())
8155   Вызывает ret.append("VkPipelineStageFlags2(0)")
8156 Возвращает ret
```

<a id="sym-1943104"></a>

## string_VkAccessFlagBits2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8159 · function

```
const char * string_VkAccessFlagBits2(uint64_t input_value)
```

AST · строки 8159–8212

```
8160 Если (input_value == VK_ACCESS_2_NONE)
8160   Возвращает "VK_ACCESS_2_NONE"
8161 Если (input_value == VK_ACCESS_2_INDIRECT_COMMAND_READ_BIT)
8161   Возвращает "VK_ACCESS_2_INDIRECT_COMMAND_READ_BIT"
8162 Если (input_value == VK_ACCESS_2_INDEX_READ_BIT)
8162   Возвращает "VK_ACCESS_2_INDEX_READ_BIT"
8163 Если (input_value == VK_ACCESS_2_VERTEX_ATTRIBUTE_READ_BIT)
8163   Возвращает "VK_ACCESS_2_VERTEX_ATTRIBUTE_READ_BIT"
8164 Если (input_value == VK_ACCESS_2_UNIFORM_READ_BIT)
8164   Возвращает "VK_ACCESS_2_UNIFORM_READ_BIT"
8165 Если (input_value == VK_ACCESS_2_INPUT_ATTACHMENT_READ_BIT)
8165   Возвращает "VK_ACCESS_2_INPUT_ATTACHMENT_READ_BIT"
8166 Если (input_value == VK_ACCESS_2_SHADER_READ_BIT)
8166   Возвращает "VK_ACCESS_2_SHADER_READ_BIT"
8167 Если (input_value == VK_ACCESS_2_SHADER_WRITE_BIT)
8167   Возвращает "VK_ACCESS_2_SHADER_WRITE_BIT"
8168 Если (input_value == VK_ACCESS_2_COLOR_ATTACHMENT_READ_BIT)
8168   Возвращает "VK_ACCESS_2_COLOR_ATTACHMENT_READ_BIT"
8169 Если (input_value == VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT)
8169   Возвращает "VK_ACCESS_2_COLOR_ATTACHMENT_WRITE_BIT"
8170 Если (input_value == VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_READ_BIT)
8170   Возвращает "VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_READ_BIT"
8171 Если (input_value == VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT)
8171   Возвращает "VK_ACCESS_2_DEPTH_STENCIL_ATTACHMENT_WRITE_BIT"
8172 Если (input_value == VK_ACCESS_2_TRANSFER_READ_BIT)
8172   Возвращает "VK_ACCESS_2_TRANSFER_READ_BIT"
8173 Если (input_value == VK_ACCESS_2_TRANSFER_WRITE_BIT)
8173   Возвращает "VK_ACCESS_2_TRANSFER_WRITE_BIT"
8174 Если (input_value == VK_ACCESS_2_HOST_READ_BIT)
8174   Возвращает "VK_ACCESS_2_HOST_READ_BIT"
8175 Если (input_value == VK_ACCESS_2_HOST_WRITE_BIT)
8175   Возвращает "VK_ACCESS_2_HOST_WRITE_BIT"
8176 Если (input_value == VK_ACCESS_2_MEMORY_READ_BIT)
8176   Возвращает "VK_ACCESS_2_MEMORY_READ_BIT"
8177 Если (input_value == VK_ACCESS_2_MEMORY_WRITE_BIT)
8177   Возвращает "VK_ACCESS_2_MEMORY_WRITE_BIT"
8178 Если (input_value == VK_ACCESS_2_SHADER_SAMPLED_READ_BIT)
8178   Возвращает "VK_ACCESS_2_SHADER_SAMPLED_READ_BIT"
8179 Если (input_value == VK_ACCESS_2_SHADER_STORAGE_READ_BIT)
8179   Возвращает "VK_ACCESS_2_SHADER_STORAGE_READ_BIT"
8180 Если (input_value == VK_ACCESS_2_SHADER_STORAGE_WRITE_BIT)
8180   Возвращает "VK_ACCESS_2_SHADER_STORAGE_WRITE_BIT"
8181 Если (input_value == VK_ACCESS_2_VIDEO_DECODE_READ_BIT_KHR)
8181   Возвращает "VK_ACCESS_2_VIDEO_DECODE_READ_BIT_KHR"
8182 Если (input_value == VK_ACCESS_2_VIDEO_DECODE_WRITE_BIT_KHR)
8182   Возвращает "VK_ACCESS_2_VIDEO_DECODE_WRITE_BIT_KHR"
8183 Если (input_value == VK_ACCESS_2_SAMPLER_HEAP_READ_BIT_EXT)
8183   Возвращает "VK_ACCESS_2_SAMPLER_HEAP_READ_BIT_EXT"
8184 Если (input_value == VK_ACCESS_2_RESOURCE_HEAP_READ_BIT_EXT)
8184   Возвращает "VK_ACCESS_2_RESOURCE_HEAP_READ_BIT_EXT"
8185 Если (input_value == VK_ACCESS_2_VIDEO_ENCODE_READ_BIT_KHR)
8185   Возвращает "VK_ACCESS_2_VIDEO_ENCODE_READ_BIT_KHR"
8186 Если (input_value == VK_ACCESS_2_VIDEO_ENCODE_WRITE_BIT_KHR)
8186   Возвращает "VK_ACCESS_2_VIDEO_ENCODE_WRITE_BIT_KHR"
8187 Если (input_value == VK_ACCESS_2_SHADER_TILE_ATTACHMENT_READ_BIT_QCOM)
8187   Возвращает "VK_ACCESS_2_SHADER_TILE_ATTACHMENT_READ_BIT_QCOM"
8188 Если (input_value == VK_ACCESS_2_SHADER_TILE_ATTACHMENT_WRITE_BIT_QCOM)
8188   Возвращает "VK_ACCESS_2_SHADER_TILE_ATTACHMENT_WRITE_BIT_QCOM"
8189 Если (input_value == VK_ACCESS_2_TRANSFORM_FEEDBACK_WRITE_BIT_EXT)
8189   Возвращает "VK_ACCESS_2_TRANSFORM_FEEDBACK_WRITE_BIT_EXT"
8190 Если (input_value == VK_ACCESS_2_TRANSFORM_FEEDBACK_COUNTER_READ_BIT_EXT)
8190   Возвращает "VK_ACCESS_2_TRANSFORM_FEEDBACK_COUNTER_READ_BIT_EXT"
8191 Если (input_value == VK_ACCESS_2_TRANSFORM_FEEDBACK_COUNTER_WRITE_BIT_EXT)
8191   Возвращает "VK_ACCESS_2_TRANSFORM_FEEDBACK_COUNTER_WRITE_BIT_EXT"
8192 Если (input_value == VK_ACCESS_2_CONDITIONAL_RENDERING_READ_BIT_EXT)
8192   Возвращает "VK_ACCESS_2_CONDITIONAL_RENDERING_READ_BIT_EXT"
8193 Если (input_value == VK_ACCESS_2_COMMAND_PREPROCESS_READ_BIT_EXT)
8193   Возвращает "VK_ACCESS_2_COMMAND_PREPROCESS_READ_BIT_EXT"
8194 Если (input_value == VK_ACCESS_2_COMMAND_PREPROCESS_WRITE_BIT_EXT)
8194   Возвращает "VK_ACCESS_2_COMMAND_PREPROCESS_WRITE_BIT_EXT"
8195 Если (input_value == VK_ACCESS_2_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR)
8195   Возвращает "VK_ACCESS_2_FRAGMENT_SHADING_RATE_ATTACHMENT_READ_BIT_KHR"
8196 Если (input_value == VK_ACCESS_2_ACCELERATION_STRUCTURE_READ_BIT_KHR)
8196   Возвращает "VK_ACCESS_2_ACCELERATION_STRUCTURE_READ_BIT_KHR"
8197 Если (input_value == VK_ACCESS_2_ACCELERATION_STRUCTURE_WRITE_BIT_KHR)
8197   Возвращает "VK_ACCESS_2_ACCELERATION_STRUCTURE_WRITE_BIT_KHR"
8198 Если (input_value == VK_ACCESS_2_FRAGMENT_DENSITY_MAP_READ_BIT_EXT)
8198   Возвращает "VK_ACCESS_2_FRAGMENT_DENSITY_MAP_READ_BIT_EXT"
8199 Если (input_value == VK_ACCESS_2_COLOR_ATTACHMENT_READ_NONCOHERENT_BIT_EXT)
8199   Возвращает "VK_ACCESS_2_COLOR_ATTACHMENT_READ_NONCOHERENT_BIT_EXT"
8200 Если (input_value == VK_ACCESS_2_DESCRIPTOR_BUFFER_READ_BIT_EXT)
8200   Возвращает "VK_ACCESS_2_DESCRIPTOR_BUFFER_READ_BIT_EXT"
8201 Если (input_value == VK_ACCESS_2_INVOCATION_MASK_READ_BIT_HUAWEI)
8201   Возвращает "VK_ACCESS_2_INVOCATION_MASK_READ_BIT_HUAWEI"
8202 Если (input_value == VK_ACCESS_2_SHADER_BINDING_TABLE_READ_BIT_KHR)
8202   Возвращает "VK_ACCESS_2_SHADER_BINDING_TABLE_READ_BIT_KHR"
8203 Если (input_value == VK_ACCESS_2_MICROMAP_READ_BIT_EXT)
8203   Возвращает "VK_ACCESS_2_MICROMAP_READ_BIT_EXT"
8204 Если (input_value == VK_ACCESS_2_MICROMAP_WRITE_BIT_EXT)
8204   Возвращает "VK_ACCESS_2_MICROMAP_WRITE_BIT_EXT"
8205 Если (input_value == VK_ACCESS_2_OPTICAL_FLOW_READ_BIT_NV)
8205   Возвращает "VK_ACCESS_2_OPTICAL_FLOW_READ_BIT_NV"
8206 Если (input_value == VK_ACCESS_2_OPTICAL_FLOW_WRITE_BIT_NV)
8206   Возвращает "VK_ACCESS_2_OPTICAL_FLOW_WRITE_BIT_NV"
8207 Если (input_value == VK_ACCESS_2_DATA_GRAPH_READ_BIT_ARM)
8207   Возвращает "VK_ACCESS_2_DATA_GRAPH_READ_BIT_ARM"
8208 Если (input_value == VK_ACCESS_2_DATA_GRAPH_WRITE_BIT_ARM)
8208   Возвращает "VK_ACCESS_2_DATA_GRAPH_WRITE_BIT_ARM"
8209 Если (input_value == VK_ACCESS_2_MEMORY_DECOMPRESSION_READ_BIT_EXT)
8209   Возвращает "VK_ACCESS_2_MEMORY_DECOMPRESSION_READ_BIT_EXT"
8210 Если (input_value == VK_ACCESS_2_MEMORY_DECOMPRESSION_WRITE_BIT_EXT)
8210   Возвращает "VK_ACCESS_2_MEMORY_DECOMPRESSION_WRITE_BIT_EXT"
8211 Возвращает "Unhandled VkAccessFlagBits2"
```

<a id="sym-1943105"></a>

## string_VkAccessFlags2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8215 · function

```
std::string string_VkAccessFlags2(VkAccessFlags2 input_value)
```

AST · строки 8215–8228

```
8216 Объявляет — std::string ret;
8217 Объявляет — int index = 0;
8218 Цикл с условием — while(input_value)
8219   Если (input_value & 1)
8220     Если ( !ret.empty())
8220       Вызывает ret.append("|")
8221     Вызывает ret.append(string_VkAccessFlagBits2(static_cast<uint64_t>(1ULL << index)))
8223   Операция — ++index
8224   Обновляет input_value операцией >>= с 1
8226 Если (ret.empty())
8226   Вызывает ret.append("VkAccessFlags2(0)")
8227 Возвращает ret
```

<a id="sym-1943106"></a>

## string_VkSubmitFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8230 · function

```
const char * string_VkSubmitFlagBits(VkSubmitFlagBits input_value)
```

AST · строки 8230–8237

```
8231 Выбор ветви — switch (input_value)
8232   Ветка VK_SUBMIT_PROTECTED_BIT
8233     Возвращает "VK_SUBMIT_PROTECTED_BIT"
8234   Ветка default
8235     Возвращает "Unhandled VkSubmitFlagBits"
```

<a id="sym-1943107"></a>

## string_VkSubmitFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8240 · function

```
std::string string_VkSubmitFlags(VkSubmitFlags input_value)
```

AST · строки 8240–8253

```
8241 Объявляет — std::string ret;
8242 Объявляет — int index = 0;
8243 Цикл с условием — while(input_value)
8244   Если (input_value & 1)
8245     Если ( !ret.empty())
8245       Вызывает ret.append("|")
8246     Вызывает ret.append(string_VkSubmitFlagBits(static_cast<VkSubmitFlagBits>(1U << index)))
8248   Операция — ++index
8249   Обновляет input_value операцией >>= с 1
8251 Если (ret.empty())
8251   Вызывает ret.append("VkSubmitFlags(0)")
8252 Возвращает ret
```

<a id="sym-1943108"></a>

## string_VkFormatFeatureFlagBits2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8255 · function

```
const char * string_VkFormatFeatureFlagBits2(uint64_t input_value)
```

AST · строки 8255–8311

```
8256 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_BIT)
8256   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_BIT"
8257 Если (input_value == VK_FORMAT_FEATURE_2_STORAGE_IMAGE_BIT)
8257   Возвращает "VK_FORMAT_FEATURE_2_STORAGE_IMAGE_BIT"
8258 Если (input_value == VK_FORMAT_FEATURE_2_STORAGE_IMAGE_ATOMIC_BIT)
8258   Возвращает "VK_FORMAT_FEATURE_2_STORAGE_IMAGE_ATOMIC_BIT"
8259 Если (input_value == VK_FORMAT_FEATURE_2_UNIFORM_TEXEL_BUFFER_BIT)
8259   Возвращает "VK_FORMAT_FEATURE_2_UNIFORM_TEXEL_BUFFER_BIT"
8260 Если (input_value == VK_FORMAT_FEATURE_2_STORAGE_TEXEL_BUFFER_BIT)
8260   Возвращает "VK_FORMAT_FEATURE_2_STORAGE_TEXEL_BUFFER_BIT"
8261 Если (input_value == VK_FORMAT_FEATURE_2_STORAGE_TEXEL_BUFFER_ATOMIC_BIT)
8261   Возвращает "VK_FORMAT_FEATURE_2_STORAGE_TEXEL_BUFFER_ATOMIC_BIT"
8262 Если (input_value == VK_FORMAT_FEATURE_2_VERTEX_BUFFER_BIT)
8262   Возвращает "VK_FORMAT_FEATURE_2_VERTEX_BUFFER_BIT"
8263 Если (input_value == VK_FORMAT_FEATURE_2_COLOR_ATTACHMENT_BIT)
8263   Возвращает "VK_FORMAT_FEATURE_2_COLOR_ATTACHMENT_BIT"
8264 Если (input_value == VK_FORMAT_FEATURE_2_COLOR_ATTACHMENT_BLEND_BIT)
8264   Возвращает "VK_FORMAT_FEATURE_2_COLOR_ATTACHMENT_BLEND_BIT"
8265 Если (input_value == VK_FORMAT_FEATURE_2_DEPTH_STENCIL_ATTACHMENT_BIT)
8265   Возвращает "VK_FORMAT_FEATURE_2_DEPTH_STENCIL_ATTACHMENT_BIT"
8266 Если (input_value == VK_FORMAT_FEATURE_2_BLIT_SRC_BIT)
8266   Возвращает "VK_FORMAT_FEATURE_2_BLIT_SRC_BIT"
8267 Если (input_value == VK_FORMAT_FEATURE_2_BLIT_DST_BIT)
8267   Возвращает "VK_FORMAT_FEATURE_2_BLIT_DST_BIT"
8268 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_FILTER_LINEAR_BIT)
8268   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_FILTER_LINEAR_BIT"
8269 Если (input_value == VK_FORMAT_FEATURE_2_TRANSFER_SRC_BIT)
8269   Возвращает "VK_FORMAT_FEATURE_2_TRANSFER_SRC_BIT"
8270 Если (input_value == VK_FORMAT_FEATURE_2_TRANSFER_DST_BIT)
8270   Возвращает "VK_FORMAT_FEATURE_2_TRANSFER_DST_BIT"
8271 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_FILTER_MINMAX_BIT)
8271   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_FILTER_MINMAX_BIT"
8272 Если (input_value == VK_FORMAT_FEATURE_2_MIDPOINT_CHROMA_SAMPLES_BIT)
8272   Возвращает "VK_FORMAT_FEATURE_2_MIDPOINT_CHROMA_SAMPLES_BIT"
8273 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_LINEAR_FILTER_BIT)
8273   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_LINEAR_FILTER_BIT"
8274 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_SEPARATE_RECONSTRUCTION_FILTER_BIT)
8274   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_SEPARATE_RECONSTRUCTION_FILTER_BIT"
8275 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_BIT)
8275   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_BIT"
8276 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_FORCEABLE_BIT)
8276   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_YCBCR_CONVERSION_CHROMA_RECONSTRUCTION_EXPLICIT_FORCEABLE_BIT"
8277 Если (input_value == VK_FORMAT_FEATURE_2_DISJOINT_BIT)
8277   Возвращает "VK_FORMAT_FEATURE_2_DISJOINT_BIT"
8278 Если (input_value == VK_FORMAT_FEATURE_2_COSITED_CHROMA_SAMPLES_BIT)
8278   Возвращает "VK_FORMAT_FEATURE_2_COSITED_CHROMA_SAMPLES_BIT"
8279 Если (input_value == VK_FORMAT_FEATURE_2_STORAGE_READ_WITHOUT_FORMAT_BIT)
8279   Возвращает "VK_FORMAT_FEATURE_2_STORAGE_READ_WITHOUT_FORMAT_BIT"
8280 Если (input_value == VK_FORMAT_FEATURE_2_STORAGE_WRITE_WITHOUT_FORMAT_BIT)
8280   Возвращает "VK_FORMAT_FEATURE_2_STORAGE_WRITE_WITHOUT_FORMAT_BIT"
8281 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_DEPTH_COMPARISON_BIT)
8281   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_DEPTH_COMPARISON_BIT"
8282 Если (input_value == VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_FILTER_CUBIC_BIT)
8282   Возвращает "VK_FORMAT_FEATURE_2_SAMPLED_IMAGE_FILTER_CUBIC_BIT"
8283 Если (input_value == VK_FORMAT_FEATURE_2_HOST_IMAGE_TRANSFER_BIT)
8283   Возвращает "VK_FORMAT_FEATURE_2_HOST_IMAGE_TRANSFER_BIT"
8284 Если (input_value == VK_FORMAT_FEATURE_2_VIDEO_DECODE_OUTPUT_BIT_KHR)
8284   Возвращает "VK_FORMAT_FEATURE_2_VIDEO_DECODE_OUTPUT_BIT_KHR"
8285 Если (input_value == VK_FORMAT_FEATURE_2_VIDEO_DECODE_DPB_BIT_KHR)
8285   Возвращает "VK_FORMAT_FEATURE_2_VIDEO_DECODE_DPB_BIT_KHR"
8286 Если (input_value == VK_FORMAT_FEATURE_2_ACCELERATION_STRUCTURE_VERTEX_BUFFER_BIT_KHR)
8286   Возвращает "VK_FORMAT_FEATURE_2_ACCELERATION_STRUCTURE_VERTEX_BUFFER_BIT_KHR"
8287 Если (input_value == VK_FORMAT_FEATURE_2_FRAGMENT_DENSITY_MAP_BIT_EXT)
8287   Возвращает "VK_FORMAT_FEATURE_2_FRAGMENT_DENSITY_MAP_BIT_EXT"
8288 Если (input_value == VK_FORMAT_FEATURE_2_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR)
8288   Возвращает "VK_FORMAT_FEATURE_2_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
8289 Если (input_value == VK_FORMAT_FEATURE_2_VIDEO_ENCODE_INPUT_BIT_KHR)
8289   Возвращает "VK_FORMAT_FEATURE_2_VIDEO_ENCODE_INPUT_BIT_KHR"
8290 Если (input_value == VK_FORMAT_FEATURE_2_VIDEO_ENCODE_DPB_BIT_KHR)
8290   Возвращает "VK_FORMAT_FEATURE_2_VIDEO_ENCODE_DPB_BIT_KHR"
8291 Если (input_value == VK_FORMAT_FEATURE_2_ACCELERATION_STRUCTURE_RADIUS_BUFFER_BIT_NV)
8291   Возвращает "VK_FORMAT_FEATURE_2_ACCELERATION_STRUCTURE_RADIUS_BUFFER_BIT_NV"
8292 Если (input_value == VK_FORMAT_FEATURE_2_LINEAR_COLOR_ATTACHMENT_BIT_NV)
8292   Возвращает "VK_FORMAT_FEATURE_2_LINEAR_COLOR_ATTACHMENT_BIT_NV"
8293 Если (input_value == VK_FORMAT_FEATURE_2_WEIGHT_IMAGE_BIT_QCOM)
8293   Возвращает "VK_FORMAT_FEATURE_2_WEIGHT_IMAGE_BIT_QCOM"
8294 Если (input_value == VK_FORMAT_FEATURE_2_WEIGHT_SAMPLED_IMAGE_BIT_QCOM)
8294   Возвращает "VK_FORMAT_FEATURE_2_WEIGHT_SAMPLED_IMAGE_BIT_QCOM"
8295 Если (input_value == VK_FORMAT_FEATURE_2_BLOCK_MATCHING_BIT_QCOM)
8295   Возвращает "VK_FORMAT_FEATURE_2_BLOCK_MATCHING_BIT_QCOM"
8296 Если (input_value == VK_FORMAT_FEATURE_2_BOX_FILTER_SAMPLED_BIT_QCOM)
8296   Возвращает "VK_FORMAT_FEATURE_2_BOX_FILTER_SAMPLED_BIT_QCOM"
8297 Если (input_value == VK_FORMAT_FEATURE_2_TENSOR_SHADER_BIT_ARM)
8297   Возвращает "VK_FORMAT_FEATURE_2_TENSOR_SHADER_BIT_ARM"
8298 Если (input_value == VK_FORMAT_FEATURE_2_TENSOR_IMAGE_ALIASING_BIT_ARM)
8298   Возвращает "VK_FORMAT_FEATURE_2_TENSOR_IMAGE_ALIASING_BIT_ARM"
8299 Если (input_value == VK_FORMAT_FEATURE_2_OPTICAL_FLOW_IMAGE_BIT_NV)
8299   Возвращает "VK_FORMAT_FEATURE_2_OPTICAL_FLOW_IMAGE_BIT_NV"
8300 Если (input_value == VK_FORMAT_FEATURE_2_OPTICAL_FLOW_VECTOR_BIT_NV)
8300   Возвращает "VK_FORMAT_FEATURE_2_OPTICAL_FLOW_VECTOR_BIT_NV"
8301 Если (input_value == VK_FORMAT_FEATURE_2_OPTICAL_FLOW_COST_BIT_NV)
8301   Возвращает "VK_FORMAT_FEATURE_2_OPTICAL_FLOW_COST_BIT_NV"
8302 Если (input_value == VK_FORMAT_FEATURE_2_TENSOR_DATA_GRAPH_BIT_ARM)
8302   Возвращает "VK_FORMAT_FEATURE_2_TENSOR_DATA_GRAPH_BIT_ARM"
8303 Если (input_value == VK_FORMAT_FEATURE_2_COPY_IMAGE_INDIRECT_DST_BIT_KHR)
8303   Возвращает "VK_FORMAT_FEATURE_2_COPY_IMAGE_INDIRECT_DST_BIT_KHR"
8304 Если (input_value == VK_FORMAT_FEATURE_2_VIDEO_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR)
8304   Возвращает "VK_FORMAT_FEATURE_2_VIDEO_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR"
8305 Если (input_value == VK_FORMAT_FEATURE_2_VIDEO_ENCODE_EMPHASIS_MAP_BIT_KHR)
8305   Возвращает "VK_FORMAT_FEATURE_2_VIDEO_ENCODE_EMPHASIS_MAP_BIT_KHR"
8306 Если (input_value == VK_FORMAT_FEATURE_2_DEPTH_COPY_ON_COMPUTE_QUEUE_BIT_KHR)
8306   Возвращает "VK_FORMAT_FEATURE_2_DEPTH_COPY_ON_COMPUTE_QUEUE_BIT_KHR"
8307 Если (input_value == VK_FORMAT_FEATURE_2_DEPTH_COPY_ON_TRANSFER_QUEUE_BIT_KHR)
8307   Возвращает "VK_FORMAT_FEATURE_2_DEPTH_COPY_ON_TRANSFER_QUEUE_BIT_KHR"
8308 Если (input_value == VK_FORMAT_FEATURE_2_STENCIL_COPY_ON_COMPUTE_QUEUE_BIT_KHR)
8308   Возвращает "VK_FORMAT_FEATURE_2_STENCIL_COPY_ON_COMPUTE_QUEUE_BIT_KHR"
8309 Если (input_value == VK_FORMAT_FEATURE_2_STENCIL_COPY_ON_TRANSFER_QUEUE_BIT_KHR)
8309   Возвращает "VK_FORMAT_FEATURE_2_STENCIL_COPY_ON_TRANSFER_QUEUE_BIT_KHR"
8310 Возвращает "Unhandled VkFormatFeatureFlagBits2"
```

<a id="sym-1943109"></a>

## string_VkFormatFeatureFlags2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8314 · function

```
std::string string_VkFormatFeatureFlags2(VkFormatFeatureFlags2 input_value)
```

AST · строки 8314–8327

```
8315 Объявляет — std::string ret;
8316 Объявляет — int index = 0;
8317 Цикл с условием — while(input_value)
8318   Если (input_value & 1)
8319     Если ( !ret.empty())
8319       Вызывает ret.append("|")
8320     Вызывает ret.append(string_VkFormatFeatureFlagBits2(static_cast<uint64_t>(1ULL << index)))
8322   Операция — ++index
8323   Обновляет input_value операцией >>= с 1
8325 Если (ret.empty())
8325   Вызывает ret.append("VkFormatFeatureFlags2(0)")
8326 Возвращает ret
```

<a id="sym-1943110"></a>

## string_VkPipelineCreationFeedbackFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8329 · function

```
const char * string_VkPipelineCreationFeedbackFlagBits(VkPipelineCreationFeedbackFlagBits input_value)
```

AST · строки 8329–8340

```
8330 Выбор ветви — switch (input_value)
8331   Ветка VK_PIPELINE_CREATION_FEEDBACK_VALID_BIT
8332     Возвращает "VK_PIPELINE_CREATION_FEEDBACK_VALID_BIT"
8333   Ветка VK_PIPELINE_CREATION_FEEDBACK_APPLICATION_PIPELINE_CACHE_HIT_BIT
8334     Возвращает "VK_PIPELINE_CREATION_FEEDBACK_APPLICATION_PIPELINE_CACHE_HIT_BIT"
8335   Ветка VK_PIPELINE_CREATION_FEEDBACK_BASE_PIPELINE_ACCELERATION_BIT
8336     Возвращает "VK_PIPELINE_CREATION_FEEDBACK_BASE_PIPELINE_ACCELERATION_BIT"
8337   Ветка default
8338     Возвращает "Unhandled VkPipelineCreationFeedbackFlagBits"
```

<a id="sym-1943111"></a>

## string_VkPipelineCreationFeedbackFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8343 · function

```
std::string string_VkPipelineCreationFeedbackFlags(VkPipelineCreationFeedbackFlags input_value)
```

AST · строки 8343–8356

```
8344 Объявляет — std::string ret;
8345 Объявляет — int index = 0;
8346 Цикл с условием — while(input_value)
8347   Если (input_value & 1)
8348     Если ( !ret.empty())
8348       Вызывает ret.append("|")
8349     Вызывает ret.append(string_VkPipelineCreationFeedbackFlagBits(static_cast<VkPipelineCreationFeedbackFlagBits>(1U << index)))
8351   Операция — ++index
8352   Обновляет input_value операцией >>= с 1
8354 Если (ret.empty())
8354   Вызывает ret.append("VkPipelineCreationFeedbackFlags(0)")
8355 Возвращает ret
```

<a id="sym-1943112"></a>

## string_VkRenderingFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8358 · function

```
const char * string_VkRenderingFlagBits(VkRenderingFlagBits input_value)
```

AST · строки 8358–8381

```
8359 Выбор ветви — switch (input_value)
8360   Ветка VK_RENDERING_CONTENTS_SECONDARY_COMMAND_BUFFERS_BIT
8361     Возвращает "VK_RENDERING_CONTENTS_SECONDARY_COMMAND_BUFFERS_BIT"
8362   Ветка VK_RENDERING_SUSPENDING_BIT
8363     Возвращает "VK_RENDERING_SUSPENDING_BIT"
8364   Ветка VK_RENDERING_RESUMING_BIT
8365     Возвращает "VK_RENDERING_RESUMING_BIT"
8366   Ветка VK_RENDERING_ENABLE_LEGACY_DITHERING_BIT_EXT
8367     Возвращает "VK_RENDERING_ENABLE_LEGACY_DITHERING_BIT_EXT"
8368   Ветка VK_RENDERING_CONTENTS_INLINE_BIT_KHR
8369     Возвращает "VK_RENDERING_CONTENTS_INLINE_BIT_KHR"
8370   Ветка VK_RENDERING_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE
8371     Возвращает "VK_RENDERING_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE"
8372   Ветка VK_RENDERING_FRAGMENT_REGION_BIT_EXT
8373     Возвращает "VK_RENDERING_FRAGMENT_REGION_BIT_EXT"
8374   Ветка VK_RENDERING_CUSTOM_RESOLVE_BIT_EXT
8375     Возвращает "VK_RENDERING_CUSTOM_RESOLVE_BIT_EXT"
8376   Ветка VK_RENDERING_LOCAL_READ_CONCURRENT_ACCESS_CONTROL_BIT_KHR
8377     Возвращает "VK_RENDERING_LOCAL_READ_CONCURRENT_ACCESS_CONTROL_BIT_KHR"
8378   Ветка default
8379     Возвращает "Unhandled VkRenderingFlagBits"
```

<a id="sym-1943113"></a>

## string_VkRenderingFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8384 · function

```
std::string string_VkRenderingFlags(VkRenderingFlags input_value)
```

AST · строки 8384–8397

```
8385 Объявляет — std::string ret;
8386 Объявляет — int index = 0;
8387 Цикл с условием — while(input_value)
8388   Если (input_value & 1)
8389     Если ( !ret.empty())
8389       Вызывает ret.append("|")
8390     Вызывает ret.append(string_VkRenderingFlagBits(static_cast<VkRenderingFlagBits>(1U << index)))
8392   Операция — ++index
8393   Обновляет input_value операцией >>= с 1
8395 Если (ret.empty())
8395   Вызывает ret.append("VkRenderingFlags(0)")
8396 Возвращает ret
```

<a id="sym-1943114"></a>

## string_VkMemoryUnmapFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8399 · function

```
const char * string_VkMemoryUnmapFlagBits(VkMemoryUnmapFlagBits input_value)
```

AST · строки 8399–8406

```
8400 Выбор ветви — switch (input_value)
8401   Ветка VK_MEMORY_UNMAP_RESERVE_BIT_EXT
8402     Возвращает "VK_MEMORY_UNMAP_RESERVE_BIT_EXT"
8403   Ветка default
8404     Возвращает "Unhandled VkMemoryUnmapFlagBits"
```

<a id="sym-1943115"></a>

## string_VkMemoryUnmapFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8409 · function

```
std::string string_VkMemoryUnmapFlags(VkMemoryUnmapFlags input_value)
```

AST · строки 8409–8422

```
8410 Объявляет — std::string ret;
8411 Объявляет — int index = 0;
8412 Цикл с условием — while(input_value)
8413   Если (input_value & 1)
8414     Если ( !ret.empty())
8414       Вызывает ret.append("|")
8415     Вызывает ret.append(string_VkMemoryUnmapFlagBits(static_cast<VkMemoryUnmapFlagBits>(1U << index)))
8417   Операция — ++index
8418   Обновляет input_value операцией >>= с 1
8420 Если (ret.empty())
8420   Вызывает ret.append("VkMemoryUnmapFlags(0)")
8421 Возвращает ret
```

<a id="sym-1943116"></a>

## string_VkBufferUsageFlagBits2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8424 · function

```
const char * string_VkBufferUsageFlagBits2(uint64_t input_value)
```

AST · строки 8424–8462

```
8425 Если (input_value == VK_BUFFER_USAGE_2_TRANSFER_SRC_BIT)
8425   Возвращает "VK_BUFFER_USAGE_2_TRANSFER_SRC_BIT"
8426 Если (input_value == VK_BUFFER_USAGE_2_TRANSFER_DST_BIT)
8426   Возвращает "VK_BUFFER_USAGE_2_TRANSFER_DST_BIT"
8427 Если (input_value == VK_BUFFER_USAGE_2_UNIFORM_TEXEL_BUFFER_BIT)
8427   Возвращает "VK_BUFFER_USAGE_2_UNIFORM_TEXEL_BUFFER_BIT"
8428 Если (input_value == VK_BUFFER_USAGE_2_STORAGE_TEXEL_BUFFER_BIT)
8428   Возвращает "VK_BUFFER_USAGE_2_STORAGE_TEXEL_BUFFER_BIT"
8429 Если (input_value == VK_BUFFER_USAGE_2_UNIFORM_BUFFER_BIT)
8429   Возвращает "VK_BUFFER_USAGE_2_UNIFORM_BUFFER_BIT"
8430 Если (input_value == VK_BUFFER_USAGE_2_STORAGE_BUFFER_BIT)
8430   Возвращает "VK_BUFFER_USAGE_2_STORAGE_BUFFER_BIT"
8431 Если (input_value == VK_BUFFER_USAGE_2_INDEX_BUFFER_BIT)
8431   Возвращает "VK_BUFFER_USAGE_2_INDEX_BUFFER_BIT"
8432 Если (input_value == VK_BUFFER_USAGE_2_VERTEX_BUFFER_BIT)
8432   Возвращает "VK_BUFFER_USAGE_2_VERTEX_BUFFER_BIT"
8433 Если (input_value == VK_BUFFER_USAGE_2_INDIRECT_BUFFER_BIT)
8433   Возвращает "VK_BUFFER_USAGE_2_INDIRECT_BUFFER_BIT"
8434 Если (input_value == VK_BUFFER_USAGE_2_SHADER_DEVICE_ADDRESS_BIT)
8434   Возвращает "VK_BUFFER_USAGE_2_SHADER_DEVICE_ADDRESS_BIT"
8435 Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
8436   Если (input_value == VK_BUFFER_USAGE_2_EXECUTION_GRAPH_SCRATCH_BIT_AMDX)
8436     Возвращает "VK_BUFFER_USAGE_2_EXECUTION_GRAPH_SCRATCH_BIT_AMDX"
8438 Если (input_value == VK_BUFFER_USAGE_2_DESCRIPTOR_HEAP_BIT_EXT)
8438   Возвращает "VK_BUFFER_USAGE_2_DESCRIPTOR_HEAP_BIT_EXT"
8439 Если (input_value == VK_BUFFER_USAGE_2_CONDITIONAL_RENDERING_BIT_EXT)
8439   Возвращает "VK_BUFFER_USAGE_2_CONDITIONAL_RENDERING_BIT_EXT"
8440 Если (input_value == VK_BUFFER_USAGE_2_SHADER_BINDING_TABLE_BIT_KHR)
8440   Возвращает "VK_BUFFER_USAGE_2_SHADER_BINDING_TABLE_BIT_KHR"
8441 Если (input_value == VK_BUFFER_USAGE_2_TRANSFORM_FEEDBACK_BUFFER_BIT_EXT)
8441   Возвращает "VK_BUFFER_USAGE_2_TRANSFORM_FEEDBACK_BUFFER_BIT_EXT"
8442 Если (input_value == VK_BUFFER_USAGE_2_TRANSFORM_FEEDBACK_COUNTER_BUFFER_BIT_EXT)
8442   Возвращает "VK_BUFFER_USAGE_2_TRANSFORM_FEEDBACK_COUNTER_BUFFER_BIT_EXT"
8443 Если (input_value == VK_BUFFER_USAGE_2_VIDEO_DECODE_SRC_BIT_KHR)
8443   Возвращает "VK_BUFFER_USAGE_2_VIDEO_DECODE_SRC_BIT_KHR"
8444 Если (input_value == VK_BUFFER_USAGE_2_VIDEO_DECODE_DST_BIT_KHR)
8444   Возвращает "VK_BUFFER_USAGE_2_VIDEO_DECODE_DST_BIT_KHR"
8445 Если (input_value == VK_BUFFER_USAGE_2_VIDEO_ENCODE_DST_BIT_KHR)
8445   Возвращает "VK_BUFFER_USAGE_2_VIDEO_ENCODE_DST_BIT_KHR"
8446 Если (input_value == VK_BUFFER_USAGE_2_VIDEO_ENCODE_SRC_BIT_KHR)
8446   Возвращает "VK_BUFFER_USAGE_2_VIDEO_ENCODE_SRC_BIT_KHR"
8447 Если (input_value == VK_BUFFER_USAGE_2_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR)
8447   Возвращает "VK_BUFFER_USAGE_2_ACCELERATION_STRUCTURE_BUILD_INPUT_READ_ONLY_BIT_KHR"
8448 Если (input_value == VK_BUFFER_USAGE_2_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR)
8448   Возвращает "VK_BUFFER_USAGE_2_ACCELERATION_STRUCTURE_STORAGE_BIT_KHR"
8449 Если (input_value == VK_BUFFER_USAGE_2_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT)
8449   Возвращает "VK_BUFFER_USAGE_2_SAMPLER_DESCRIPTOR_BUFFER_BIT_EXT"
8450 Если (input_value == VK_BUFFER_USAGE_2_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT)
8450   Возвращает "VK_BUFFER_USAGE_2_RESOURCE_DESCRIPTOR_BUFFER_BIT_EXT"
8451 Если (input_value == VK_BUFFER_USAGE_2_PUSH_DESCRIPTORS_DESCRIPTOR_BUFFER_BIT_EXT)
8451   Возвращает "VK_BUFFER_USAGE_2_PUSH_DESCRIPTORS_DESCRIPTOR_BUFFER_BIT_EXT"
8452 Если (input_value == VK_BUFFER_USAGE_2_MICROMAP_BUILD_INPUT_READ_ONLY_BIT_EXT)
8452   Возвращает "VK_BUFFER_USAGE_2_MICROMAP_BUILD_INPUT_READ_ONLY_BIT_EXT"
8453 Если (input_value == VK_BUFFER_USAGE_2_MICROMAP_STORAGE_BIT_EXT)
8453   Возвращает "VK_BUFFER_USAGE_2_MICROMAP_STORAGE_BIT_EXT"
8454 Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
8455   Если (input_value == VK_BUFFER_USAGE_2_COMPRESSED_DATA_DGF1_BIT_AMDX)
8455     Возвращает "VK_BUFFER_USAGE_2_COMPRESSED_DATA_DGF1_BIT_AMDX"
8457 Если (input_value == VK_BUFFER_USAGE_2_DATA_GRAPH_FOREIGN_DESCRIPTOR_BIT_ARM)
8457   Возвращает "VK_BUFFER_USAGE_2_DATA_GRAPH_FOREIGN_DESCRIPTOR_BIT_ARM"
8458 Если (input_value == VK_BUFFER_USAGE_2_TILE_MEMORY_BIT_QCOM)
8458   Возвращает "VK_BUFFER_USAGE_2_TILE_MEMORY_BIT_QCOM"
8459 Если (input_value == VK_BUFFER_USAGE_2_MEMORY_DECOMPRESSION_BIT_EXT)
8459   Возвращает "VK_BUFFER_USAGE_2_MEMORY_DECOMPRESSION_BIT_EXT"
8460 Если (input_value == VK_BUFFER_USAGE_2_PREPROCESS_BUFFER_BIT_EXT)
8460   Возвращает "VK_BUFFER_USAGE_2_PREPROCESS_BUFFER_BIT_EXT"
8461 Возвращает "Unhandled VkBufferUsageFlagBits2"
```

<a id="sym-1943117"></a>

## string_VkBufferUsageFlags2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8465 · function

```
std::string string_VkBufferUsageFlags2(VkBufferUsageFlags2 input_value)
```

AST · строки 8465–8478

```
8466 Объявляет — std::string ret;
8467 Объявляет — int index = 0;
8468 Цикл с условием — while(input_value)
8469   Если (input_value & 1)
8470     Если ( !ret.empty())
8470       Вызывает ret.append("|")
8471     Вызывает ret.append(string_VkBufferUsageFlagBits2(static_cast<uint64_t>(1ULL << index)))
8473   Операция — ++index
8474   Обновляет input_value операцией >>= с 1
8476 Если (ret.empty())
8476   Вызывает ret.append("VkBufferUsageFlags2(0)")
8477 Возвращает ret
```

<a id="sym-1943118"></a>

## string_VkHostImageCopyFlagBits

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8480 · function

```
const char * string_VkHostImageCopyFlagBits(VkHostImageCopyFlagBits input_value)
```

AST · строки 8480–8487

```
8481 Выбор ветви — switch (input_value)
8482   Ветка VK_HOST_IMAGE_COPY_MEMCPY_BIT
8483     Возвращает "VK_HOST_IMAGE_COPY_MEMCPY_BIT"
8484   Ветка default
8485     Возвращает "Unhandled VkHostImageCopyFlagBits"
```

<a id="sym-1943119"></a>

## string_VkHostImageCopyFlags

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8490 · function

```
std::string string_VkHostImageCopyFlags(VkHostImageCopyFlags input_value)
```

AST · строки 8490–8503

```
8491 Объявляет — std::string ret;
8492 Объявляет — int index = 0;
8493 Цикл с условием — while(input_value)
8494   Если (input_value & 1)
8495     Если ( !ret.empty())
8495       Вызывает ret.append("|")
8496     Вызывает ret.append(string_VkHostImageCopyFlagBits(static_cast<VkHostImageCopyFlagBits>(1U << index)))
8498   Операция — ++index
8499   Обновляет input_value операцией >>= с 1
8501 Если (ret.empty())
8501   Вызывает ret.append("VkHostImageCopyFlags(0)")
8502 Возвращает ret
```

<a id="sym-1943120"></a>

## string_VkPipelineCreateFlagBits2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8505 · function

```
const char * string_VkPipelineCreateFlagBits2(uint64_t input_value)
```

AST · строки 8505–8549

```
8506 Если (input_value == VK_PIPELINE_CREATE_2_DISABLE_OPTIMIZATION_BIT)
8506   Возвращает "VK_PIPELINE_CREATE_2_DISABLE_OPTIMIZATION_BIT"
8507 Если (input_value == VK_PIPELINE_CREATE_2_ALLOW_DERIVATIVES_BIT)
8507   Возвращает "VK_PIPELINE_CREATE_2_ALLOW_DERIVATIVES_BIT"
8508 Если (input_value == VK_PIPELINE_CREATE_2_DERIVATIVE_BIT)
8508   Возвращает "VK_PIPELINE_CREATE_2_DERIVATIVE_BIT"
8509 Если (input_value == VK_PIPELINE_CREATE_2_VIEW_INDEX_FROM_DEVICE_INDEX_BIT)
8509   Возвращает "VK_PIPELINE_CREATE_2_VIEW_INDEX_FROM_DEVICE_INDEX_BIT"
8510 Если (input_value == VK_PIPELINE_CREATE_2_DISPATCH_BASE_BIT)
8510   Возвращает "VK_PIPELINE_CREATE_2_DISPATCH_BASE_BIT"
8511 Если (input_value == VK_PIPELINE_CREATE_2_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT)
8511   Возвращает "VK_PIPELINE_CREATE_2_FAIL_ON_PIPELINE_COMPILE_REQUIRED_BIT"
8512 Если (input_value == VK_PIPELINE_CREATE_2_EARLY_RETURN_ON_FAILURE_BIT)
8512   Возвращает "VK_PIPELINE_CREATE_2_EARLY_RETURN_ON_FAILURE_BIT"
8513 Если (input_value == VK_PIPELINE_CREATE_2_NO_PROTECTED_ACCESS_BIT)
8513   Возвращает "VK_PIPELINE_CREATE_2_NO_PROTECTED_ACCESS_BIT"
8514 Если (input_value == VK_PIPELINE_CREATE_2_PROTECTED_ACCESS_ONLY_BIT)
8514   Возвращает "VK_PIPELINE_CREATE_2_PROTECTED_ACCESS_ONLY_BIT"
8515 Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
8516   Если (input_value == VK_PIPELINE_CREATE_2_EXECUTION_GRAPH_BIT_AMDX)
8516     Возвращает "VK_PIPELINE_CREATE_2_EXECUTION_GRAPH_BIT_AMDX"
8518 Если (input_value == VK_PIPELINE_CREATE_2_DESCRIPTOR_HEAP_BIT_EXT)
8518   Возвращает "VK_PIPELINE_CREATE_2_DESCRIPTOR_HEAP_BIT_EXT"
8519 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_SPHERES_AND_LINEAR_SWEPT_SPHERES_BIT_NV)
8519   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_SPHERES_AND_LINEAR_SWEPT_SPHERES_BIT_NV"
8520 Если (input_value == VK_PIPELINE_CREATE_2_ENABLE_LEGACY_DITHERING_BIT_EXT)
8520   Возвращает "VK_PIPELINE_CREATE_2_ENABLE_LEGACY_DITHERING_BIT_EXT"
8521 Если (input_value == VK_PIPELINE_CREATE_2_DEFER_COMPILE_BIT_NV)
8521   Возвращает "VK_PIPELINE_CREATE_2_DEFER_COMPILE_BIT_NV"
8522 Если (input_value == VK_PIPELINE_CREATE_2_CAPTURE_STATISTICS_BIT_KHR)
8522   Возвращает "VK_PIPELINE_CREATE_2_CAPTURE_STATISTICS_BIT_KHR"
8523 Если (input_value == VK_PIPELINE_CREATE_2_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR)
8523   Возвращает "VK_PIPELINE_CREATE_2_CAPTURE_INTERNAL_REPRESENTATIONS_BIT_KHR"
8524 Если (input_value == VK_PIPELINE_CREATE_2_LINK_TIME_OPTIMIZATION_BIT_EXT)
8524   Возвращает "VK_PIPELINE_CREATE_2_LINK_TIME_OPTIMIZATION_BIT_EXT"
8525 Если (input_value == VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT)
8525   Возвращает "VK_PIPELINE_CREATE_2_RETAIN_LINK_TIME_OPTIMIZATION_INFO_BIT_EXT"
8526 Если (input_value == VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR)
8526   Возвращает "VK_PIPELINE_CREATE_2_LIBRARY_BIT_KHR"
8527 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_SKIP_TRIANGLES_BIT_KHR)
8527   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_SKIP_TRIANGLES_BIT_KHR"
8528 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_SKIP_AABBS_BIT_KHR)
8528   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_SKIP_AABBS_BIT_KHR"
8529 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_ANY_HIT_SHADERS_BIT_KHR)
8529   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_ANY_HIT_SHADERS_BIT_KHR"
8530 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_CLOSEST_HIT_SHADERS_BIT_KHR)
8530   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_CLOSEST_HIT_SHADERS_BIT_KHR"
8531 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_MISS_SHADERS_BIT_KHR)
8531   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_MISS_SHADERS_BIT_KHR"
8532 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_INTERSECTION_SHADERS_BIT_KHR)
8532   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_NO_NULL_INTERSECTION_SHADERS_BIT_KHR"
8533 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_SHADER_GROUP_HANDLE_CAPTURE_REPLAY_BIT_KHR)
8533   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_SHADER_GROUP_HANDLE_CAPTURE_REPLAY_BIT_KHR"
8534 Если (input_value == VK_PIPELINE_CREATE_2_INDIRECT_BINDABLE_BIT_NV)
8534   Возвращает "VK_PIPELINE_CREATE_2_INDIRECT_BINDABLE_BIT_NV"
8535 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_MOTION_BIT_NV)
8535   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_ALLOW_MOTION_BIT_NV"
8536 Если (input_value == VK_PIPELINE_CREATE_2_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR)
8536   Возвращает "VK_PIPELINE_CREATE_2_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_KHR"
8537 Если (input_value == VK_PIPELINE_CREATE_2_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT)
8537   Возвращает "VK_PIPELINE_CREATE_2_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT"
8538 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_OPACITY_MICROMAP_BIT_EXT)
8538   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_OPACITY_MICROMAP_BIT_EXT"
8539 Если (input_value == VK_PIPELINE_CREATE_2_COLOR_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT)
8539   Возвращает "VK_PIPELINE_CREATE_2_COLOR_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT"
8540 Если (input_value == VK_PIPELINE_CREATE_2_DEPTH_STENCIL_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT)
8540   Возвращает "VK_PIPELINE_CREATE_2_DEPTH_STENCIL_ATTACHMENT_FEEDBACK_LOOP_BIT_EXT"
8541 Если (input_value == VK_PIPELINE_CREATE_2_RAY_TRACING_DISPLACEMENT_MICROMAP_BIT_NV)
8541   Возвращает "VK_PIPELINE_CREATE_2_RAY_TRACING_DISPLACEMENT_MICROMAP_BIT_NV"
8542 Если (input_value == VK_PIPELINE_CREATE_2_DESCRIPTOR_BUFFER_BIT_EXT)
8542   Возвращает "VK_PIPELINE_CREATE_2_DESCRIPTOR_BUFFER_BIT_EXT"
8543 Если (input_value == VK_PIPELINE_CREATE_2_DISALLOW_OPACITY_MICROMAP_BIT_ARM)
8543   Возвращает "VK_PIPELINE_CREATE_2_DISALLOW_OPACITY_MICROMAP_BIT_ARM"
8544 Если (input_value == VK_PIPELINE_CREATE_2_CAPTURE_DATA_BIT_KHR)
8544   Возвращает "VK_PIPELINE_CREATE_2_CAPTURE_DATA_BIT_KHR"
8545 Если (input_value == VK_PIPELINE_CREATE_2_INDIRECT_BINDABLE_BIT_EXT)
8545   Возвращает "VK_PIPELINE_CREATE_2_INDIRECT_BINDABLE_BIT_EXT"
8546 Если (input_value == VK_PIPELINE_CREATE_2_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE)
8546   Возвращает "VK_PIPELINE_CREATE_2_PER_LAYER_FRAGMENT_DENSITY_BIT_VALVE"
8547 Если (input_value == VK_PIPELINE_CREATE_2_64_BIT_INDEXING_BIT_EXT)
8547   Возвращает "VK_PIPELINE_CREATE_2_64_BIT_INDEXING_BIT_EXT"
8548 Возвращает "Unhandled VkPipelineCreateFlagBits2"
```

<a id="sym-1943121"></a>

## string_VkPipelineCreateFlags2

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8552 · function

```
std::string string_VkPipelineCreateFlags2(VkPipelineCreateFlags2 input_value)
```

AST · строки 8552–8565

```
8553 Объявляет — std::string ret;
8554 Объявляет — int index = 0;
8555 Цикл с условием — while(input_value)
8556   Если (input_value & 1)
8557     Если ( !ret.empty())
8557       Вызывает ret.append("|")
8558     Вызывает ret.append(string_VkPipelineCreateFlagBits2(static_cast<uint64_t>(1ULL << index)))
8560   Операция — ++index
8561   Обновляет input_value операцией >>= с 1
8563 Если (ret.empty())
8563   Вызывает ret.append("VkPipelineCreateFlags2(0)")
8564 Возвращает ret
```

<a id="sym-1943122"></a>

## string_VkSurfaceTransformFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8567 · function

```
const char * string_VkSurfaceTransformFlagBitsKHR(VkSurfaceTransformFlagBitsKHR input_value)
```

AST · строки 8567–8590

```
8568 Выбор ветви — switch (input_value)
8569   Ветка VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR
8570     Возвращает "VK_SURFACE_TRANSFORM_IDENTITY_BIT_KHR"
8571   Ветка VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR
8572     Возвращает "VK_SURFACE_TRANSFORM_ROTATE_90_BIT_KHR"
8573   Ветка VK_SURFACE_TRANSFORM_ROTATE_180_BIT_KHR
8574     Возвращает "VK_SURFACE_TRANSFORM_ROTATE_180_BIT_KHR"
8575   Ветка VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR
8576     Возвращает "VK_SURFACE_TRANSFORM_ROTATE_270_BIT_KHR"
8577   Ветка VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_BIT_KHR
8578     Возвращает "VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_BIT_KHR"
8579   Ветка VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_90_BIT_KHR
8580     Возвращает "VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_90_BIT_KHR"
8581   Ветка VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_180_BIT_KHR
8582     Возвращает "VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_180_BIT_KHR"
8583   Ветка VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_270_BIT_KHR
8584     Возвращает "VK_SURFACE_TRANSFORM_HORIZONTAL_MIRROR_ROTATE_270_BIT_KHR"
8585   Ветка VK_SURFACE_TRANSFORM_INHERIT_BIT_KHR
8586     Возвращает "VK_SURFACE_TRANSFORM_INHERIT_BIT_KHR"
8587   Ветка default
8588     Возвращает "Unhandled VkSurfaceTransformFlagBitsKHR"
```

<a id="sym-1943123"></a>

## string_VkSurfaceTransformFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8593 · function

```
std::string string_VkSurfaceTransformFlagsKHR(VkSurfaceTransformFlagsKHR input_value)
```

AST · строки 8593–8606

```
8594 Объявляет — std::string ret;
8595 Объявляет — int index = 0;
8596 Цикл с условием — while(input_value)
8597   Если (input_value & 1)
8598     Если ( !ret.empty())
8598       Вызывает ret.append("|")
8599     Вызывает ret.append(string_VkSurfaceTransformFlagBitsKHR(static_cast<VkSurfaceTransformFlagBitsKHR>(1U << index)))
8601   Операция — ++index
8602   Обновляет input_value операцией >>= с 1
8604 Если (ret.empty())
8604   Вызывает ret.append("VkSurfaceTransformFlagsKHR(0)")
8605 Возвращает ret
```

<a id="sym-1943124"></a>

## string_VkCompositeAlphaFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8608 · function

```
const char * string_VkCompositeAlphaFlagBitsKHR(VkCompositeAlphaFlagBitsKHR input_value)
```

AST · строки 8608–8621

```
8609 Выбор ветви — switch (input_value)
8610   Ветка VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR
8611     Возвращает "VK_COMPOSITE_ALPHA_OPAQUE_BIT_KHR"
8612   Ветка VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR
8613     Возвращает "VK_COMPOSITE_ALPHA_PRE_MULTIPLIED_BIT_KHR"
8614   Ветка VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR
8615     Возвращает "VK_COMPOSITE_ALPHA_POST_MULTIPLIED_BIT_KHR"
8616   Ветка VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR
8617     Возвращает "VK_COMPOSITE_ALPHA_INHERIT_BIT_KHR"
8618   Ветка default
8619     Возвращает "Unhandled VkCompositeAlphaFlagBitsKHR"
```

<a id="sym-1943125"></a>

## string_VkCompositeAlphaFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8624 · function

```
std::string string_VkCompositeAlphaFlagsKHR(VkCompositeAlphaFlagsKHR input_value)
```

AST · строки 8624–8637

```
8625 Объявляет — std::string ret;
8626 Объявляет — int index = 0;
8627 Цикл с условием — while(input_value)
8628   Если (input_value & 1)
8629     Если ( !ret.empty())
8629       Вызывает ret.append("|")
8630     Вызывает ret.append(string_VkCompositeAlphaFlagBitsKHR(static_cast<VkCompositeAlphaFlagBitsKHR>(1U << index)))
8632   Операция — ++index
8633   Обновляет input_value операцией >>= с 1
8635 Если (ret.empty())
8635   Вызывает ret.append("VkCompositeAlphaFlagsKHR(0)")
8636 Возвращает ret
```

<a id="sym-1943126"></a>

## string_VkSwapchainCreateFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8639 · function

```
const char * string_VkSwapchainCreateFlagBitsKHR(VkSwapchainCreateFlagBitsKHR input_value)
```

AST · строки 8639–8658

```
8640 Выбор ветви — switch (input_value)
8641   Ветка VK_SWAPCHAIN_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT_KHR
8642     Возвращает "VK_SWAPCHAIN_CREATE_SPLIT_INSTANCE_BIND_REGIONS_BIT_KHR"
8643   Ветка VK_SWAPCHAIN_CREATE_PROTECTED_BIT_KHR
8644     Возвращает "VK_SWAPCHAIN_CREATE_PROTECTED_BIT_KHR"
8645   Ветка VK_SWAPCHAIN_CREATE_MUTABLE_FORMAT_BIT_KHR
8646     Возвращает "VK_SWAPCHAIN_CREATE_MUTABLE_FORMAT_BIT_KHR"
8647   Ветка VK_SWAPCHAIN_CREATE_PRESENT_TIMING_BIT_EXT
8648     Возвращает "VK_SWAPCHAIN_CREATE_PRESENT_TIMING_BIT_EXT"
8649   Ветка VK_SWAPCHAIN_CREATE_PRESENT_ID_2_BIT_KHR
8650     Возвращает "VK_SWAPCHAIN_CREATE_PRESENT_ID_2_BIT_KHR"
8651   Ветка VK_SWAPCHAIN_CREATE_PRESENT_WAIT_2_BIT_KHR
8652     Возвращает "VK_SWAPCHAIN_CREATE_PRESENT_WAIT_2_BIT_KHR"
8653   Ветка VK_SWAPCHAIN_CREATE_DEFERRED_MEMORY_ALLOCATION_BIT_KHR
8654     Возвращает "VK_SWAPCHAIN_CREATE_DEFERRED_MEMORY_ALLOCATION_BIT_KHR"
8655   Ветка default
8656     Возвращает "Unhandled VkSwapchainCreateFlagBitsKHR"
```

<a id="sym-1943127"></a>

## string_VkSwapchainCreateFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8661 · function

```
std::string string_VkSwapchainCreateFlagsKHR(VkSwapchainCreateFlagsKHR input_value)
```

AST · строки 8661–8674

```
8662 Объявляет — std::string ret;
8663 Объявляет — int index = 0;
8664 Цикл с условием — while(input_value)
8665   Если (input_value & 1)
8666     Если ( !ret.empty())
8666       Вызывает ret.append("|")
8667     Вызывает ret.append(string_VkSwapchainCreateFlagBitsKHR(static_cast<VkSwapchainCreateFlagBitsKHR>(1U << index)))
8669   Операция — ++index
8670   Обновляет input_value операцией >>= с 1
8672 Если (ret.empty())
8672   Вызывает ret.append("VkSwapchainCreateFlagsKHR(0)")
8673 Возвращает ret
```

<a id="sym-1943128"></a>

## string_VkDeviceGroupPresentModeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8676 · function

```
const char * string_VkDeviceGroupPresentModeFlagBitsKHR(VkDeviceGroupPresentModeFlagBitsKHR input_value)
```

AST · строки 8676–8689

```
8677 Выбор ветви — switch (input_value)
8678   Ветка VK_DEVICE_GROUP_PRESENT_MODE_LOCAL_BIT_KHR
8679     Возвращает "VK_DEVICE_GROUP_PRESENT_MODE_LOCAL_BIT_KHR"
8680   Ветка VK_DEVICE_GROUP_PRESENT_MODE_REMOTE_BIT_KHR
8681     Возвращает "VK_DEVICE_GROUP_PRESENT_MODE_REMOTE_BIT_KHR"
8682   Ветка VK_DEVICE_GROUP_PRESENT_MODE_SUM_BIT_KHR
8683     Возвращает "VK_DEVICE_GROUP_PRESENT_MODE_SUM_BIT_KHR"
8684   Ветка VK_DEVICE_GROUP_PRESENT_MODE_LOCAL_MULTI_DEVICE_BIT_KHR
8685     Возвращает "VK_DEVICE_GROUP_PRESENT_MODE_LOCAL_MULTI_DEVICE_BIT_KHR"
8686   Ветка default
8687     Возвращает "Unhandled VkDeviceGroupPresentModeFlagBitsKHR"
```

<a id="sym-1943129"></a>

## string_VkDeviceGroupPresentModeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8692 · function

```
std::string string_VkDeviceGroupPresentModeFlagsKHR(VkDeviceGroupPresentModeFlagsKHR input_value)
```

AST · строки 8692–8705

```
8693 Объявляет — std::string ret;
8694 Объявляет — int index = 0;
8695 Цикл с условием — while(input_value)
8696   Если (input_value & 1)
8697     Если ( !ret.empty())
8697       Вызывает ret.append("|")
8698     Вызывает ret.append(string_VkDeviceGroupPresentModeFlagBitsKHR(static_cast<VkDeviceGroupPresentModeFlagBitsKHR>(1U << index)))
8700   Операция — ++index
8701   Обновляет input_value операцией >>= с 1
8703 Если (ret.empty())
8703   Вызывает ret.append("VkDeviceGroupPresentModeFlagsKHR(0)")
8704 Возвращает ret
```

<a id="sym-1943130"></a>

## string_VkDisplayPlaneAlphaFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8707 · function

```
const char * string_VkDisplayPlaneAlphaFlagBitsKHR(VkDisplayPlaneAlphaFlagBitsKHR input_value)
```

AST · строки 8707–8720

```
8708 Выбор ветви — switch (input_value)
8709   Ветка VK_DISPLAY_PLANE_ALPHA_OPAQUE_BIT_KHR
8710     Возвращает "VK_DISPLAY_PLANE_ALPHA_OPAQUE_BIT_KHR"
8711   Ветка VK_DISPLAY_PLANE_ALPHA_GLOBAL_BIT_KHR
8712     Возвращает "VK_DISPLAY_PLANE_ALPHA_GLOBAL_BIT_KHR"
8713   Ветка VK_DISPLAY_PLANE_ALPHA_PER_PIXEL_BIT_KHR
8714     Возвращает "VK_DISPLAY_PLANE_ALPHA_PER_PIXEL_BIT_KHR"
8715   Ветка VK_DISPLAY_PLANE_ALPHA_PER_PIXEL_PREMULTIPLIED_BIT_KHR
8716     Возвращает "VK_DISPLAY_PLANE_ALPHA_PER_PIXEL_PREMULTIPLIED_BIT_KHR"
8717   Ветка default
8718     Возвращает "Unhandled VkDisplayPlaneAlphaFlagBitsKHR"
```

<a id="sym-1943131"></a>

## string_VkDisplayPlaneAlphaFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8723 · function

```
std::string string_VkDisplayPlaneAlphaFlagsKHR(VkDisplayPlaneAlphaFlagsKHR input_value)
```

AST · строки 8723–8736

```
8724 Объявляет — std::string ret;
8725 Объявляет — int index = 0;
8726 Цикл с условием — while(input_value)
8727   Если (input_value & 1)
8728     Если ( !ret.empty())
8728       Вызывает ret.append("|")
8729     Вызывает ret.append(string_VkDisplayPlaneAlphaFlagBitsKHR(static_cast<VkDisplayPlaneAlphaFlagBitsKHR>(1U << index)))
8731   Операция — ++index
8732   Обновляет input_value операцией >>= с 1
8734 Если (ret.empty())
8734   Вызывает ret.append("VkDisplayPlaneAlphaFlagsKHR(0)")
8735 Возвращает ret
```

<a id="sym-1943132"></a>

## string_VkVideoCodecOperationFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8738 · function

```
const char * string_VkVideoCodecOperationFlagBitsKHR(VkVideoCodecOperationFlagBitsKHR input_value)
```

AST · строки 8738–8759

```
8739 Выбор ветви — switch (input_value)
8740   Ветка VK_VIDEO_CODEC_OPERATION_NONE_KHR
8741     Возвращает "VK_VIDEO_CODEC_OPERATION_NONE_KHR"
8742   Ветка VK_VIDEO_CODEC_OPERATION_ENCODE_H264_BIT_KHR
8743     Возвращает "VK_VIDEO_CODEC_OPERATION_ENCODE_H264_BIT_KHR"
8744   Ветка VK_VIDEO_CODEC_OPERATION_ENCODE_H265_BIT_KHR
8745     Возвращает "VK_VIDEO_CODEC_OPERATION_ENCODE_H265_BIT_KHR"
8746   Ветка VK_VIDEO_CODEC_OPERATION_DECODE_H264_BIT_KHR
8747     Возвращает "VK_VIDEO_CODEC_OPERATION_DECODE_H264_BIT_KHR"
8748   Ветка VK_VIDEO_CODEC_OPERATION_DECODE_H265_BIT_KHR
8749     Возвращает "VK_VIDEO_CODEC_OPERATION_DECODE_H265_BIT_KHR"
8750   Ветка VK_VIDEO_CODEC_OPERATION_DECODE_AV1_BIT_KHR
8751     Возвращает "VK_VIDEO_CODEC_OPERATION_DECODE_AV1_BIT_KHR"
8752   Ветка VK_VIDEO_CODEC_OPERATION_ENCODE_AV1_BIT_KHR
8753     Возвращает "VK_VIDEO_CODEC_OPERATION_ENCODE_AV1_BIT_KHR"
8754   Ветка VK_VIDEO_CODEC_OPERATION_DECODE_VP9_BIT_KHR
8755     Возвращает "VK_VIDEO_CODEC_OPERATION_DECODE_VP9_BIT_KHR"
8756   Ветка default
8757     Возвращает "Unhandled VkVideoCodecOperationFlagBitsKHR"
```

<a id="sym-1943133"></a>

## string_VkVideoCodecOperationFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8762 · function

```
std::string string_VkVideoCodecOperationFlagsKHR(VkVideoCodecOperationFlagsKHR input_value)
```

AST · строки 8762–8775

```
8763 Объявляет — std::string ret;
8764 Объявляет — int index = 0;
8765 Цикл с условием — while(input_value)
8766   Если (input_value & 1)
8767     Если ( !ret.empty())
8767       Вызывает ret.append("|")
8768     Вызывает ret.append(string_VkVideoCodecOperationFlagBitsKHR(static_cast<VkVideoCodecOperationFlagBitsKHR>(1U << index)))
8770   Операция — ++index
8771   Обновляет input_value операцией >>= с 1
8773 Если (ret.empty())
8773   Вызывает ret.append("VkVideoCodecOperationFlagsKHR(0)")
8774 Возвращает ret
```

<a id="sym-1943134"></a>

## string_VkVideoChromaSubsamplingFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8777 · function

```
const char * string_VkVideoChromaSubsamplingFlagBitsKHR(VkVideoChromaSubsamplingFlagBitsKHR input_value)
```

AST · строки 8777–8792

```
8778 Выбор ветви — switch (input_value)
8779   Ветка VK_VIDEO_CHROMA_SUBSAMPLING_INVALID_KHR
8780     Возвращает "VK_VIDEO_CHROMA_SUBSAMPLING_INVALID_KHR"
8781   Ветка VK_VIDEO_CHROMA_SUBSAMPLING_MONOCHROME_BIT_KHR
8782     Возвращает "VK_VIDEO_CHROMA_SUBSAMPLING_MONOCHROME_BIT_KHR"
8783   Ветка VK_VIDEO_CHROMA_SUBSAMPLING_420_BIT_KHR
8784     Возвращает "VK_VIDEO_CHROMA_SUBSAMPLING_420_BIT_KHR"
8785   Ветка VK_VIDEO_CHROMA_SUBSAMPLING_422_BIT_KHR
8786     Возвращает "VK_VIDEO_CHROMA_SUBSAMPLING_422_BIT_KHR"
8787   Ветка VK_VIDEO_CHROMA_SUBSAMPLING_444_BIT_KHR
8788     Возвращает "VK_VIDEO_CHROMA_SUBSAMPLING_444_BIT_KHR"
8789   Ветка default
8790     Возвращает "Unhandled VkVideoChromaSubsamplingFlagBitsKHR"
```

<a id="sym-1943135"></a>

## string_VkVideoChromaSubsamplingFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8795 · function

```
std::string string_VkVideoChromaSubsamplingFlagsKHR(VkVideoChromaSubsamplingFlagsKHR input_value)
```

AST · строки 8795–8808

```
8796 Объявляет — std::string ret;
8797 Объявляет — int index = 0;
8798 Цикл с условием — while(input_value)
8799   Если (input_value & 1)
8800     Если ( !ret.empty())
8800       Вызывает ret.append("|")
8801     Вызывает ret.append(string_VkVideoChromaSubsamplingFlagBitsKHR(static_cast<VkVideoChromaSubsamplingFlagBitsKHR>(1U << index)))
8803   Операция — ++index
8804   Обновляет input_value операцией >>= с 1
8806 Если (ret.empty())
8806   Вызывает ret.append("VkVideoChromaSubsamplingFlagsKHR(0)")
8807 Возвращает ret
```

<a id="sym-1943136"></a>

## string_VkVideoComponentBitDepthFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8810 · function

```
const char * string_VkVideoComponentBitDepthFlagBitsKHR(VkVideoComponentBitDepthFlagBitsKHR input_value)
```

AST · строки 8810–8823

```
8811 Выбор ветви — switch (input_value)
8812   Ветка VK_VIDEO_COMPONENT_BIT_DEPTH_INVALID_KHR
8813     Возвращает "VK_VIDEO_COMPONENT_BIT_DEPTH_INVALID_KHR"
8814   Ветка VK_VIDEO_COMPONENT_BIT_DEPTH_8_BIT_KHR
8815     Возвращает "VK_VIDEO_COMPONENT_BIT_DEPTH_8_BIT_KHR"
8816   Ветка VK_VIDEO_COMPONENT_BIT_DEPTH_10_BIT_KHR
8817     Возвращает "VK_VIDEO_COMPONENT_BIT_DEPTH_10_BIT_KHR"
8818   Ветка VK_VIDEO_COMPONENT_BIT_DEPTH_12_BIT_KHR
8819     Возвращает "VK_VIDEO_COMPONENT_BIT_DEPTH_12_BIT_KHR"
8820   Ветка default
8821     Возвращает "Unhandled VkVideoComponentBitDepthFlagBitsKHR"
```

<a id="sym-1943137"></a>

## string_VkVideoComponentBitDepthFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8826 · function

```
std::string string_VkVideoComponentBitDepthFlagsKHR(VkVideoComponentBitDepthFlagsKHR input_value)
```

AST · строки 8826–8839

```
8827 Объявляет — std::string ret;
8828 Объявляет — int index = 0;
8829 Цикл с условием — while(input_value)
8830   Если (input_value & 1)
8831     Если ( !ret.empty())
8831       Вызывает ret.append("|")
8832     Вызывает ret.append(string_VkVideoComponentBitDepthFlagBitsKHR(static_cast<VkVideoComponentBitDepthFlagBitsKHR>(1U << index)))
8834   Операция — ++index
8835   Обновляет input_value операцией >>= с 1
8837 Если (ret.empty())
8837   Вызывает ret.append("VkVideoComponentBitDepthFlagsKHR(0)")
8838 Возвращает ret
```

<a id="sym-1943138"></a>

## string_VkVideoCapabilityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8841 · function

```
const char * string_VkVideoCapabilityFlagBitsKHR(VkVideoCapabilityFlagBitsKHR input_value)
```

AST · строки 8841–8850

```
8842 Выбор ветви — switch (input_value)
8843   Ветка VK_VIDEO_CAPABILITY_PROTECTED_CONTENT_BIT_KHR
8844     Возвращает "VK_VIDEO_CAPABILITY_PROTECTED_CONTENT_BIT_KHR"
8845   Ветка VK_VIDEO_CAPABILITY_SEPARATE_REFERENCE_IMAGES_BIT_KHR
8846     Возвращает "VK_VIDEO_CAPABILITY_SEPARATE_REFERENCE_IMAGES_BIT_KHR"
8847   Ветка default
8848     Возвращает "Unhandled VkVideoCapabilityFlagBitsKHR"
```

<a id="sym-1943139"></a>

## string_VkVideoCapabilityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8853 · function

```
std::string string_VkVideoCapabilityFlagsKHR(VkVideoCapabilityFlagsKHR input_value)
```

AST · строки 8853–8866

```
8854 Объявляет — std::string ret;
8855 Объявляет — int index = 0;
8856 Цикл с условием — while(input_value)
8857   Если (input_value & 1)
8858     Если ( !ret.empty())
8858       Вызывает ret.append("|")
8859     Вызывает ret.append(string_VkVideoCapabilityFlagBitsKHR(static_cast<VkVideoCapabilityFlagBitsKHR>(1U << index)))
8861   Операция — ++index
8862   Обновляет input_value операцией >>= с 1
8864 Если (ret.empty())
8864   Вызывает ret.append("VkVideoCapabilityFlagsKHR(0)")
8865 Возвращает ret
```

<a id="sym-1943140"></a>

## string_VkVideoSessionCreateFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8868 · function

```
const char * string_VkVideoSessionCreateFlagBitsKHR(VkVideoSessionCreateFlagBitsKHR input_value)
```

AST · строки 8868–8885

```
8869 Выбор ветви — switch (input_value)
8870   Ветка VK_VIDEO_SESSION_CREATE_PROTECTED_CONTENT_BIT_KHR
8871     Возвращает "VK_VIDEO_SESSION_CREATE_PROTECTED_CONTENT_BIT_KHR"
8872   Ветка VK_VIDEO_SESSION_CREATE_ALLOW_ENCODE_PARAMETER_OPTIMIZATIONS_BIT_KHR
8873     Возвращает "VK_VIDEO_SESSION_CREATE_ALLOW_ENCODE_PARAMETER_OPTIMIZATIONS_BIT_KHR"
8874   Ветка VK_VIDEO_SESSION_CREATE_INLINE_QUERIES_BIT_KHR
8875     Возвращает "VK_VIDEO_SESSION_CREATE_INLINE_QUERIES_BIT_KHR"
8876   Ветка VK_VIDEO_SESSION_CREATE_ALLOW_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR
8877     Возвращает "VK_VIDEO_SESSION_CREATE_ALLOW_ENCODE_QUANTIZATION_DELTA_MAP_BIT_KHR"
8878   Ветка VK_VIDEO_SESSION_CREATE_ALLOW_ENCODE_EMPHASIS_MAP_BIT_KHR
8879     Возвращает "VK_VIDEO_SESSION_CREATE_ALLOW_ENCODE_EMPHASIS_MAP_BIT_KHR"
8880   Ветка VK_VIDEO_SESSION_CREATE_INLINE_SESSION_PARAMETERS_BIT_KHR
8881     Возвращает "VK_VIDEO_SESSION_CREATE_INLINE_SESSION_PARAMETERS_BIT_KHR"
8882   Ветка default
8883     Возвращает "Unhandled VkVideoSessionCreateFlagBitsKHR"
```

<a id="sym-1943141"></a>

## string_VkVideoSessionCreateFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8888 · function

```
std::string string_VkVideoSessionCreateFlagsKHR(VkVideoSessionCreateFlagsKHR input_value)
```

AST · строки 8888–8901

```
8889 Объявляет — std::string ret;
8890 Объявляет — int index = 0;
8891 Цикл с условием — while(input_value)
8892   Если (input_value & 1)
8893     Если ( !ret.empty())
8893       Вызывает ret.append("|")
8894     Вызывает ret.append(string_VkVideoSessionCreateFlagBitsKHR(static_cast<VkVideoSessionCreateFlagBitsKHR>(1U << index)))
8896   Операция — ++index
8897   Обновляет input_value операцией >>= с 1
8899 Если (ret.empty())
8899   Вызывает ret.append("VkVideoSessionCreateFlagsKHR(0)")
8900 Возвращает ret
```

<a id="sym-1943142"></a>

## string_VkVideoSessionParametersCreateFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8903 · function

```
const char * string_VkVideoSessionParametersCreateFlagBitsKHR(VkVideoSessionParametersCreateFlagBitsKHR input_value)
```

AST · строки 8903–8910

```
8904 Выбор ветви — switch (input_value)
8905   Ветка VK_VIDEO_SESSION_PARAMETERS_CREATE_QUANTIZATION_MAP_COMPATIBLE_BIT_KHR
8906     Возвращает "VK_VIDEO_SESSION_PARAMETERS_CREATE_QUANTIZATION_MAP_COMPATIBLE_BIT_KHR"
8907   Ветка default
8908     Возвращает "Unhandled VkVideoSessionParametersCreateFlagBitsKHR"
```

<a id="sym-1943143"></a>

## string_VkVideoSessionParametersCreateFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8913 · function

```
std::string string_VkVideoSessionParametersCreateFlagsKHR(VkVideoSessionParametersCreateFlagsKHR input_value)
```

AST · строки 8913–8926

```
8914 Объявляет — std::string ret;
8915 Объявляет — int index = 0;
8916 Цикл с условием — while(input_value)
8917   Если (input_value & 1)
8918     Если ( !ret.empty())
8918       Вызывает ret.append("|")
8919     Вызывает ret.append(string_VkVideoSessionParametersCreateFlagBitsKHR(static_cast<VkVideoSessionParametersCreateFlagBitsKHR>(1U << index)))
8921   Операция — ++index
8922   Обновляет input_value операцией >>= с 1
8924 Если (ret.empty())
8924   Вызывает ret.append("VkVideoSessionParametersCreateFlagsKHR(0)")
8925 Возвращает ret
```

<a id="sym-1943144"></a>

## string_VkVideoCodingControlFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8928 · function

```
const char * string_VkVideoCodingControlFlagBitsKHR(VkVideoCodingControlFlagBitsKHR input_value)
```

AST · строки 8928–8939

```
8929 Выбор ветви — switch (input_value)
8930   Ветка VK_VIDEO_CODING_CONTROL_RESET_BIT_KHR
8931     Возвращает "VK_VIDEO_CODING_CONTROL_RESET_BIT_KHR"
8932   Ветка VK_VIDEO_CODING_CONTROL_ENCODE_RATE_CONTROL_BIT_KHR
8933     Возвращает "VK_VIDEO_CODING_CONTROL_ENCODE_RATE_CONTROL_BIT_KHR"
8934   Ветка VK_VIDEO_CODING_CONTROL_ENCODE_QUALITY_LEVEL_BIT_KHR
8935     Возвращает "VK_VIDEO_CODING_CONTROL_ENCODE_QUALITY_LEVEL_BIT_KHR"
8936   Ветка default
8937     Возвращает "Unhandled VkVideoCodingControlFlagBitsKHR"
```

<a id="sym-1943145"></a>

## string_VkVideoCodingControlFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8942 · function

```
std::string string_VkVideoCodingControlFlagsKHR(VkVideoCodingControlFlagsKHR input_value)
```

AST · строки 8942–8955

```
8943 Объявляет — std::string ret;
8944 Объявляет — int index = 0;
8945 Цикл с условием — while(input_value)
8946   Если (input_value & 1)
8947     Если ( !ret.empty())
8947       Вызывает ret.append("|")
8948     Вызывает ret.append(string_VkVideoCodingControlFlagBitsKHR(static_cast<VkVideoCodingControlFlagBitsKHR>(1U << index)))
8950   Операция — ++index
8951   Обновляет input_value операцией >>= с 1
8953 Если (ret.empty())
8953   Вызывает ret.append("VkVideoCodingControlFlagsKHR(0)")
8954 Возвращает ret
```

<a id="sym-1943146"></a>

## string_VkVideoDecodeCapabilityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8957 · function

```
const char * string_VkVideoDecodeCapabilityFlagBitsKHR(VkVideoDecodeCapabilityFlagBitsKHR input_value)
```

AST · строки 8957–8966

```
8958 Выбор ветви — switch (input_value)
8959   Ветка VK_VIDEO_DECODE_CAPABILITY_DPB_AND_OUTPUT_COINCIDE_BIT_KHR
8960     Возвращает "VK_VIDEO_DECODE_CAPABILITY_DPB_AND_OUTPUT_COINCIDE_BIT_KHR"
8961   Ветка VK_VIDEO_DECODE_CAPABILITY_DPB_AND_OUTPUT_DISTINCT_BIT_KHR
8962     Возвращает "VK_VIDEO_DECODE_CAPABILITY_DPB_AND_OUTPUT_DISTINCT_BIT_KHR"
8963   Ветка default
8964     Возвращает "Unhandled VkVideoDecodeCapabilityFlagBitsKHR"
```

<a id="sym-1943147"></a>

## string_VkVideoDecodeCapabilityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8969 · function

```
std::string string_VkVideoDecodeCapabilityFlagsKHR(VkVideoDecodeCapabilityFlagsKHR input_value)
```

AST · строки 8969–8982

```
8970 Объявляет — std::string ret;
8971 Объявляет — int index = 0;
8972 Цикл с условием — while(input_value)
8973   Если (input_value & 1)
8974     Если ( !ret.empty())
8974       Вызывает ret.append("|")
8975     Вызывает ret.append(string_VkVideoDecodeCapabilityFlagBitsKHR(static_cast<VkVideoDecodeCapabilityFlagBitsKHR>(1U << index)))
8977   Операция — ++index
8978   Обновляет input_value операцией >>= с 1
8980 Если (ret.empty())
8980   Вызывает ret.append("VkVideoDecodeCapabilityFlagsKHR(0)")
8981 Возвращает ret
```

<a id="sym-1943148"></a>

## string_VkVideoDecodeUsageFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 8984 · function

```
const char * string_VkVideoDecodeUsageFlagBitsKHR(VkVideoDecodeUsageFlagBitsKHR input_value)
```

AST · строки 8984–8997

```
8985 Выбор ветви — switch (input_value)
8986   Ветка VK_VIDEO_DECODE_USAGE_DEFAULT_KHR
8987     Возвращает "VK_VIDEO_DECODE_USAGE_DEFAULT_KHR"
8988   Ветка VK_VIDEO_DECODE_USAGE_TRANSCODING_BIT_KHR
8989     Возвращает "VK_VIDEO_DECODE_USAGE_TRANSCODING_BIT_KHR"
8990   Ветка VK_VIDEO_DECODE_USAGE_OFFLINE_BIT_KHR
8991     Возвращает "VK_VIDEO_DECODE_USAGE_OFFLINE_BIT_KHR"
8992   Ветка VK_VIDEO_DECODE_USAGE_STREAMING_BIT_KHR
8993     Возвращает "VK_VIDEO_DECODE_USAGE_STREAMING_BIT_KHR"
8994   Ветка default
8995     Возвращает "Unhandled VkVideoDecodeUsageFlagBitsKHR"
```

<a id="sym-1943149"></a>

## string_VkVideoDecodeUsageFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9000 · function

```
std::string string_VkVideoDecodeUsageFlagsKHR(VkVideoDecodeUsageFlagsKHR input_value)
```

AST · строки 9000–9013

```
9001 Объявляет — std::string ret;
9002 Объявляет — int index = 0;
9003 Цикл с условием — while(input_value)
9004   Если (input_value & 1)
9005     Если ( !ret.empty())
9005       Вызывает ret.append("|")
9006     Вызывает ret.append(string_VkVideoDecodeUsageFlagBitsKHR(static_cast<VkVideoDecodeUsageFlagBitsKHR>(1U << index)))
9008   Операция — ++index
9009   Обновляет input_value операцией >>= с 1
9011 Если (ret.empty())
9011   Вызывает ret.append("VkVideoDecodeUsageFlagsKHR(0)")
9012 Возвращает ret
```

<a id="sym-1943150"></a>

## string_VkVideoEncodeH264CapabilityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9015 · function

```
const char * string_VkVideoEncodeH264CapabilityFlagBitsKHR(VkVideoEncodeH264CapabilityFlagBitsKHR input_value)
```

AST · строки 9015–9042

```
9016 Выбор ветви — switch (input_value)
9017   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_HRD_COMPLIANCE_BIT_KHR
9018     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_HRD_COMPLIANCE_BIT_KHR"
9019   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_PREDICTION_WEIGHT_TABLE_GENERATED_BIT_KHR
9020     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_PREDICTION_WEIGHT_TABLE_GENERATED_BIT_KHR"
9021   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_ROW_UNALIGNED_SLICE_BIT_KHR
9022     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_ROW_UNALIGNED_SLICE_BIT_KHR"
9023   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_DIFFERENT_SLICE_TYPE_BIT_KHR
9024     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_DIFFERENT_SLICE_TYPE_BIT_KHR"
9025   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_B_FRAME_IN_L0_LIST_BIT_KHR
9026     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_B_FRAME_IN_L0_LIST_BIT_KHR"
9027   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_B_FRAME_IN_L1_LIST_BIT_KHR
9028     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_B_FRAME_IN_L1_LIST_BIT_KHR"
9029   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_PER_PICTURE_TYPE_MIN_MAX_QP_BIT_KHR
9030     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_PER_PICTURE_TYPE_MIN_MAX_QP_BIT_KHR"
9031   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_PER_SLICE_CONSTANT_QP_BIT_KHR
9032     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_PER_SLICE_CONSTANT_QP_BIT_KHR"
9033   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_GENERATE_PREFIX_NALU_BIT_KHR
9034     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_GENERATE_PREFIX_NALU_BIT_KHR"
9035   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_B_PICTURE_INTRA_REFRESH_BIT_KHR
9036     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_B_PICTURE_INTRA_REFRESH_BIT_KHR"
9037   Ветка VK_VIDEO_ENCODE_H264_CAPABILITY_MB_QP_DIFF_WRAPAROUND_BIT_KHR
9038     Возвращает "VK_VIDEO_ENCODE_H264_CAPABILITY_MB_QP_DIFF_WRAPAROUND_BIT_KHR"
9039   Ветка default
9040     Возвращает "Unhandled VkVideoEncodeH264CapabilityFlagBitsKHR"
```

<a id="sym-1943151"></a>

## string_VkVideoEncodeH264CapabilityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9045 · function

```
std::string string_VkVideoEncodeH264CapabilityFlagsKHR(VkVideoEncodeH264CapabilityFlagsKHR input_value)
```

AST · строки 9045–9058

```
9046 Объявляет — std::string ret;
9047 Объявляет — int index = 0;
9048 Цикл с условием — while(input_value)
9049   Если (input_value & 1)
9050     Если ( !ret.empty())
9050       Вызывает ret.append("|")
9051     Вызывает ret.append(string_VkVideoEncodeH264CapabilityFlagBitsKHR(static_cast<VkVideoEncodeH264CapabilityFlagBitsKHR>(1U << index)))
9053   Операция — ++index
9054   Обновляет input_value операцией >>= с 1
9056 Если (ret.empty())
9056   Вызывает ret.append("VkVideoEncodeH264CapabilityFlagsKHR(0)")
9057 Возвращает ret
```

<a id="sym-1943152"></a>

## string_VkVideoEncodeH264StdFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9060 · function

```
const char * string_VkVideoEncodeH264StdFlagBitsKHR(VkVideoEncodeH264StdFlagBitsKHR input_value)
```

AST · строки 9060–9105

```
9061 Выбор ветви — switch (input_value)
9062   Ветка VK_VIDEO_ENCODE_H264_STD_SEPARATE_COLOR_PLANE_FLAG_SET_BIT_KHR
9063     Возвращает "VK_VIDEO_ENCODE_H264_STD_SEPARATE_COLOR_PLANE_FLAG_SET_BIT_KHR"
9064   Ветка VK_VIDEO_ENCODE_H264_STD_QPPRIME_Y_ZERO_TRANSFORM_BYPASS_FLAG_SET_BIT_KHR
9065     Возвращает "VK_VIDEO_ENCODE_H264_STD_QPPRIME_Y_ZERO_TRANSFORM_BYPASS_FLAG_SET_BIT_KHR"
9066   Ветка VK_VIDEO_ENCODE_H264_STD_SCALING_MATRIX_PRESENT_FLAG_SET_BIT_KHR
9067     Возвращает "VK_VIDEO_ENCODE_H264_STD_SCALING_MATRIX_PRESENT_FLAG_SET_BIT_KHR"
9068   Ветка VK_VIDEO_ENCODE_H264_STD_CHROMA_QP_INDEX_OFFSET_BIT_KHR
9069     Возвращает "VK_VIDEO_ENCODE_H264_STD_CHROMA_QP_INDEX_OFFSET_BIT_KHR"
9070   Ветка VK_VIDEO_ENCODE_H264_STD_SECOND_CHROMA_QP_INDEX_OFFSET_BIT_KHR
9071     Возвращает "VK_VIDEO_ENCODE_H264_STD_SECOND_CHROMA_QP_INDEX_OFFSET_BIT_KHR"
9072   Ветка VK_VIDEO_ENCODE_H264_STD_PIC_INIT_QP_MINUS26_BIT_KHR
9073     Возвращает "VK_VIDEO_ENCODE_H264_STD_PIC_INIT_QP_MINUS26_BIT_KHR"
9074   Ветка VK_VIDEO_ENCODE_H264_STD_WEIGHTED_PRED_FLAG_SET_BIT_KHR
9075     Возвращает "VK_VIDEO_ENCODE_H264_STD_WEIGHTED_PRED_FLAG_SET_BIT_KHR"
9076   Ветка VK_VIDEO_ENCODE_H264_STD_WEIGHTED_BIPRED_IDC_EXPLICIT_BIT_KHR
9077     Возвращает "VK_VIDEO_ENCODE_H264_STD_WEIGHTED_BIPRED_IDC_EXPLICIT_BIT_KHR"
9078   Ветка VK_VIDEO_ENCODE_H264_STD_WEIGHTED_BIPRED_IDC_IMPLICIT_BIT_KHR
9079     Возвращает "VK_VIDEO_ENCODE_H264_STD_WEIGHTED_BIPRED_IDC_IMPLICIT_BIT_KHR"
9080   Ветка VK_VIDEO_ENCODE_H264_STD_TRANSFORM_8X8_MODE_FLAG_SET_BIT_KHR
9081     Возвращает "VK_VIDEO_ENCODE_H264_STD_TRANSFORM_8X8_MODE_FLAG_SET_BIT_KHR"
9082   Ветка VK_VIDEO_ENCODE_H264_STD_DIRECT_SPATIAL_MV_PRED_FLAG_UNSET_BIT_KHR
9083     Возвращает "VK_VIDEO_ENCODE_H264_STD_DIRECT_SPATIAL_MV_PRED_FLAG_UNSET_BIT_KHR"
9084   Ветка VK_VIDEO_ENCODE_H264_STD_ENTROPY_CODING_MODE_FLAG_UNSET_BIT_KHR
9085     Возвращает "VK_VIDEO_ENCODE_H264_STD_ENTROPY_CODING_MODE_FLAG_UNSET_BIT_KHR"
9086   Ветка VK_VIDEO_ENCODE_H264_STD_ENTROPY_CODING_MODE_FLAG_SET_BIT_KHR
9087     Возвращает "VK_VIDEO_ENCODE_H264_STD_ENTROPY_CODING_MODE_FLAG_SET_BIT_KHR"
9088   Ветка VK_VIDEO_ENCODE_H264_STD_DIRECT_8X8_INFERENCE_FLAG_UNSET_BIT_KHR
9089     Возвращает "VK_VIDEO_ENCODE_H264_STD_DIRECT_8X8_INFERENCE_FLAG_UNSET_BIT_KHR"
9090   Ветка VK_VIDEO_ENCODE_H264_STD_CONSTRAINED_INTRA_PRED_FLAG_SET_BIT_KHR
9091     Возвращает "VK_VIDEO_ENCODE_H264_STD_CONSTRAINED_INTRA_PRED_FLAG_SET_BIT_KHR"
9092   Ветка VK_VIDEO_ENCODE_H264_STD_DEBLOCKING_FILTER_DISABLED_BIT_KHR
9093     Возвращает "VK_VIDEO_ENCODE_H264_STD_DEBLOCKING_FILTER_DISABLED_BIT_KHR"
9094   Ветка VK_VIDEO_ENCODE_H264_STD_DEBLOCKING_FILTER_ENABLED_BIT_KHR
9095     Возвращает "VK_VIDEO_ENCODE_H264_STD_DEBLOCKING_FILTER_ENABLED_BIT_KHR"
9096   Ветка VK_VIDEO_ENCODE_H264_STD_DEBLOCKING_FILTER_PARTIAL_BIT_KHR
9097     Возвращает "VK_VIDEO_ENCODE_H264_STD_DEBLOCKING_FILTER_PARTIAL_BIT_KHR"
9098   Ветка VK_VIDEO_ENCODE_H264_STD_SLICE_QP_DELTA_BIT_KHR
9099     Возвращает "VK_VIDEO_ENCODE_H264_STD_SLICE_QP_DELTA_BIT_KHR"
9100   Ветка VK_VIDEO_ENCODE_H264_STD_DIFFERENT_SLICE_QP_DELTA_BIT_KHR
9101     Возвращает "VK_VIDEO_ENCODE_H264_STD_DIFFERENT_SLICE_QP_DELTA_BIT_KHR"
9102   Ветка default
9103     Возвращает "Unhandled VkVideoEncodeH264StdFlagBitsKHR"
```

<a id="sym-1943153"></a>

## string_VkVideoEncodeH264StdFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9108 · function

```
std::string string_VkVideoEncodeH264StdFlagsKHR(VkVideoEncodeH264StdFlagsKHR input_value)
```

AST · строки 9108–9121

```
9109 Объявляет — std::string ret;
9110 Объявляет — int index = 0;
9111 Цикл с условием — while(input_value)
9112   Если (input_value & 1)
9113     Если ( !ret.empty())
9113       Вызывает ret.append("|")
9114     Вызывает ret.append(string_VkVideoEncodeH264StdFlagBitsKHR(static_cast<VkVideoEncodeH264StdFlagBitsKHR>(1U << index)))
9116   Операция — ++index
9117   Обновляет input_value операцией >>= с 1
9119 Если (ret.empty())
9119   Вызывает ret.append("VkVideoEncodeH264StdFlagsKHR(0)")
9120 Возвращает ret
```

<a id="sym-1943154"></a>

## string_VkVideoEncodeH264RateControlFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9123 · function

```
const char * string_VkVideoEncodeH264RateControlFlagBitsKHR(VkVideoEncodeH264RateControlFlagBitsKHR input_value)
```

AST · строки 9123–9138

```
9124 Выбор ветви — switch (input_value)
9125   Ветка VK_VIDEO_ENCODE_H264_RATE_CONTROL_ATTEMPT_HRD_COMPLIANCE_BIT_KHR
9126     Возвращает "VK_VIDEO_ENCODE_H264_RATE_CONTROL_ATTEMPT_HRD_COMPLIANCE_BIT_KHR"
9127   Ветка VK_VIDEO_ENCODE_H264_RATE_CONTROL_REGULAR_GOP_BIT_KHR
9128     Возвращает "VK_VIDEO_ENCODE_H264_RATE_CONTROL_REGULAR_GOP_BIT_KHR"
9129   Ветка VK_VIDEO_ENCODE_H264_RATE_CONTROL_REFERENCE_PATTERN_FLAT_BIT_KHR
9130     Возвращает "VK_VIDEO_ENCODE_H264_RATE_CONTROL_REFERENCE_PATTERN_FLAT_BIT_KHR"
9131   Ветка VK_VIDEO_ENCODE_H264_RATE_CONTROL_REFERENCE_PATTERN_DYADIC_BIT_KHR
9132     Возвращает "VK_VIDEO_ENCODE_H264_RATE_CONTROL_REFERENCE_PATTERN_DYADIC_BIT_KHR"
9133   Ветка VK_VIDEO_ENCODE_H264_RATE_CONTROL_TEMPORAL_LAYER_PATTERN_DYADIC_BIT_KHR
9134     Возвращает "VK_VIDEO_ENCODE_H264_RATE_CONTROL_TEMPORAL_LAYER_PATTERN_DYADIC_BIT_KHR"
9135   Ветка default
9136     Возвращает "Unhandled VkVideoEncodeH264RateControlFlagBitsKHR"
```

<a id="sym-1943155"></a>

## string_VkVideoEncodeH264RateControlFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9141 · function

```
std::string string_VkVideoEncodeH264RateControlFlagsKHR(VkVideoEncodeH264RateControlFlagsKHR input_value)
```

AST · строки 9141–9154

```
9142 Объявляет — std::string ret;
9143 Объявляет — int index = 0;
9144 Цикл с условием — while(input_value)
9145   Если (input_value & 1)
9146     Если ( !ret.empty())
9146       Вызывает ret.append("|")
9147     Вызывает ret.append(string_VkVideoEncodeH264RateControlFlagBitsKHR(static_cast<VkVideoEncodeH264RateControlFlagBitsKHR>(1U << index)))
9149   Операция — ++index
9150   Обновляет input_value операцией >>= с 1
9152 Если (ret.empty())
9152   Вызывает ret.append("VkVideoEncodeH264RateControlFlagsKHR(0)")
9153 Возвращает ret
```

<a id="sym-1943156"></a>

## string_VkVideoEncodeH265CapabilityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9156 · function

```
const char * string_VkVideoEncodeH265CapabilityFlagBitsKHR(VkVideoEncodeH265CapabilityFlagBitsKHR input_value)
```

AST · строки 9156–9185

```
9157 Выбор ветви — switch (input_value)
9158   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_HRD_COMPLIANCE_BIT_KHR
9159     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_HRD_COMPLIANCE_BIT_KHR"
9160   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_PREDICTION_WEIGHT_TABLE_GENERATED_BIT_KHR
9161     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_PREDICTION_WEIGHT_TABLE_GENERATED_BIT_KHR"
9162   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_ROW_UNALIGNED_SLICE_SEGMENT_BIT_KHR
9163     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_ROW_UNALIGNED_SLICE_SEGMENT_BIT_KHR"
9164   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_DIFFERENT_SLICE_SEGMENT_TYPE_BIT_KHR
9165     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_DIFFERENT_SLICE_SEGMENT_TYPE_BIT_KHR"
9166   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_B_FRAME_IN_L0_LIST_BIT_KHR
9167     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_B_FRAME_IN_L0_LIST_BIT_KHR"
9168   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_B_FRAME_IN_L1_LIST_BIT_KHR
9169     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_B_FRAME_IN_L1_LIST_BIT_KHR"
9170   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_PER_PICTURE_TYPE_MIN_MAX_QP_BIT_KHR
9171     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_PER_PICTURE_TYPE_MIN_MAX_QP_BIT_KHR"
9172   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_PER_SLICE_SEGMENT_CONSTANT_QP_BIT_KHR
9173     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_PER_SLICE_SEGMENT_CONSTANT_QP_BIT_KHR"
9174   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_MULTIPLE_TILES_PER_SLICE_SEGMENT_BIT_KHR
9175     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_MULTIPLE_TILES_PER_SLICE_SEGMENT_BIT_KHR"
9176   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_MULTIPLE_SLICE_SEGMENTS_PER_TILE_BIT_KHR
9177     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_MULTIPLE_SLICE_SEGMENTS_PER_TILE_BIT_KHR"
9178   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_B_PICTURE_INTRA_REFRESH_BIT_KHR
9179     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_B_PICTURE_INTRA_REFRESH_BIT_KHR"
9180   Ветка VK_VIDEO_ENCODE_H265_CAPABILITY_CU_QP_DIFF_WRAPAROUND_BIT_KHR
9181     Возвращает "VK_VIDEO_ENCODE_H265_CAPABILITY_CU_QP_DIFF_WRAPAROUND_BIT_KHR"
9182   Ветка default
9183     Возвращает "Unhandled VkVideoEncodeH265CapabilityFlagBitsKHR"
```

<a id="sym-1943157"></a>

## string_VkVideoEncodeH265CapabilityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9188 · function

```
std::string string_VkVideoEncodeH265CapabilityFlagsKHR(VkVideoEncodeH265CapabilityFlagsKHR input_value)
```

AST · строки 9188–9201

```
9189 Объявляет — std::string ret;
9190 Объявляет — int index = 0;
9191 Цикл с условием — while(input_value)
9192   Если (input_value & 1)
9193     Если ( !ret.empty())
9193       Вызывает ret.append("|")
9194     Вызывает ret.append(string_VkVideoEncodeH265CapabilityFlagBitsKHR(static_cast<VkVideoEncodeH265CapabilityFlagBitsKHR>(1U << index)))
9196   Операция — ++index
9197   Обновляет input_value операцией >>= с 1
9199 Если (ret.empty())
9199   Вызывает ret.append("VkVideoEncodeH265CapabilityFlagsKHR(0)")
9200 Возвращает ret
```

<a id="sym-1943158"></a>

## string_VkVideoEncodeH265StdFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9203 · function

```
const char * string_VkVideoEncodeH265StdFlagBitsKHR(VkVideoEncodeH265StdFlagBitsKHR input_value)
```

AST · строки 9203–9250

```
9204 Выбор ветви — switch (input_value)
9205   Ветка VK_VIDEO_ENCODE_H265_STD_SEPARATE_COLOR_PLANE_FLAG_SET_BIT_KHR
9206     Возвращает "VK_VIDEO_ENCODE_H265_STD_SEPARATE_COLOR_PLANE_FLAG_SET_BIT_KHR"
9207   Ветка VK_VIDEO_ENCODE_H265_STD_SAMPLE_ADAPTIVE_OFFSET_ENABLED_FLAG_SET_BIT_KHR
9208     Возвращает "VK_VIDEO_ENCODE_H265_STD_SAMPLE_ADAPTIVE_OFFSET_ENABLED_FLAG_SET_BIT_KHR"
9209   Ветка VK_VIDEO_ENCODE_H265_STD_SCALING_LIST_DATA_PRESENT_FLAG_SET_BIT_KHR
9210     Возвращает "VK_VIDEO_ENCODE_H265_STD_SCALING_LIST_DATA_PRESENT_FLAG_SET_BIT_KHR"
9211   Ветка VK_VIDEO_ENCODE_H265_STD_PCM_ENABLED_FLAG_SET_BIT_KHR
9212     Возвращает "VK_VIDEO_ENCODE_H265_STD_PCM_ENABLED_FLAG_SET_BIT_KHR"
9213   Ветка VK_VIDEO_ENCODE_H265_STD_SPS_TEMPORAL_MVP_ENABLED_FLAG_SET_BIT_KHR
9214     Возвращает "VK_VIDEO_ENCODE_H265_STD_SPS_TEMPORAL_MVP_ENABLED_FLAG_SET_BIT_KHR"
9215   Ветка VK_VIDEO_ENCODE_H265_STD_INIT_QP_MINUS26_BIT_KHR
9216     Возвращает "VK_VIDEO_ENCODE_H265_STD_INIT_QP_MINUS26_BIT_KHR"
9217   Ветка VK_VIDEO_ENCODE_H265_STD_WEIGHTED_PRED_FLAG_SET_BIT_KHR
9218     Возвращает "VK_VIDEO_ENCODE_H265_STD_WEIGHTED_PRED_FLAG_SET_BIT_KHR"
9219   Ветка VK_VIDEO_ENCODE_H265_STD_WEIGHTED_BIPRED_FLAG_SET_BIT_KHR
9220     Возвращает "VK_VIDEO_ENCODE_H265_STD_WEIGHTED_BIPRED_FLAG_SET_BIT_KHR"
9221   Ветка VK_VIDEO_ENCODE_H265_STD_LOG2_PARALLEL_MERGE_LEVEL_MINUS2_BIT_KHR
9222     Возвращает "VK_VIDEO_ENCODE_H265_STD_LOG2_PARALLEL_MERGE_LEVEL_MINUS2_BIT_KHR"
9223   Ветка VK_VIDEO_ENCODE_H265_STD_SIGN_DATA_HIDING_ENABLED_FLAG_SET_BIT_KHR
9224     Возвращает "VK_VIDEO_ENCODE_H265_STD_SIGN_DATA_HIDING_ENABLED_FLAG_SET_BIT_KHR"
9225   Ветка VK_VIDEO_ENCODE_H265_STD_TRANSFORM_SKIP_ENABLED_FLAG_SET_BIT_KHR
9226     Возвращает "VK_VIDEO_ENCODE_H265_STD_TRANSFORM_SKIP_ENABLED_FLAG_SET_BIT_KHR"
9227   Ветка VK_VIDEO_ENCODE_H265_STD_TRANSFORM_SKIP_ENABLED_FLAG_UNSET_BIT_KHR
9228     Возвращает "VK_VIDEO_ENCODE_H265_STD_TRANSFORM_SKIP_ENABLED_FLAG_UNSET_BIT_KHR"
9229   Ветка VK_VIDEO_ENCODE_H265_STD_PPS_SLICE_CHROMA_QP_OFFSETS_PRESENT_FLAG_SET_BIT_KHR
9230     Возвращает "VK_VIDEO_ENCODE_H265_STD_PPS_SLICE_CHROMA_QP_OFFSETS_PRESENT_FLAG_SET_BIT_KHR"
9231   Ветка VK_VIDEO_ENCODE_H265_STD_TRANSQUANT_BYPASS_ENABLED_FLAG_SET_BIT_KHR
9232     Возвращает "VK_VIDEO_ENCODE_H265_STD_TRANSQUANT_BYPASS_ENABLED_FLAG_SET_BIT_KHR"
9233   Ветка VK_VIDEO_ENCODE_H265_STD_CONSTRAINED_INTRA_PRED_FLAG_SET_BIT_KHR
9234     Возвращает "VK_VIDEO_ENCODE_H265_STD_CONSTRAINED_INTRA_PRED_FLAG_SET_BIT_KHR"
9235   Ветка VK_VIDEO_ENCODE_H265_STD_ENTROPY_CODING_SYNC_ENABLED_FLAG_SET_BIT_KHR
9236     Возвращает "VK_VIDEO_ENCODE_H265_STD_ENTROPY_CODING_SYNC_ENABLED_FLAG_SET_BIT_KHR"
9237   Ветка VK_VIDEO_ENCODE_H265_STD_DEBLOCKING_FILTER_OVERRIDE_ENABLED_FLAG_SET_BIT_KHR
9238     Возвращает "VK_VIDEO_ENCODE_H265_STD_DEBLOCKING_FILTER_OVERRIDE_ENABLED_FLAG_SET_BIT_KHR"
9239   Ветка VK_VIDEO_ENCODE_H265_STD_DEPENDENT_SLICE_SEGMENTS_ENABLED_FLAG_SET_BIT_KHR
9240     Возвращает "VK_VIDEO_ENCODE_H265_STD_DEPENDENT_SLICE_SEGMENTS_ENABLED_FLAG_SET_BIT_KHR"
9241   Ветка VK_VIDEO_ENCODE_H265_STD_DEPENDENT_SLICE_SEGMENT_FLAG_SET_BIT_KHR
9242     Возвращает "VK_VIDEO_ENCODE_H265_STD_DEPENDENT_SLICE_SEGMENT_FLAG_SET_BIT_KHR"
9243   Ветка VK_VIDEO_ENCODE_H265_STD_SLICE_QP_DELTA_BIT_KHR
9244     Возвращает "VK_VIDEO_ENCODE_H265_STD_SLICE_QP_DELTA_BIT_KHR"
9245   Ветка VK_VIDEO_ENCODE_H265_STD_DIFFERENT_SLICE_QP_DELTA_BIT_KHR
9246     Возвращает "VK_VIDEO_ENCODE_H265_STD_DIFFERENT_SLICE_QP_DELTA_BIT_KHR"
9247   Ветка default
9248     Возвращает "Unhandled VkVideoEncodeH265StdFlagBitsKHR"
```

<a id="sym-1943159"></a>

## string_VkVideoEncodeH265StdFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9253 · function

```
std::string string_VkVideoEncodeH265StdFlagsKHR(VkVideoEncodeH265StdFlagsKHR input_value)
```

AST · строки 9253–9266

```
9254 Объявляет — std::string ret;
9255 Объявляет — int index = 0;
9256 Цикл с условием — while(input_value)
9257   Если (input_value & 1)
9258     Если ( !ret.empty())
9258       Вызывает ret.append("|")
9259     Вызывает ret.append(string_VkVideoEncodeH265StdFlagBitsKHR(static_cast<VkVideoEncodeH265StdFlagBitsKHR>(1U << index)))
9261   Операция — ++index
9262   Обновляет input_value операцией >>= с 1
9264 Если (ret.empty())
9264   Вызывает ret.append("VkVideoEncodeH265StdFlagsKHR(0)")
9265 Возвращает ret
```

<a id="sym-1943160"></a>

## string_VkVideoEncodeH265CtbSizeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9268 · function

```
const char * string_VkVideoEncodeH265CtbSizeFlagBitsKHR(VkVideoEncodeH265CtbSizeFlagBitsKHR input_value)
```

AST · строки 9268–9279

```
9269 Выбор ветви — switch (input_value)
9270   Ветка VK_VIDEO_ENCODE_H265_CTB_SIZE_16_BIT_KHR
9271     Возвращает "VK_VIDEO_ENCODE_H265_CTB_SIZE_16_BIT_KHR"
9272   Ветка VK_VIDEO_ENCODE_H265_CTB_SIZE_32_BIT_KHR
9273     Возвращает "VK_VIDEO_ENCODE_H265_CTB_SIZE_32_BIT_KHR"
9274   Ветка VK_VIDEO_ENCODE_H265_CTB_SIZE_64_BIT_KHR
9275     Возвращает "VK_VIDEO_ENCODE_H265_CTB_SIZE_64_BIT_KHR"
9276   Ветка default
9277     Возвращает "Unhandled VkVideoEncodeH265CtbSizeFlagBitsKHR"
```

<a id="sym-1943161"></a>

## string_VkVideoEncodeH265CtbSizeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9282 · function

```
std::string string_VkVideoEncodeH265CtbSizeFlagsKHR(VkVideoEncodeH265CtbSizeFlagsKHR input_value)
```

AST · строки 9282–9295

```
9283 Объявляет — std::string ret;
9284 Объявляет — int index = 0;
9285 Цикл с условием — while(input_value)
9286   Если (input_value & 1)
9287     Если ( !ret.empty())
9287       Вызывает ret.append("|")
9288     Вызывает ret.append(string_VkVideoEncodeH265CtbSizeFlagBitsKHR(static_cast<VkVideoEncodeH265CtbSizeFlagBitsKHR>(1U << index)))
9290   Операция — ++index
9291   Обновляет input_value операцией >>= с 1
9293 Если (ret.empty())
9293   Вызывает ret.append("VkVideoEncodeH265CtbSizeFlagsKHR(0)")
9294 Возвращает ret
```

<a id="sym-1943162"></a>

## string_VkVideoEncodeH265TransformBlockSizeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9297 · function

```
const char * string_VkVideoEncodeH265TransformBlockSizeFlagBitsKHR(VkVideoEncodeH265TransformBlockSizeFlagBitsKHR input_value)
```

AST · строки 9297–9310

```
9298 Выбор ветви — switch (input_value)
9299   Ветка VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_4_BIT_KHR
9300     Возвращает "VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_4_BIT_KHR"
9301   Ветка VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_8_BIT_KHR
9302     Возвращает "VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_8_BIT_KHR"
9303   Ветка VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_16_BIT_KHR
9304     Возвращает "VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_16_BIT_KHR"
9305   Ветка VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_32_BIT_KHR
9306     Возвращает "VK_VIDEO_ENCODE_H265_TRANSFORM_BLOCK_SIZE_32_BIT_KHR"
9307   Ветка default
9308     Возвращает "Unhandled VkVideoEncodeH265TransformBlockSizeFlagBitsKHR"
```

<a id="sym-1943163"></a>

## string_VkVideoEncodeH265TransformBlockSizeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9313 · function

```
std::string string_VkVideoEncodeH265TransformBlockSizeFlagsKHR(VkVideoEncodeH265TransformBlockSizeFlagsKHR input_value)
```

AST · строки 9313–9326

```
9314 Объявляет — std::string ret;
9315 Объявляет — int index = 0;
9316 Цикл с условием — while(input_value)
9317   Если (input_value & 1)
9318     Если ( !ret.empty())
9318       Вызывает ret.append("|")
9319     Вызывает ret.append(string_VkVideoEncodeH265TransformBlockSizeFlagBitsKHR(static_cast<VkVideoEncodeH265TransformBlockSizeFlagBitsKHR>(1U << index)))
9321   Операция — ++index
9322   Обновляет input_value операцией >>= с 1
9324 Если (ret.empty())
9324   Вызывает ret.append("VkVideoEncodeH265TransformBlockSizeFlagsKHR(0)")
9325 Возвращает ret
```

<a id="sym-1943164"></a>

## string_VkVideoEncodeH265RateControlFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9328 · function

```
const char * string_VkVideoEncodeH265RateControlFlagBitsKHR(VkVideoEncodeH265RateControlFlagBitsKHR input_value)
```

AST · строки 9328–9343

```
9329 Выбор ветви — switch (input_value)
9330   Ветка VK_VIDEO_ENCODE_H265_RATE_CONTROL_ATTEMPT_HRD_COMPLIANCE_BIT_KHR
9331     Возвращает "VK_VIDEO_ENCODE_H265_RATE_CONTROL_ATTEMPT_HRD_COMPLIANCE_BIT_KHR"
9332   Ветка VK_VIDEO_ENCODE_H265_RATE_CONTROL_REGULAR_GOP_BIT_KHR
9333     Возвращает "VK_VIDEO_ENCODE_H265_RATE_CONTROL_REGULAR_GOP_BIT_KHR"
9334   Ветка VK_VIDEO_ENCODE_H265_RATE_CONTROL_REFERENCE_PATTERN_FLAT_BIT_KHR
9335     Возвращает "VK_VIDEO_ENCODE_H265_RATE_CONTROL_REFERENCE_PATTERN_FLAT_BIT_KHR"
9336   Ветка VK_VIDEO_ENCODE_H265_RATE_CONTROL_REFERENCE_PATTERN_DYADIC_BIT_KHR
9337     Возвращает "VK_VIDEO_ENCODE_H265_RATE_CONTROL_REFERENCE_PATTERN_DYADIC_BIT_KHR"
9338   Ветка VK_VIDEO_ENCODE_H265_RATE_CONTROL_TEMPORAL_SUB_LAYER_PATTERN_DYADIC_BIT_KHR
9339     Возвращает "VK_VIDEO_ENCODE_H265_RATE_CONTROL_TEMPORAL_SUB_LAYER_PATTERN_DYADIC_BIT_KHR"
9340   Ветка default
9341     Возвращает "Unhandled VkVideoEncodeH265RateControlFlagBitsKHR"
```

<a id="sym-1943165"></a>

## string_VkVideoEncodeH265RateControlFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9346 · function

```
std::string string_VkVideoEncodeH265RateControlFlagsKHR(VkVideoEncodeH265RateControlFlagsKHR input_value)
```

AST · строки 9346–9359

```
9347 Объявляет — std::string ret;
9348 Объявляет — int index = 0;
9349 Цикл с условием — while(input_value)
9350   Если (input_value & 1)
9351     Если ( !ret.empty())
9351       Вызывает ret.append("|")
9352     Вызывает ret.append(string_VkVideoEncodeH265RateControlFlagBitsKHR(static_cast<VkVideoEncodeH265RateControlFlagBitsKHR>(1U << index)))
9354   Операция — ++index
9355   Обновляет input_value операцией >>= с 1
9357 Если (ret.empty())
9357   Вызывает ret.append("VkVideoEncodeH265RateControlFlagsKHR(0)")
9358 Возвращает ret
```

<a id="sym-1943166"></a>

## string_VkVideoDecodeH264PictureLayoutFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9361 · function

```
const char * string_VkVideoDecodeH264PictureLayoutFlagBitsKHR(VkVideoDecodeH264PictureLayoutFlagBitsKHR input_value)
```

AST · строки 9361–9372

```
9362 Выбор ветви — switch (input_value)
9363   Ветка VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_PROGRESSIVE_KHR
9364     Возвращает "VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_PROGRESSIVE_KHR"
9365   Ветка VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_INTERLACED_INTERLEAVED_LINES_BIT_KHR
9366     Возвращает "VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_INTERLACED_INTERLEAVED_LINES_BIT_KHR"
9367   Ветка VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_INTERLACED_SEPARATE_PLANES_BIT_KHR
9368     Возвращает "VK_VIDEO_DECODE_H264_PICTURE_LAYOUT_INTERLACED_SEPARATE_PLANES_BIT_KHR"
9369   Ветка default
9370     Возвращает "Unhandled VkVideoDecodeH264PictureLayoutFlagBitsKHR"
```

<a id="sym-1943167"></a>

## string_VkVideoDecodeH264PictureLayoutFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9375 · function

```
std::string string_VkVideoDecodeH264PictureLayoutFlagsKHR(VkVideoDecodeH264PictureLayoutFlagsKHR input_value)
```

AST · строки 9375–9388

```
9376 Объявляет — std::string ret;
9377 Объявляет — int index = 0;
9378 Цикл с условием — while(input_value)
9379   Если (input_value & 1)
9380     Если ( !ret.empty())
9380       Вызывает ret.append("|")
9381     Вызывает ret.append(string_VkVideoDecodeH264PictureLayoutFlagBitsKHR(static_cast<VkVideoDecodeH264PictureLayoutFlagBitsKHR>(1U << index)))
9383   Операция — ++index
9384   Обновляет input_value операцией >>= с 1
9386 Если (ret.empty())
9386   Вызывает ret.append("VkVideoDecodeH264PictureLayoutFlagsKHR(0)")
9387 Возвращает ret
```

<a id="sym-1943168"></a>

## string_VkPerformanceCounterDescriptionFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9390 · function

```
const char * string_VkPerformanceCounterDescriptionFlagBitsKHR(VkPerformanceCounterDescriptionFlagBitsKHR input_value)
```

AST · строки 9390–9399

```
9391 Выбор ветви — switch (input_value)
9392   Ветка VK_PERFORMANCE_COUNTER_DESCRIPTION_PERFORMANCE_IMPACTING_BIT_KHR
9393     Возвращает "VK_PERFORMANCE_COUNTER_DESCRIPTION_PERFORMANCE_IMPACTING_BIT_KHR"
9394   Ветка VK_PERFORMANCE_COUNTER_DESCRIPTION_CONCURRENTLY_IMPACTED_BIT_KHR
9395     Возвращает "VK_PERFORMANCE_COUNTER_DESCRIPTION_CONCURRENTLY_IMPACTED_BIT_KHR"
9396   Ветка default
9397     Возвращает "Unhandled VkPerformanceCounterDescriptionFlagBitsKHR"
```

<a id="sym-1943169"></a>

## string_VkPerformanceCounterDescriptionFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9402 · function

```
std::string string_VkPerformanceCounterDescriptionFlagsKHR(VkPerformanceCounterDescriptionFlagsKHR input_value)
```

AST · строки 9402–9415

```
9403 Объявляет — std::string ret;
9404 Объявляет — int index = 0;
9405 Цикл с условием — while(input_value)
9406   Если (input_value & 1)
9407     Если ( !ret.empty())
9407       Вызывает ret.append("|")
9408     Вызывает ret.append(string_VkPerformanceCounterDescriptionFlagBitsKHR(static_cast<VkPerformanceCounterDescriptionFlagBitsKHR>(1U << index)))
9410   Операция — ++index
9411   Обновляет input_value операцией >>= с 1
9413 Если (ret.empty())
9413   Вызывает ret.append("VkPerformanceCounterDescriptionFlagsKHR(0)")
9414 Возвращает ret
```

<a id="sym-1943170"></a>

## string_VkVideoEncodeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9417 · function

```
const char * string_VkVideoEncodeFlagBitsKHR(VkVideoEncodeFlagBitsKHR input_value)
```

AST · строки 9417–9428

```
9418 Выбор ветви — switch (input_value)
9419   Ветка VK_VIDEO_ENCODE_INTRA_REFRESH_BIT_KHR
9420     Возвращает "VK_VIDEO_ENCODE_INTRA_REFRESH_BIT_KHR"
9421   Ветка VK_VIDEO_ENCODE_WITH_QUANTIZATION_DELTA_MAP_BIT_KHR
9422     Возвращает "VK_VIDEO_ENCODE_WITH_QUANTIZATION_DELTA_MAP_BIT_KHR"
9423   Ветка VK_VIDEO_ENCODE_WITH_EMPHASIS_MAP_BIT_KHR
9424     Возвращает "VK_VIDEO_ENCODE_WITH_EMPHASIS_MAP_BIT_KHR"
9425   Ветка default
9426     Возвращает "Unhandled VkVideoEncodeFlagBitsKHR"
```

<a id="sym-1943171"></a>

## string_VkVideoEncodeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9431 · function

```
std::string string_VkVideoEncodeFlagsKHR(VkVideoEncodeFlagsKHR input_value)
```

AST · строки 9431–9444

```
9432 Объявляет — std::string ret;
9433 Объявляет — int index = 0;
9434 Цикл с условием — while(input_value)
9435   Если (input_value & 1)
9436     Если ( !ret.empty())
9436       Вызывает ret.append("|")
9437     Вызывает ret.append(string_VkVideoEncodeFlagBitsKHR(static_cast<VkVideoEncodeFlagBitsKHR>(1U << index)))
9439   Операция — ++index
9440   Обновляет input_value операцией >>= с 1
9442 Если (ret.empty())
9442   Вызывает ret.append("VkVideoEncodeFlagsKHR(0)")
9443 Возвращает ret
```

<a id="sym-1943172"></a>

## string_VkVideoEncodeCapabilityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9446 · function

```
const char * string_VkVideoEncodeCapabilityFlagBitsKHR(VkVideoEncodeCapabilityFlagBitsKHR input_value)
```

AST · строки 9446–9459

```
9447 Выбор ветви — switch (input_value)
9448   Ветка VK_VIDEO_ENCODE_CAPABILITY_PRECEDING_EXTERNALLY_ENCODED_BYTES_BIT_KHR
9449     Возвращает "VK_VIDEO_ENCODE_CAPABILITY_PRECEDING_EXTERNALLY_ENCODED_BYTES_BIT_KHR"
9450   Ветка VK_VIDEO_ENCODE_CAPABILITY_INSUFFICIENT_BITSTREAM_BUFFER_RANGE_DETECTION_BIT_KHR
9451     Возвращает "VK_VIDEO_ENCODE_CAPABILITY_INSUFFICIENT_BITSTREAM_BUFFER_RANGE_DETECTION_BIT_KHR"
9452   Ветка VK_VIDEO_ENCODE_CAPABILITY_QUANTIZATION_DELTA_MAP_BIT_KHR
9453     Возвращает "VK_VIDEO_ENCODE_CAPABILITY_QUANTIZATION_DELTA_MAP_BIT_KHR"
9454   Ветка VK_VIDEO_ENCODE_CAPABILITY_EMPHASIS_MAP_BIT_KHR
9455     Возвращает "VK_VIDEO_ENCODE_CAPABILITY_EMPHASIS_MAP_BIT_KHR"
9456   Ветка default
9457     Возвращает "Unhandled VkVideoEncodeCapabilityFlagBitsKHR"
```

<a id="sym-1943173"></a>

## string_VkVideoEncodeCapabilityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9462 · function

```
std::string string_VkVideoEncodeCapabilityFlagsKHR(VkVideoEncodeCapabilityFlagsKHR input_value)
```

AST · строки 9462–9475

```
9463 Объявляет — std::string ret;
9464 Объявляет — int index = 0;
9465 Цикл с условием — while(input_value)
9466   Если (input_value & 1)
9467     Если ( !ret.empty())
9467       Вызывает ret.append("|")
9468     Вызывает ret.append(string_VkVideoEncodeCapabilityFlagBitsKHR(static_cast<VkVideoEncodeCapabilityFlagBitsKHR>(1U << index)))
9470   Операция — ++index
9471   Обновляет input_value операцией >>= с 1
9473 Если (ret.empty())
9473   Вызывает ret.append("VkVideoEncodeCapabilityFlagsKHR(0)")
9474 Возвращает ret
```

<a id="sym-1943174"></a>

## string_VkVideoEncodeRateControlModeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9477 · function

```
const char * string_VkVideoEncodeRateControlModeFlagBitsKHR(VkVideoEncodeRateControlModeFlagBitsKHR input_value)
```

AST · строки 9477–9490

```
9478 Выбор ветви — switch (input_value)
9479   Ветка VK_VIDEO_ENCODE_RATE_CONTROL_MODE_DEFAULT_KHR
9480     Возвращает "VK_VIDEO_ENCODE_RATE_CONTROL_MODE_DEFAULT_KHR"
9481   Ветка VK_VIDEO_ENCODE_RATE_CONTROL_MODE_DISABLED_BIT_KHR
9482     Возвращает "VK_VIDEO_ENCODE_RATE_CONTROL_MODE_DISABLED_BIT_KHR"
9483   Ветка VK_VIDEO_ENCODE_RATE_CONTROL_MODE_CBR_BIT_KHR
9484     Возвращает "VK_VIDEO_ENCODE_RATE_CONTROL_MODE_CBR_BIT_KHR"
9485   Ветка VK_VIDEO_ENCODE_RATE_CONTROL_MODE_VBR_BIT_KHR
9486     Возвращает "VK_VIDEO_ENCODE_RATE_CONTROL_MODE_VBR_BIT_KHR"
9487   Ветка default
9488     Возвращает "Unhandled VkVideoEncodeRateControlModeFlagBitsKHR"
```

<a id="sym-1943175"></a>

## string_VkVideoEncodeRateControlModeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9493 · function

```
std::string string_VkVideoEncodeRateControlModeFlagsKHR(VkVideoEncodeRateControlModeFlagsKHR input_value)
```

AST · строки 9493–9506

```
9494 Объявляет — std::string ret;
9495 Объявляет — int index = 0;
9496 Цикл с условием — while(input_value)
9497   Если (input_value & 1)
9498     Если ( !ret.empty())
9498       Вызывает ret.append("|")
9499     Вызывает ret.append(string_VkVideoEncodeRateControlModeFlagBitsKHR(static_cast<VkVideoEncodeRateControlModeFlagBitsKHR>(1U << index)))
9501   Операция — ++index
9502   Обновляет input_value операцией >>= с 1
9504 Если (ret.empty())
9504   Вызывает ret.append("VkVideoEncodeRateControlModeFlagsKHR(0)")
9505 Возвращает ret
```

<a id="sym-1943176"></a>

## string_VkVideoEncodeFeedbackFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9508 · function

```
const char * string_VkVideoEncodeFeedbackFlagBitsKHR(VkVideoEncodeFeedbackFlagBitsKHR input_value)
```

AST · строки 9508–9519

```
9509 Выбор ветви — switch (input_value)
9510   Ветка VK_VIDEO_ENCODE_FEEDBACK_BITSTREAM_BUFFER_OFFSET_BIT_KHR
9511     Возвращает "VK_VIDEO_ENCODE_FEEDBACK_BITSTREAM_BUFFER_OFFSET_BIT_KHR"
9512   Ветка VK_VIDEO_ENCODE_FEEDBACK_BITSTREAM_BYTES_WRITTEN_BIT_KHR
9513     Возвращает "VK_VIDEO_ENCODE_FEEDBACK_BITSTREAM_BYTES_WRITTEN_BIT_KHR"
9514   Ветка VK_VIDEO_ENCODE_FEEDBACK_BITSTREAM_HAS_OVERRIDES_BIT_KHR
9515     Возвращает "VK_VIDEO_ENCODE_FEEDBACK_BITSTREAM_HAS_OVERRIDES_BIT_KHR"
9516   Ветка default
9517     Возвращает "Unhandled VkVideoEncodeFeedbackFlagBitsKHR"
```

<a id="sym-1943177"></a>

## string_VkVideoEncodeFeedbackFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9522 · function

```
std::string string_VkVideoEncodeFeedbackFlagsKHR(VkVideoEncodeFeedbackFlagsKHR input_value)
```

AST · строки 9522–9535

```
9523 Объявляет — std::string ret;
9524 Объявляет — int index = 0;
9525 Цикл с условием — while(input_value)
9526   Если (input_value & 1)
9527     Если ( !ret.empty())
9527       Вызывает ret.append("|")
9528     Вызывает ret.append(string_VkVideoEncodeFeedbackFlagBitsKHR(static_cast<VkVideoEncodeFeedbackFlagBitsKHR>(1U << index)))
9530   Операция — ++index
9531   Обновляет input_value операцией >>= с 1
9533 Если (ret.empty())
9533   Вызывает ret.append("VkVideoEncodeFeedbackFlagsKHR(0)")
9534 Возвращает ret
```

<a id="sym-1943178"></a>

## string_VkVideoEncodeUsageFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9537 · function

```
const char * string_VkVideoEncodeUsageFlagBitsKHR(VkVideoEncodeUsageFlagBitsKHR input_value)
```

AST · строки 9537–9552

```
9538 Выбор ветви — switch (input_value)
9539   Ветка VK_VIDEO_ENCODE_USAGE_DEFAULT_KHR
9540     Возвращает "VK_VIDEO_ENCODE_USAGE_DEFAULT_KHR"
9541   Ветка VK_VIDEO_ENCODE_USAGE_TRANSCODING_BIT_KHR
9542     Возвращает "VK_VIDEO_ENCODE_USAGE_TRANSCODING_BIT_KHR"
9543   Ветка VK_VIDEO_ENCODE_USAGE_STREAMING_BIT_KHR
9544     Возвращает "VK_VIDEO_ENCODE_USAGE_STREAMING_BIT_KHR"
9545   Ветка VK_VIDEO_ENCODE_USAGE_RECORDING_BIT_KHR
9546     Возвращает "VK_VIDEO_ENCODE_USAGE_RECORDING_BIT_KHR"
9547   Ветка VK_VIDEO_ENCODE_USAGE_CONFERENCING_BIT_KHR
9548     Возвращает "VK_VIDEO_ENCODE_USAGE_CONFERENCING_BIT_KHR"
9549   Ветка default
9550     Возвращает "Unhandled VkVideoEncodeUsageFlagBitsKHR"
```

<a id="sym-1943179"></a>

## string_VkVideoEncodeUsageFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9555 · function

```
std::string string_VkVideoEncodeUsageFlagsKHR(VkVideoEncodeUsageFlagsKHR input_value)
```

AST · строки 9555–9568

```
9556 Объявляет — std::string ret;
9557 Объявляет — int index = 0;
9558 Цикл с условием — while(input_value)
9559   Если (input_value & 1)
9560     Если ( !ret.empty())
9560       Вызывает ret.append("|")
9561     Вызывает ret.append(string_VkVideoEncodeUsageFlagBitsKHR(static_cast<VkVideoEncodeUsageFlagBitsKHR>(1U << index)))
9563   Операция — ++index
9564   Обновляет input_value операцией >>= с 1
9566 Если (ret.empty())
9566   Вызывает ret.append("VkVideoEncodeUsageFlagsKHR(0)")
9567 Возвращает ret
```

<a id="sym-1943180"></a>

## string_VkVideoEncodeContentFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9570 · function

```
const char * string_VkVideoEncodeContentFlagBitsKHR(VkVideoEncodeContentFlagBitsKHR input_value)
```

AST · строки 9570–9583

```
9571 Выбор ветви — switch (input_value)
9572   Ветка VK_VIDEO_ENCODE_CONTENT_DEFAULT_KHR
9573     Возвращает "VK_VIDEO_ENCODE_CONTENT_DEFAULT_KHR"
9574   Ветка VK_VIDEO_ENCODE_CONTENT_CAMERA_BIT_KHR
9575     Возвращает "VK_VIDEO_ENCODE_CONTENT_CAMERA_BIT_KHR"
9576   Ветка VK_VIDEO_ENCODE_CONTENT_DESKTOP_BIT_KHR
9577     Возвращает "VK_VIDEO_ENCODE_CONTENT_DESKTOP_BIT_KHR"
9578   Ветка VK_VIDEO_ENCODE_CONTENT_RENDERED_BIT_KHR
9579     Возвращает "VK_VIDEO_ENCODE_CONTENT_RENDERED_BIT_KHR"
9580   Ветка default
9581     Возвращает "Unhandled VkVideoEncodeContentFlagBitsKHR"
```

<a id="sym-1943181"></a>

## string_VkVideoEncodeContentFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9586 · function

```
std::string string_VkVideoEncodeContentFlagsKHR(VkVideoEncodeContentFlagsKHR input_value)
```

AST · строки 9586–9599

```
9587 Объявляет — std::string ret;
9588 Объявляет — int index = 0;
9589 Цикл с условием — while(input_value)
9590   Если (input_value & 1)
9591     Если ( !ret.empty())
9591       Вызывает ret.append("|")
9592     Вызывает ret.append(string_VkVideoEncodeContentFlagBitsKHR(static_cast<VkVideoEncodeContentFlagBitsKHR>(1U << index)))
9594   Операция — ++index
9595   Обновляет input_value операцией >>= с 1
9597 Если (ret.empty())
9597   Вызывает ret.append("VkVideoEncodeContentFlagsKHR(0)")
9598 Возвращает ret
```

<a id="sym-1943182"></a>

## string_VkPresentScalingFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9601 · function

```
const char * string_VkPresentScalingFlagBitsKHR(VkPresentScalingFlagBitsKHR input_value)
```

AST · строки 9601–9612

```
9602 Выбор ветви — switch (input_value)
9603   Ветка VK_PRESENT_SCALING_ONE_TO_ONE_BIT_KHR
9604     Возвращает "VK_PRESENT_SCALING_ONE_TO_ONE_BIT_KHR"
9605   Ветка VK_PRESENT_SCALING_ASPECT_RATIO_STRETCH_BIT_KHR
9606     Возвращает "VK_PRESENT_SCALING_ASPECT_RATIO_STRETCH_BIT_KHR"
9607   Ветка VK_PRESENT_SCALING_STRETCH_BIT_KHR
9608     Возвращает "VK_PRESENT_SCALING_STRETCH_BIT_KHR"
9609   Ветка default
9610     Возвращает "Unhandled VkPresentScalingFlagBitsKHR"
```

<a id="sym-1943183"></a>

## string_VkPresentScalingFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9615 · function

```
std::string string_VkPresentScalingFlagsKHR(VkPresentScalingFlagsKHR input_value)
```

AST · строки 9615–9628

```
9616 Объявляет — std::string ret;
9617 Объявляет — int index = 0;
9618 Цикл с условием — while(input_value)
9619   Если (input_value & 1)
9620     Если ( !ret.empty())
9620       Вызывает ret.append("|")
9621     Вызывает ret.append(string_VkPresentScalingFlagBitsKHR(static_cast<VkPresentScalingFlagBitsKHR>(1U << index)))
9623   Операция — ++index
9624   Обновляет input_value операцией >>= с 1
9626 Если (ret.empty())
9626   Вызывает ret.append("VkPresentScalingFlagsKHR(0)")
9627 Возвращает ret
```

<a id="sym-1943184"></a>

## string_VkPresentGravityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9630 · function

```
const char * string_VkPresentGravityFlagBitsKHR(VkPresentGravityFlagBitsKHR input_value)
```

AST · строки 9630–9641

```
9631 Выбор ветви — switch (input_value)
9632   Ветка VK_PRESENT_GRAVITY_MIN_BIT_KHR
9633     Возвращает "VK_PRESENT_GRAVITY_MIN_BIT_KHR"
9634   Ветка VK_PRESENT_GRAVITY_MAX_BIT_KHR
9635     Возвращает "VK_PRESENT_GRAVITY_MAX_BIT_KHR"
9636   Ветка VK_PRESENT_GRAVITY_CENTERED_BIT_KHR
9637     Возвращает "VK_PRESENT_GRAVITY_CENTERED_BIT_KHR"
9638   Ветка default
9639     Возвращает "Unhandled VkPresentGravityFlagBitsKHR"
```

<a id="sym-1943185"></a>

## string_VkPresentGravityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9644 · function

```
std::string string_VkPresentGravityFlagsKHR(VkPresentGravityFlagsKHR input_value)
```

AST · строки 9644–9657

```
9645 Объявляет — std::string ret;
9646 Объявляет — int index = 0;
9647 Цикл с условием — while(input_value)
9648   Если (input_value & 1)
9649     Если ( !ret.empty())
9649       Вызывает ret.append("|")
9650     Вызывает ret.append(string_VkPresentGravityFlagBitsKHR(static_cast<VkPresentGravityFlagBitsKHR>(1U << index)))
9652   Операция — ++index
9653   Обновляет input_value операцией >>= с 1
9655 Если (ret.empty())
9655   Вызывает ret.append("VkPresentGravityFlagsKHR(0)")
9656 Возвращает ret
```

<a id="sym-1943186"></a>

## string_VkVideoEncodeAV1CapabilityFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9659 · function

```
const char * string_VkVideoEncodeAV1CapabilityFlagBitsKHR(VkVideoEncodeAV1CapabilityFlagBitsKHR input_value)
```

AST · строки 9659–9676

```
9660 Выбор ветви — switch (input_value)
9661   Ветка VK_VIDEO_ENCODE_AV1_CAPABILITY_PER_RATE_CONTROL_GROUP_MIN_MAX_Q_INDEX_BIT_KHR
9662     Возвращает "VK_VIDEO_ENCODE_AV1_CAPABILITY_PER_RATE_CONTROL_GROUP_MIN_MAX_Q_INDEX_BIT_KHR"
9663   Ветка VK_VIDEO_ENCODE_AV1_CAPABILITY_GENERATE_OBU_EXTENSION_HEADER_BIT_KHR
9664     Возвращает "VK_VIDEO_ENCODE_AV1_CAPABILITY_GENERATE_OBU_EXTENSION_HEADER_BIT_KHR"
9665   Ветка VK_VIDEO_ENCODE_AV1_CAPABILITY_PRIMARY_REFERENCE_CDF_ONLY_BIT_KHR
9666     Возвращает "VK_VIDEO_ENCODE_AV1_CAPABILITY_PRIMARY_REFERENCE_CDF_ONLY_BIT_KHR"
9667   Ветка VK_VIDEO_ENCODE_AV1_CAPABILITY_FRAME_SIZE_OVERRIDE_BIT_KHR
9668     Возвращает "VK_VIDEO_ENCODE_AV1_CAPABILITY_FRAME_SIZE_OVERRIDE_BIT_KHR"
9669   Ветка VK_VIDEO_ENCODE_AV1_CAPABILITY_MOTION_VECTOR_SCALING_BIT_KHR
9670     Возвращает "VK_VIDEO_ENCODE_AV1_CAPABILITY_MOTION_VECTOR_SCALING_BIT_KHR"
9671   Ветка VK_VIDEO_ENCODE_AV1_CAPABILITY_COMPOUND_PREDICTION_INTRA_REFRESH_BIT_KHR
9672     Возвращает "VK_VIDEO_ENCODE_AV1_CAPABILITY_COMPOUND_PREDICTION_INTRA_REFRESH_BIT_KHR"
9673   Ветка default
9674     Возвращает "Unhandled VkVideoEncodeAV1CapabilityFlagBitsKHR"
```

<a id="sym-1943187"></a>

## string_VkVideoEncodeAV1CapabilityFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9679 · function

```
std::string string_VkVideoEncodeAV1CapabilityFlagsKHR(VkVideoEncodeAV1CapabilityFlagsKHR input_value)
```

AST · строки 9679–9692

```
9680 Объявляет — std::string ret;
9681 Объявляет — int index = 0;
9682 Цикл с условием — while(input_value)
9683   Если (input_value & 1)
9684     Если ( !ret.empty())
9684       Вызывает ret.append("|")
9685     Вызывает ret.append(string_VkVideoEncodeAV1CapabilityFlagBitsKHR(static_cast<VkVideoEncodeAV1CapabilityFlagBitsKHR>(1U << index)))
9687   Операция — ++index
9688   Обновляет input_value операцией >>= с 1
9690 Если (ret.empty())
9690   Вызывает ret.append("VkVideoEncodeAV1CapabilityFlagsKHR(0)")
9691 Возвращает ret
```

<a id="sym-1943188"></a>

## string_VkVideoEncodeAV1StdFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9694 · function

```
const char * string_VkVideoEncodeAV1StdFlagBitsKHR(VkVideoEncodeAV1StdFlagBitsKHR input_value)
```

AST · строки 9694–9707

```
9695 Выбор ветви — switch (input_value)
9696   Ветка VK_VIDEO_ENCODE_AV1_STD_UNIFORM_TILE_SPACING_FLAG_SET_BIT_KHR
9697     Возвращает "VK_VIDEO_ENCODE_AV1_STD_UNIFORM_TILE_SPACING_FLAG_SET_BIT_KHR"
9698   Ветка VK_VIDEO_ENCODE_AV1_STD_SKIP_MODE_PRESENT_UNSET_BIT_KHR
9699     Возвращает "VK_VIDEO_ENCODE_AV1_STD_SKIP_MODE_PRESENT_UNSET_BIT_KHR"
9700   Ветка VK_VIDEO_ENCODE_AV1_STD_PRIMARY_REF_FRAME_BIT_KHR
9701     Возвращает "VK_VIDEO_ENCODE_AV1_STD_PRIMARY_REF_FRAME_BIT_KHR"
9702   Ветка VK_VIDEO_ENCODE_AV1_STD_DELTA_Q_BIT_KHR
9703     Возвращает "VK_VIDEO_ENCODE_AV1_STD_DELTA_Q_BIT_KHR"
9704   Ветка default
9705     Возвращает "Unhandled VkVideoEncodeAV1StdFlagBitsKHR"
```

<a id="sym-1943189"></a>

## string_VkVideoEncodeAV1StdFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9710 · function

```
std::string string_VkVideoEncodeAV1StdFlagsKHR(VkVideoEncodeAV1StdFlagsKHR input_value)
```

AST · строки 9710–9723

```
9711 Объявляет — std::string ret;
9712 Объявляет — int index = 0;
9713 Цикл с условием — while(input_value)
9714   Если (input_value & 1)
9715     Если ( !ret.empty())
9715       Вызывает ret.append("|")
9716     Вызывает ret.append(string_VkVideoEncodeAV1StdFlagBitsKHR(static_cast<VkVideoEncodeAV1StdFlagBitsKHR>(1U << index)))
9718   Операция — ++index
9719   Обновляет input_value операцией >>= с 1
9721 Если (ret.empty())
9721   Вызывает ret.append("VkVideoEncodeAV1StdFlagsKHR(0)")
9722 Возвращает ret
```

<a id="sym-1943190"></a>

## string_VkVideoEncodeAV1SuperblockSizeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9725 · function

```
const char * string_VkVideoEncodeAV1SuperblockSizeFlagBitsKHR(VkVideoEncodeAV1SuperblockSizeFlagBitsKHR input_value)
```

AST · строки 9725–9734

```
9726 Выбор ветви — switch (input_value)
9727   Ветка VK_VIDEO_ENCODE_AV1_SUPERBLOCK_SIZE_64_BIT_KHR
9728     Возвращает "VK_VIDEO_ENCODE_AV1_SUPERBLOCK_SIZE_64_BIT_KHR"
9729   Ветка VK_VIDEO_ENCODE_AV1_SUPERBLOCK_SIZE_128_BIT_KHR
9730     Возвращает "VK_VIDEO_ENCODE_AV1_SUPERBLOCK_SIZE_128_BIT_KHR"
9731   Ветка default
9732     Возвращает "Unhandled VkVideoEncodeAV1SuperblockSizeFlagBitsKHR"
```

<a id="sym-1943191"></a>

## string_VkVideoEncodeAV1SuperblockSizeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9737 · function

```
std::string string_VkVideoEncodeAV1SuperblockSizeFlagsKHR(VkVideoEncodeAV1SuperblockSizeFlagsKHR input_value)
```

AST · строки 9737–9750

```
9738 Объявляет — std::string ret;
9739 Объявляет — int index = 0;
9740 Цикл с условием — while(input_value)
9741   Если (input_value & 1)
9742     Если ( !ret.empty())
9742       Вызывает ret.append("|")
9743     Вызывает ret.append(string_VkVideoEncodeAV1SuperblockSizeFlagBitsKHR(static_cast<VkVideoEncodeAV1SuperblockSizeFlagBitsKHR>(1U << index)))
9745   Операция — ++index
9746   Обновляет input_value операцией >>= с 1
9748 Если (ret.empty())
9748   Вызывает ret.append("VkVideoEncodeAV1SuperblockSizeFlagsKHR(0)")
9749 Возвращает ret
```

<a id="sym-1943192"></a>

## string_VkVideoEncodeAV1RateControlFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9752 · function

```
const char * string_VkVideoEncodeAV1RateControlFlagBitsKHR(VkVideoEncodeAV1RateControlFlagBitsKHR input_value)
```

AST · строки 9752–9765

```
9753 Выбор ветви — switch (input_value)
9754   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_REGULAR_GOP_BIT_KHR
9755     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_REGULAR_GOP_BIT_KHR"
9756   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_TEMPORAL_LAYER_PATTERN_DYADIC_BIT_KHR
9757     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_TEMPORAL_LAYER_PATTERN_DYADIC_BIT_KHR"
9758   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_REFERENCE_PATTERN_FLAT_BIT_KHR
9759     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_REFERENCE_PATTERN_FLAT_BIT_KHR"
9760   Ветка VK_VIDEO_ENCODE_AV1_RATE_CONTROL_REFERENCE_PATTERN_DYADIC_BIT_KHR
9761     Возвращает "VK_VIDEO_ENCODE_AV1_RATE_CONTROL_REFERENCE_PATTERN_DYADIC_BIT_KHR"
9762   Ветка default
9763     Возвращает "Unhandled VkVideoEncodeAV1RateControlFlagBitsKHR"
```

<a id="sym-1943193"></a>

## string_VkVideoEncodeAV1RateControlFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9768 · function

```
std::string string_VkVideoEncodeAV1RateControlFlagsKHR(VkVideoEncodeAV1RateControlFlagsKHR input_value)
```

AST · строки 9768–9781

```
9769 Объявляет — std::string ret;
9770 Объявляет — int index = 0;
9771 Цикл с условием — while(input_value)
9772   Если (input_value & 1)
9773     Если ( !ret.empty())
9773       Вызывает ret.append("|")
9774     Вызывает ret.append(string_VkVideoEncodeAV1RateControlFlagBitsKHR(static_cast<VkVideoEncodeAV1RateControlFlagBitsKHR>(1U << index)))
9776   Операция — ++index
9777   Обновляет input_value операцией >>= с 1
9779 Если (ret.empty())
9779   Вызывает ret.append("VkVideoEncodeAV1RateControlFlagsKHR(0)")
9780 Возвращает ret
```

<a id="sym-1943194"></a>

## string_VkAddressCopyFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9783 · function

```
const char * string_VkAddressCopyFlagBitsKHR(VkAddressCopyFlagBitsKHR input_value)
```

AST · строки 9783–9794

```
9784 Выбор ветви — switch (input_value)
9785   Ветка VK_ADDRESS_COPY_DEVICE_LOCAL_BIT_KHR
9786     Возвращает "VK_ADDRESS_COPY_DEVICE_LOCAL_BIT_KHR"
9787   Ветка VK_ADDRESS_COPY_SPARSE_BIT_KHR
9788     Возвращает "VK_ADDRESS_COPY_SPARSE_BIT_KHR"
9789   Ветка VK_ADDRESS_COPY_PROTECTED_BIT_KHR
9790     Возвращает "VK_ADDRESS_COPY_PROTECTED_BIT_KHR"
9791   Ветка default
9792     Возвращает "Unhandled VkAddressCopyFlagBitsKHR"
```

<a id="sym-1943195"></a>

## string_VkAddressCopyFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9797 · function

```
std::string string_VkAddressCopyFlagsKHR(VkAddressCopyFlagsKHR input_value)
```

AST · строки 9797–9810

```
9798 Объявляет — std::string ret;
9799 Объявляет — int index = 0;
9800 Цикл с условием — while(input_value)
9801   Если (input_value & 1)
9802     Если ( !ret.empty())
9802       Вызывает ret.append("|")
9803     Вызывает ret.append(string_VkAddressCopyFlagBitsKHR(static_cast<VkAddressCopyFlagBitsKHR>(1U << index)))
9805   Операция — ++index
9806   Обновляет input_value операцией >>= с 1
9808 Если (ret.empty())
9808   Вызывает ret.append("VkAddressCopyFlagsKHR(0)")
9809 Возвращает ret
```

<a id="sym-1943196"></a>

## string_VkVideoEncodeIntraRefreshModeFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9812 · function

```
const char * string_VkVideoEncodeIntraRefreshModeFlagBitsKHR(VkVideoEncodeIntraRefreshModeFlagBitsKHR input_value)
```

AST · строки 9812–9827

```
9813 Выбор ветви — switch (input_value)
9814   Ветка VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_NONE_KHR
9815     Возвращает "VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_NONE_KHR"
9816   Ветка VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_PER_PICTURE_PARTITION_BIT_KHR
9817     Возвращает "VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_PER_PICTURE_PARTITION_BIT_KHR"
9818   Ветка VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_BLOCK_BASED_BIT_KHR
9819     Возвращает "VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_BLOCK_BASED_BIT_KHR"
9820   Ветка VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_BLOCK_ROW_BASED_BIT_KHR
9821     Возвращает "VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_BLOCK_ROW_BASED_BIT_KHR"
9822   Ветка VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_BLOCK_COLUMN_BASED_BIT_KHR
9823     Возвращает "VK_VIDEO_ENCODE_INTRA_REFRESH_MODE_BLOCK_COLUMN_BASED_BIT_KHR"
9824   Ветка default
9825     Возвращает "Unhandled VkVideoEncodeIntraRefreshModeFlagBitsKHR"
```

<a id="sym-1943197"></a>

## string_VkVideoEncodeIntraRefreshModeFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9830 · function

```
std::string string_VkVideoEncodeIntraRefreshModeFlagsKHR(VkVideoEncodeIntraRefreshModeFlagsKHR input_value)
```

AST · строки 9830–9843

```
9831 Объявляет — std::string ret;
9832 Объявляет — int index = 0;
9833 Цикл с условием — while(input_value)
9834   Если (input_value & 1)
9835     Если ( !ret.empty())
9835       Вызывает ret.append("|")
9836     Вызывает ret.append(string_VkVideoEncodeIntraRefreshModeFlagBitsKHR(static_cast<VkVideoEncodeIntraRefreshModeFlagBitsKHR>(1U << index)))
9838   Операция — ++index
9839   Обновляет input_value операцией >>= с 1
9841 Если (ret.empty())
9841   Вызывает ret.append("VkVideoEncodeIntraRefreshModeFlagsKHR(0)")
9842 Возвращает ret
```

<a id="sym-1943198"></a>

## string_VkAccessFlagBits3KHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9845 · function

```
const char * string_VkAccessFlagBits3KHR(uint64_t input_value)
```

AST · строки 9845–9848

```
9846 Если (input_value == VK_ACCESS_3_NONE_KHR)
9846   Возвращает "VK_ACCESS_3_NONE_KHR"
9847 Возвращает "Unhandled VkAccessFlagBits3KHR"
```

<a id="sym-1943199"></a>

## string_VkAccessFlags3KHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9851 · function

```
std::string string_VkAccessFlags3KHR(VkAccessFlags3KHR input_value)
```

AST · строки 9851–9864

```
9852 Объявляет — std::string ret;
9853 Объявляет — int index = 0;
9854 Цикл с условием — while(input_value)
9855   Если (input_value & 1)
9856     Если ( !ret.empty())
9856       Вызывает ret.append("|")
9857     Вызывает ret.append(string_VkAccessFlagBits3KHR(static_cast<uint64_t>(1ULL << index)))
9859   Операция — ++index
9860   Обновляет input_value операцией >>= с 1
9862 Если (ret.empty())
9862   Вызывает ret.append("VkAccessFlags3KHR(0)")
9863 Возвращает ret
```

<a id="sym-1943200"></a>

## string_VkRenderingAttachmentFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9866 · function

```
const char * string_VkRenderingAttachmentFlagBitsKHR(VkRenderingAttachmentFlagBitsKHR input_value)
```

AST · строки 9866–9877

```
9867 Выбор ветви — switch (input_value)
9868   Ветка VK_RENDERING_ATTACHMENT_INPUT_ATTACHMENT_FEEDBACK_BIT_KHR
9869     Возвращает "VK_RENDERING_ATTACHMENT_INPUT_ATTACHMENT_FEEDBACK_BIT_KHR"
9870   Ветка VK_RENDERING_ATTACHMENT_RESOLVE_SKIP_TRANSFER_FUNCTION_BIT_KHR
9871     Возвращает "VK_RENDERING_ATTACHMENT_RESOLVE_SKIP_TRANSFER_FUNCTION_BIT_KHR"
9872   Ветка VK_RENDERING_ATTACHMENT_RESOLVE_ENABLE_TRANSFER_FUNCTION_BIT_KHR
9873     Возвращает "VK_RENDERING_ATTACHMENT_RESOLVE_ENABLE_TRANSFER_FUNCTION_BIT_KHR"
9874   Ветка default
9875     Возвращает "Unhandled VkRenderingAttachmentFlagBitsKHR"
```

<a id="sym-1943201"></a>

## string_VkRenderingAttachmentFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9880 · function

```
std::string string_VkRenderingAttachmentFlagsKHR(VkRenderingAttachmentFlagsKHR input_value)
```

AST · строки 9880–9893

```
9881 Объявляет — std::string ret;
9882 Объявляет — int index = 0;
9883 Цикл с условием — while(input_value)
9884   Если (input_value & 1)
9885     Если ( !ret.empty())
9885       Вызывает ret.append("|")
9886     Вызывает ret.append(string_VkRenderingAttachmentFlagBitsKHR(static_cast<VkRenderingAttachmentFlagBitsKHR>(1U << index)))
9888   Операция — ++index
9889   Обновляет input_value операцией >>= с 1
9891 Если (ret.empty())
9891   Вызывает ret.append("VkRenderingAttachmentFlagsKHR(0)")
9892 Возвращает ret
```

<a id="sym-1943202"></a>

## string_VkResolveImageFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9895 · function

```
const char * string_VkResolveImageFlagBitsKHR(VkResolveImageFlagBitsKHR input_value)
```

AST · строки 9895–9904

```
9896 Выбор ветви — switch (input_value)
9897   Ветка VK_RESOLVE_IMAGE_SKIP_TRANSFER_FUNCTION_BIT_KHR
9898     Возвращает "VK_RESOLVE_IMAGE_SKIP_TRANSFER_FUNCTION_BIT_KHR"
9899   Ветка VK_RESOLVE_IMAGE_ENABLE_TRANSFER_FUNCTION_BIT_KHR
9900     Возвращает "VK_RESOLVE_IMAGE_ENABLE_TRANSFER_FUNCTION_BIT_KHR"
9901   Ветка default
9902     Возвращает "Unhandled VkResolveImageFlagBitsKHR"
```

<a id="sym-1943203"></a>

## string_VkResolveImageFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9907 · function

```
std::string string_VkResolveImageFlagsKHR(VkResolveImageFlagsKHR input_value)
```

AST · строки 9907–9920

```
9908 Объявляет — std::string ret;
9909 Объявляет — int index = 0;
9910 Цикл с условием — while(input_value)
9911   Если (input_value & 1)
9912     Если ( !ret.empty())
9912       Вызывает ret.append("|")
9913     Вызывает ret.append(string_VkResolveImageFlagBitsKHR(static_cast<VkResolveImageFlagBitsKHR>(1U << index)))
9915   Операция — ++index
9916   Обновляет input_value операцией >>= с 1
9918 Если (ret.empty())
9918   Вызывает ret.append("VkResolveImageFlagsKHR(0)")
9919 Возвращает ret
```

<a id="sym-1943204"></a>

## string_VkDebugReportFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9922 · function

```
const char * string_VkDebugReportFlagBitsEXT(VkDebugReportFlagBitsEXT input_value)
```

AST · строки 9922–9937

```
9923 Выбор ветви — switch (input_value)
9924   Ветка VK_DEBUG_REPORT_INFORMATION_BIT_EXT
9925     Возвращает "VK_DEBUG_REPORT_INFORMATION_BIT_EXT"
9926   Ветка VK_DEBUG_REPORT_WARNING_BIT_EXT
9927     Возвращает "VK_DEBUG_REPORT_WARNING_BIT_EXT"
9928   Ветка VK_DEBUG_REPORT_PERFORMANCE_WARNING_BIT_EXT
9929     Возвращает "VK_DEBUG_REPORT_PERFORMANCE_WARNING_BIT_EXT"
9930   Ветка VK_DEBUG_REPORT_ERROR_BIT_EXT
9931     Возвращает "VK_DEBUG_REPORT_ERROR_BIT_EXT"
9932   Ветка VK_DEBUG_REPORT_DEBUG_BIT_EXT
9933     Возвращает "VK_DEBUG_REPORT_DEBUG_BIT_EXT"
9934   Ветка default
9935     Возвращает "Unhandled VkDebugReportFlagBitsEXT"
```

<a id="sym-1943205"></a>

## string_VkDebugReportFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9940 · function

```
std::string string_VkDebugReportFlagsEXT(VkDebugReportFlagsEXT input_value)
```

AST · строки 9940–9953

```
9941 Объявляет — std::string ret;
9942 Объявляет — int index = 0;
9943 Цикл с условием — while(input_value)
9944   Если (input_value & 1)
9945     Если ( !ret.empty())
9945       Вызывает ret.append("|")
9946     Вызывает ret.append(string_VkDebugReportFlagBitsEXT(static_cast<VkDebugReportFlagBitsEXT>(1U << index)))
9948   Операция — ++index
9949   Обновляет input_value операцией >>= с 1
9951 Если (ret.empty())
9951   Вызывает ret.append("VkDebugReportFlagsEXT(0)")
9952 Возвращает ret
```

<a id="sym-1943206"></a>

## string_VkExternalMemoryHandleTypeFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9955 · function

```
const char * string_VkExternalMemoryHandleTypeFlagBitsNV(VkExternalMemoryHandleTypeFlagBitsNV input_value)
```

AST · строки 9955–9968

```
9956 Выбор ветви — switch (input_value)
9957   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT_NV
9958     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_BIT_NV"
9959   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT_NV
9960     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_OPAQUE_WIN32_KMT_BIT_NV"
9961   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_IMAGE_BIT_NV
9962     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_IMAGE_BIT_NV"
9963   Ветка VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_IMAGE_KMT_BIT_NV
9964     Возвращает "VK_EXTERNAL_MEMORY_HANDLE_TYPE_D3D11_IMAGE_KMT_BIT_NV"
9965   Ветка default
9966     Возвращает "Unhandled VkExternalMemoryHandleTypeFlagBitsNV"
```

<a id="sym-1943207"></a>

## string_VkExternalMemoryHandleTypeFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9971 · function

```
std::string string_VkExternalMemoryHandleTypeFlagsNV(VkExternalMemoryHandleTypeFlagsNV input_value)
```

AST · строки 9971–9984

```
9972 Объявляет — std::string ret;
9973 Объявляет — int index = 0;
9974 Цикл с условием — while(input_value)
9975   Если (input_value & 1)
9976     Если ( !ret.empty())
9976       Вызывает ret.append("|")
9977     Вызывает ret.append(string_VkExternalMemoryHandleTypeFlagBitsNV(static_cast<VkExternalMemoryHandleTypeFlagBitsNV>(1U << index)))
9979   Операция — ++index
9980   Обновляет input_value операцией >>= с 1
9982 Если (ret.empty())
9982   Вызывает ret.append("VkExternalMemoryHandleTypeFlagsNV(0)")
9983 Возвращает ret
```

<a id="sym-1943208"></a>

## string_VkExternalMemoryFeatureFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 9986 · function

```
const char * string_VkExternalMemoryFeatureFlagBitsNV(VkExternalMemoryFeatureFlagBitsNV input_value)
```

AST · строки 9986–9997

```
9987 Выбор ветви — switch (input_value)
9988   Ветка VK_EXTERNAL_MEMORY_FEATURE_DEDICATED_ONLY_BIT_NV
9989     Возвращает "VK_EXTERNAL_MEMORY_FEATURE_DEDICATED_ONLY_BIT_NV"
9990   Ветка VK_EXTERNAL_MEMORY_FEATURE_EXPORTABLE_BIT_NV
9991     Возвращает "VK_EXTERNAL_MEMORY_FEATURE_EXPORTABLE_BIT_NV"
9992   Ветка VK_EXTERNAL_MEMORY_FEATURE_IMPORTABLE_BIT_NV
9993     Возвращает "VK_EXTERNAL_MEMORY_FEATURE_IMPORTABLE_BIT_NV"
9994   Ветка default
9995     Возвращает "Unhandled VkExternalMemoryFeatureFlagBitsNV"
```

<a id="sym-1943209"></a>

## string_VkExternalMemoryFeatureFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10000 · function

```
std::string string_VkExternalMemoryFeatureFlagsNV(VkExternalMemoryFeatureFlagsNV input_value)
```

AST · строки 10000–10013

```
10001 Объявляет — std::string ret;
10002 Объявляет — int index = 0;
10003 Цикл с условием — while(input_value)
10004   Если (input_value & 1)
10005     Если ( !ret.empty())
10005       Вызывает ret.append("|")
10006     Вызывает ret.append(string_VkExternalMemoryFeatureFlagBitsNV(static_cast<VkExternalMemoryFeatureFlagBitsNV>(1U << index)))
10008   Операция — ++index
10009   Обновляет input_value операцией >>= с 1
10011 Если (ret.empty())
10011   Вызывает ret.append("VkExternalMemoryFeatureFlagsNV(0)")
10012 Возвращает ret
```

<a id="sym-1943210"></a>

## string_VkConditionalRenderingFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10015 · function

```
const char * string_VkConditionalRenderingFlagBitsEXT(VkConditionalRenderingFlagBitsEXT input_value)
```

AST · строки 10015–10022

```
10016 Выбор ветви — switch (input_value)
10017   Ветка VK_CONDITIONAL_RENDERING_INVERTED_BIT_EXT
10018     Возвращает "VK_CONDITIONAL_RENDERING_INVERTED_BIT_EXT"
10019   Ветка default
10020     Возвращает "Unhandled VkConditionalRenderingFlagBitsEXT"
```

<a id="sym-1943211"></a>

## string_VkConditionalRenderingFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10025 · function

```
std::string string_VkConditionalRenderingFlagsEXT(VkConditionalRenderingFlagsEXT input_value)
```

AST · строки 10025–10038

```
10026 Объявляет — std::string ret;
10027 Объявляет — int index = 0;
10028 Цикл с условием — while(input_value)
10029   Если (input_value & 1)
10030     Если ( !ret.empty())
10030       Вызывает ret.append("|")
10031     Вызывает ret.append(string_VkConditionalRenderingFlagBitsEXT(static_cast<VkConditionalRenderingFlagBitsEXT>(1U << index)))
10033   Операция — ++index
10034   Обновляет input_value операцией >>= с 1
10036 Если (ret.empty())
10036   Вызывает ret.append("VkConditionalRenderingFlagsEXT(0)")
10037 Возвращает ret
```

<a id="sym-1943212"></a>

## string_VkSurfaceCounterFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10040 · function

```
const char * string_VkSurfaceCounterFlagBitsEXT(VkSurfaceCounterFlagBitsEXT input_value)
```

AST · строки 10040–10047

```
10041 Выбор ветви — switch (input_value)
10042   Ветка VK_SURFACE_COUNTER_VBLANK_BIT_EXT
10043     Возвращает "VK_SURFACE_COUNTER_VBLANK_BIT_EXT"
10044   Ветка default
10045     Возвращает "Unhandled VkSurfaceCounterFlagBitsEXT"
```

<a id="sym-1943213"></a>

## string_VkSurfaceCounterFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10050 · function

```
std::string string_VkSurfaceCounterFlagsEXT(VkSurfaceCounterFlagsEXT input_value)
```

AST · строки 10050–10063

```
10051 Объявляет — std::string ret;
10052 Объявляет — int index = 0;
10053 Цикл с условием — while(input_value)
10054   Если (input_value & 1)
10055     Если ( !ret.empty())
10055       Вызывает ret.append("|")
10056     Вызывает ret.append(string_VkSurfaceCounterFlagBitsEXT(static_cast<VkSurfaceCounterFlagBitsEXT>(1U << index)))
10058   Операция — ++index
10059   Обновляет input_value операцией >>= с 1
10061 Если (ret.empty())
10061   Вызывает ret.append("VkSurfaceCounterFlagsEXT(0)")
10062 Возвращает ret
```

<a id="sym-1943214"></a>

## string_VkDebugUtilsMessageSeverityFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10065 · function

```
const char * string_VkDebugUtilsMessageSeverityFlagBitsEXT(VkDebugUtilsMessageSeverityFlagBitsEXT input_value)
```

AST · строки 10065–10078

```
10066 Выбор ветви — switch (input_value)
10067   Ветка VK_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT
10068     Возвращает "VK_DEBUG_UTILS_MESSAGE_SEVERITY_VERBOSE_BIT_EXT"
10069   Ветка VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT
10070     Возвращает "VK_DEBUG_UTILS_MESSAGE_SEVERITY_INFO_BIT_EXT"
10071   Ветка VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT
10072     Возвращает "VK_DEBUG_UTILS_MESSAGE_SEVERITY_WARNING_BIT_EXT"
10073   Ветка VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT
10074     Возвращает "VK_DEBUG_UTILS_MESSAGE_SEVERITY_ERROR_BIT_EXT"
10075   Ветка default
10076     Возвращает "Unhandled VkDebugUtilsMessageSeverityFlagBitsEXT"
```

<a id="sym-1943215"></a>

## string_VkDebugUtilsMessageSeverityFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10081 · function

```
std::string string_VkDebugUtilsMessageSeverityFlagsEXT(VkDebugUtilsMessageSeverityFlagsEXT input_value)
```

AST · строки 10081–10094

```
10082 Объявляет — std::string ret;
10083 Объявляет — int index = 0;
10084 Цикл с условием — while(input_value)
10085   Если (input_value & 1)
10086     Если ( !ret.empty())
10086       Вызывает ret.append("|")
10087     Вызывает ret.append(string_VkDebugUtilsMessageSeverityFlagBitsEXT(static_cast<VkDebugUtilsMessageSeverityFlagBitsEXT>(1U << index)))
10089   Операция — ++index
10090   Обновляет input_value операцией >>= с 1
10092 Если (ret.empty())
10092   Вызывает ret.append("VkDebugUtilsMessageSeverityFlagsEXT(0)")
10093 Возвращает ret
```

<a id="sym-1943216"></a>

## string_VkDebugUtilsMessageTypeFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10096 · function

```
const char * string_VkDebugUtilsMessageTypeFlagBitsEXT(VkDebugUtilsMessageTypeFlagBitsEXT input_value)
```

AST · строки 10096–10109

```
10097 Выбор ветви — switch (input_value)
10098   Ветка VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT
10099     Возвращает "VK_DEBUG_UTILS_MESSAGE_TYPE_GENERAL_BIT_EXT"
10100   Ветка VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT
10101     Возвращает "VK_DEBUG_UTILS_MESSAGE_TYPE_VALIDATION_BIT_EXT"
10102   Ветка VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT
10103     Возвращает "VK_DEBUG_UTILS_MESSAGE_TYPE_PERFORMANCE_BIT_EXT"
10104   Ветка VK_DEBUG_UTILS_MESSAGE_TYPE_DEVICE_ADDRESS_BINDING_BIT_EXT
10105     Возвращает "VK_DEBUG_UTILS_MESSAGE_TYPE_DEVICE_ADDRESS_BINDING_BIT_EXT"
10106   Ветка default
10107     Возвращает "Unhandled VkDebugUtilsMessageTypeFlagBitsEXT"
```

<a id="sym-1943217"></a>

## string_VkDebugUtilsMessageTypeFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10112 · function

```
std::string string_VkDebugUtilsMessageTypeFlagsEXT(VkDebugUtilsMessageTypeFlagsEXT input_value)
```

AST · строки 10112–10125

```
10113 Объявляет — std::string ret;
10114 Объявляет — int index = 0;
10115 Цикл с условием — while(input_value)
10116   Если (input_value & 1)
10117     Если ( !ret.empty())
10117       Вызывает ret.append("|")
10118     Вызывает ret.append(string_VkDebugUtilsMessageTypeFlagBitsEXT(static_cast<VkDebugUtilsMessageTypeFlagBitsEXT>(1U << index)))
10120   Операция — ++index
10121   Обновляет input_value операцией >>= с 1
10123 Если (ret.empty())
10123   Вызывает ret.append("VkDebugUtilsMessageTypeFlagsEXT(0)")
10124 Возвращает ret
```

<a id="sym-1943218"></a>

## string_VkTensorViewCreateFlagBitsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10127 · function

```
const char * string_VkTensorViewCreateFlagBitsARM(uint64_t input_value)
```

AST · строки 10127–10130

```
10128 Если (input_value == VK_TENSOR_VIEW_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_ARM)
10128   Возвращает "VK_TENSOR_VIEW_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_ARM"
10129 Возвращает "Unhandled VkTensorViewCreateFlagBitsARM"
```

<a id="sym-1943219"></a>

## string_VkTensorViewCreateFlagsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10133 · function

```
std::string string_VkTensorViewCreateFlagsARM(VkTensorViewCreateFlagsARM input_value)
```

AST · строки 10133–10146

```
10134 Объявляет — std::string ret;
10135 Объявляет — int index = 0;
10136 Цикл с условием — while(input_value)
10137   Если (input_value & 1)
10138     Если ( !ret.empty())
10138       Вызывает ret.append("|")
10139     Вызывает ret.append(string_VkTensorViewCreateFlagBitsARM(static_cast<uint64_t>(1ULL << index)))
10141   Операция — ++index
10142   Обновляет input_value операцией >>= с 1
10144 Если (ret.empty())
10144   Вызывает ret.append("VkTensorViewCreateFlagsARM(0)")
10145 Возвращает ret
```

<a id="sym-1943220"></a>

## string_VkSpirvResourceTypeFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10148 · function

```
const char * string_VkSpirvResourceTypeFlagBitsEXT(VkSpirvResourceTypeFlagBitsEXT input_value)
```

AST · строки 10148–10173

```
10149 Выбор ветви — switch (input_value)
10150   Ветка VK_SPIRV_RESOURCE_TYPE_SAMPLER_BIT_EXT
10151     Возвращает "VK_SPIRV_RESOURCE_TYPE_SAMPLER_BIT_EXT"
10152   Ветка VK_SPIRV_RESOURCE_TYPE_SAMPLED_IMAGE_BIT_EXT
10153     Возвращает "VK_SPIRV_RESOURCE_TYPE_SAMPLED_IMAGE_BIT_EXT"
10154   Ветка VK_SPIRV_RESOURCE_TYPE_READ_ONLY_IMAGE_BIT_EXT
10155     Возвращает "VK_SPIRV_RESOURCE_TYPE_READ_ONLY_IMAGE_BIT_EXT"
10156   Ветка VK_SPIRV_RESOURCE_TYPE_READ_WRITE_IMAGE_BIT_EXT
10157     Возвращает "VK_SPIRV_RESOURCE_TYPE_READ_WRITE_IMAGE_BIT_EXT"
10158   Ветка VK_SPIRV_RESOURCE_TYPE_COMBINED_SAMPLED_IMAGE_BIT_EXT
10159     Возвращает "VK_SPIRV_RESOURCE_TYPE_COMBINED_SAMPLED_IMAGE_BIT_EXT"
10160   Ветка VK_SPIRV_RESOURCE_TYPE_UNIFORM_BUFFER_BIT_EXT
10161     Возвращает "VK_SPIRV_RESOURCE_TYPE_UNIFORM_BUFFER_BIT_EXT"
10162   Ветка VK_SPIRV_RESOURCE_TYPE_READ_ONLY_STORAGE_BUFFER_BIT_EXT
10163     Возвращает "VK_SPIRV_RESOURCE_TYPE_READ_ONLY_STORAGE_BUFFER_BIT_EXT"
10164   Ветка VK_SPIRV_RESOURCE_TYPE_READ_WRITE_STORAGE_BUFFER_BIT_EXT
10165     Возвращает "VK_SPIRV_RESOURCE_TYPE_READ_WRITE_STORAGE_BUFFER_BIT_EXT"
10166   Ветка VK_SPIRV_RESOURCE_TYPE_ACCELERATION_STRUCTURE_BIT_EXT
10167     Возвращает "VK_SPIRV_RESOURCE_TYPE_ACCELERATION_STRUCTURE_BIT_EXT"
10168   Ветка VK_SPIRV_RESOURCE_TYPE_TENSOR_BIT_ARM
10169     Возвращает "VK_SPIRV_RESOURCE_TYPE_TENSOR_BIT_ARM"
10170   Ветка default
10171     Возвращает "Unhandled VkSpirvResourceTypeFlagBitsEXT"
```

<a id="sym-1943221"></a>

## string_VkSpirvResourceTypeFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10176 · function

```
std::string string_VkSpirvResourceTypeFlagsEXT(VkSpirvResourceTypeFlagsEXT input_value)
```

AST · строки 10176–10190

```
10177 Если (input_value == VK_SPIRV_RESOURCE_TYPE_ALL_EXT)
10177   Возвращает "VK_SPIRV_RESOURCE_TYPE_ALL_EXT"
10178 Объявляет — std::string ret;
10179 Объявляет — int index = 0;
10180 Цикл с условием — while(input_value)
10181   Если (input_value & 1)
10182     Если ( !ret.empty())
10182       Вызывает ret.append("|")
10183     Вызывает ret.append(string_VkSpirvResourceTypeFlagBitsEXT(static_cast<VkSpirvResourceTypeFlagBitsEXT>(1U << index)))
10185   Операция — ++index
10186   Обновляет input_value операцией >>= с 1
10188 Если (ret.empty())
10188   Вызывает ret.append("VkSpirvResourceTypeFlagsEXT(0)")
10189 Возвращает ret
```

<a id="sym-1943222"></a>

## string_VkGeometryFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10192 · function

```
const char * string_VkGeometryFlagBitsKHR(VkGeometryFlagBitsKHR input_value)
```

AST · строки 10192–10201

```
10193 Выбор ветви — switch (input_value)
10194   Ветка VK_GEOMETRY_OPAQUE_BIT_KHR
10195     Возвращает "VK_GEOMETRY_OPAQUE_BIT_KHR"
10196   Ветка VK_GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT_KHR
10197     Возвращает "VK_GEOMETRY_NO_DUPLICATE_ANY_HIT_INVOCATION_BIT_KHR"
10198   Ветка default
10199     Возвращает "Unhandled VkGeometryFlagBitsKHR"
```

<a id="sym-1943223"></a>

## string_VkGeometryFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10204 · function

```
std::string string_VkGeometryFlagsKHR(VkGeometryFlagsKHR input_value)
```

AST · строки 10204–10217

```
10205 Объявляет — std::string ret;
10206 Объявляет — int index = 0;
10207 Цикл с условием — while(input_value)
10208   Если (input_value & 1)
10209     Если ( !ret.empty())
10209       Вызывает ret.append("|")
10210     Вызывает ret.append(string_VkGeometryFlagBitsKHR(static_cast<VkGeometryFlagBitsKHR>(1U << index)))
10212   Операция — ++index
10213   Обновляет input_value операцией >>= с 1
10215 Если (ret.empty())
10215   Вызывает ret.append("VkGeometryFlagsKHR(0)")
10216 Возвращает ret
```

<a id="sym-1943224"></a>

## string_VkGeometryInstanceFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10219 · function

```
const char * string_VkGeometryInstanceFlagBitsKHR(VkGeometryInstanceFlagBitsKHR input_value)
```

AST · строки 10219–10236

```
10220 Выбор ветви — switch (input_value)
10221   Ветка VK_GEOMETRY_INSTANCE_TRIANGLE_FACING_CULL_DISABLE_BIT_KHR
10222     Возвращает "VK_GEOMETRY_INSTANCE_TRIANGLE_FACING_CULL_DISABLE_BIT_KHR"
10223   Ветка VK_GEOMETRY_INSTANCE_TRIANGLE_FLIP_FACING_BIT_KHR
10224     Возвращает "VK_GEOMETRY_INSTANCE_TRIANGLE_FLIP_FACING_BIT_KHR"
10225   Ветка VK_GEOMETRY_INSTANCE_FORCE_OPAQUE_BIT_KHR
10226     Возвращает "VK_GEOMETRY_INSTANCE_FORCE_OPAQUE_BIT_KHR"
10227   Ветка VK_GEOMETRY_INSTANCE_FORCE_NO_OPAQUE_BIT_KHR
10228     Возвращает "VK_GEOMETRY_INSTANCE_FORCE_NO_OPAQUE_BIT_KHR"
10229   Ветка VK_GEOMETRY_INSTANCE_FORCE_OPACITY_MICROMAP_2_STATE_BIT_EXT
10230     Возвращает "VK_GEOMETRY_INSTANCE_FORCE_OPACITY_MICROMAP_2_STATE_BIT_EXT"
10231   Ветка VK_GEOMETRY_INSTANCE_DISABLE_OPACITY_MICROMAPS_BIT_EXT
10232     Возвращает "VK_GEOMETRY_INSTANCE_DISABLE_OPACITY_MICROMAPS_BIT_EXT"
10233   Ветка default
10234     Возвращает "Unhandled VkGeometryInstanceFlagBitsKHR"
```

<a id="sym-1943225"></a>

## string_VkGeometryInstanceFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10239 · function

```
std::string string_VkGeometryInstanceFlagsKHR(VkGeometryInstanceFlagsKHR input_value)
```

AST · строки 10239–10252

```
10240 Объявляет — std::string ret;
10241 Объявляет — int index = 0;
10242 Цикл с условием — while(input_value)
10243   Если (input_value & 1)
10244     Если ( !ret.empty())
10244       Вызывает ret.append("|")
10245     Вызывает ret.append(string_VkGeometryInstanceFlagBitsKHR(static_cast<VkGeometryInstanceFlagBitsKHR>(1U << index)))
10247   Операция — ++index
10248   Обновляет input_value операцией >>= с 1
10250 Если (ret.empty())
10250   Вызывает ret.append("VkGeometryInstanceFlagsKHR(0)")
10251 Возвращает ret
```

<a id="sym-1943226"></a>

## string_VkBuildAccelerationStructureFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10254 · function

```
const char * string_VkBuildAccelerationStructureFlagBitsKHR(VkBuildAccelerationStructureFlagBitsKHR input_value)
```

AST · строки 10254–10285

```
10255 Выбор ветви — switch (input_value)
10256   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT_KHR
10257     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_UPDATE_BIT_KHR"
10258   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR
10259     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_COMPACTION_BIT_KHR"
10260   Ветка VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR
10261     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_TRACE_BIT_KHR"
10262   Ветка VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR
10263     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_PREFER_FAST_BUILD_BIT_KHR"
10264   Ветка VK_BUILD_ACCELERATION_STRUCTURE_LOW_MEMORY_BIT_KHR
10265     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_LOW_MEMORY_BIT_KHR"
10266   Ветка VK_BUILD_ACCELERATION_STRUCTURE_MOTION_BIT_NV
10267     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_MOTION_BIT_NV"
10268   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_OPACITY_MICROMAP_UPDATE_BIT_EXT
10269     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_OPACITY_MICROMAP_UPDATE_BIT_EXT"
10270   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DISABLE_OPACITY_MICROMAPS_BIT_EXT
10271     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DISABLE_OPACITY_MICROMAPS_BIT_EXT"
10272   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_OPACITY_MICROMAP_DATA_UPDATE_BIT_EXT
10273     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_OPACITY_MICROMAP_DATA_UPDATE_BIT_EXT"
10274   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
10275     Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DISPLACEMENT_MICROMAP_UPDATE_BIT_NV
10276       Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DISPLACEMENT_MICROMAP_UPDATE_BIT_NV"
10278   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DATA_ACCESS_BIT_KHR
10279     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_DATA_ACCESS_BIT_KHR"
10280   Ветка VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_CLUSTER_OPACITY_MICROMAPS_BIT_NV
10281     Возвращает "VK_BUILD_ACCELERATION_STRUCTURE_ALLOW_CLUSTER_OPACITY_MICROMAPS_BIT_NV"
10282   Ветка default
10283     Возвращает "Unhandled VkBuildAccelerationStructureFlagBitsKHR"
```

<a id="sym-1943227"></a>

## string_VkBuildAccelerationStructureFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10288 · function

```
std::string string_VkBuildAccelerationStructureFlagsKHR(VkBuildAccelerationStructureFlagsKHR input_value)
```

AST · строки 10288–10301

```
10289 Объявляет — std::string ret;
10290 Объявляет — int index = 0;
10291 Цикл с условием — while(input_value)
10292   Если (input_value & 1)
10293     Если ( !ret.empty())
10293       Вызывает ret.append("|")
10294     Вызывает ret.append(string_VkBuildAccelerationStructureFlagBitsKHR(static_cast<VkBuildAccelerationStructureFlagBitsKHR>(1U << index)))
10296   Операция — ++index
10297   Обновляет input_value операцией >>= с 1
10299 Если (ret.empty())
10299   Вызывает ret.append("VkBuildAccelerationStructureFlagsKHR(0)")
10300 Возвращает ret
```

<a id="sym-1943228"></a>

## string_VkPresentStageFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10303 · function

```
const char * string_VkPresentStageFlagBitsEXT(VkPresentStageFlagBitsEXT input_value)
```

AST · строки 10303–10316

```
10304 Выбор ветви — switch (input_value)
10305   Ветка VK_PRESENT_STAGE_QUEUE_OPERATIONS_END_BIT_EXT
10306     Возвращает "VK_PRESENT_STAGE_QUEUE_OPERATIONS_END_BIT_EXT"
10307   Ветка VK_PRESENT_STAGE_REQUEST_DEQUEUED_BIT_EXT
10308     Возвращает "VK_PRESENT_STAGE_REQUEST_DEQUEUED_BIT_EXT"
10309   Ветка VK_PRESENT_STAGE_IMAGE_FIRST_PIXEL_OUT_BIT_EXT
10310     Возвращает "VK_PRESENT_STAGE_IMAGE_FIRST_PIXEL_OUT_BIT_EXT"
10311   Ветка VK_PRESENT_STAGE_IMAGE_FIRST_PIXEL_VISIBLE_BIT_EXT
10312     Возвращает "VK_PRESENT_STAGE_IMAGE_FIRST_PIXEL_VISIBLE_BIT_EXT"
10313   Ветка default
10314     Возвращает "Unhandled VkPresentStageFlagBitsEXT"
```

<a id="sym-1943229"></a>

## string_VkPresentStageFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10319 · function

```
std::string string_VkPresentStageFlagsEXT(VkPresentStageFlagsEXT input_value)
```

AST · строки 10319–10332

```
10320 Объявляет — std::string ret;
10321 Объявляет — int index = 0;
10322 Цикл с условием — while(input_value)
10323   Если (input_value & 1)
10324     Если ( !ret.empty())
10324       Вызывает ret.append("|")
10325     Вызывает ret.append(string_VkPresentStageFlagBitsEXT(static_cast<VkPresentStageFlagBitsEXT>(1U << index)))
10327   Операция — ++index
10328   Обновляет input_value операцией >>= с 1
10330 Если (ret.empty())
10330   Вызывает ret.append("VkPresentStageFlagsEXT(0)")
10331 Возвращает ret
```

<a id="sym-1943230"></a>

## string_VkPastPresentationTimingFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10334 · function

```
const char * string_VkPastPresentationTimingFlagBitsEXT(VkPastPresentationTimingFlagBitsEXT input_value)
```

AST · строки 10334–10343

```
10335 Выбор ветви — switch (input_value)
10336   Ветка VK_PAST_PRESENTATION_TIMING_ALLOW_PARTIAL_RESULTS_BIT_EXT
10337     Возвращает "VK_PAST_PRESENTATION_TIMING_ALLOW_PARTIAL_RESULTS_BIT_EXT"
10338   Ветка VK_PAST_PRESENTATION_TIMING_ALLOW_OUT_OF_ORDER_RESULTS_BIT_EXT
10339     Возвращает "VK_PAST_PRESENTATION_TIMING_ALLOW_OUT_OF_ORDER_RESULTS_BIT_EXT"
10340   Ветка default
10341     Возвращает "Unhandled VkPastPresentationTimingFlagBitsEXT"
```

<a id="sym-1943231"></a>

## string_VkPastPresentationTimingFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10346 · function

```
std::string string_VkPastPresentationTimingFlagsEXT(VkPastPresentationTimingFlagsEXT input_value)
```

AST · строки 10346–10359

```
10347 Объявляет — std::string ret;
10348 Объявляет — int index = 0;
10349 Цикл с условием — while(input_value)
10350   Если (input_value & 1)
10351     Если ( !ret.empty())
10351       Вызывает ret.append("|")
10352     Вызывает ret.append(string_VkPastPresentationTimingFlagBitsEXT(static_cast<VkPastPresentationTimingFlagBitsEXT>(1U << index)))
10354   Операция — ++index
10355   Обновляет input_value операцией >>= с 1
10357 Если (ret.empty())
10357   Вызывает ret.append("VkPastPresentationTimingFlagsEXT(0)")
10358 Возвращает ret
```

<a id="sym-1943232"></a>

## string_VkPresentTimingInfoFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10361 · function

```
const char * string_VkPresentTimingInfoFlagBitsEXT(VkPresentTimingInfoFlagBitsEXT input_value)
```

AST · строки 10361–10370

```
10362 Выбор ветви — switch (input_value)
10363   Ветка VK_PRESENT_TIMING_INFO_PRESENT_AT_RELATIVE_TIME_BIT_EXT
10364     Возвращает "VK_PRESENT_TIMING_INFO_PRESENT_AT_RELATIVE_TIME_BIT_EXT"
10365   Ветка VK_PRESENT_TIMING_INFO_PRESENT_AT_NEAREST_REFRESH_CYCLE_BIT_EXT
10366     Возвращает "VK_PRESENT_TIMING_INFO_PRESENT_AT_NEAREST_REFRESH_CYCLE_BIT_EXT"
10367   Ветка default
10368     Возвращает "Unhandled VkPresentTimingInfoFlagBitsEXT"
```

<a id="sym-1943233"></a>

## string_VkPresentTimingInfoFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10373 · function

```
std::string string_VkPresentTimingInfoFlagsEXT(VkPresentTimingInfoFlagsEXT input_value)
```

AST · строки 10373–10386

```
10374 Объявляет — std::string ret;
10375 Объявляет — int index = 0;
10376 Цикл с условием — while(input_value)
10377   Если (input_value & 1)
10378     Если ( !ret.empty())
10378       Вызывает ret.append("|")
10379     Вызывает ret.append(string_VkPresentTimingInfoFlagBitsEXT(static_cast<VkPresentTimingInfoFlagBitsEXT>(1U << index)))
10381   Операция — ++index
10382   Обновляет input_value операцией >>= с 1
10384 Если (ret.empty())
10384   Вызывает ret.append("VkPresentTimingInfoFlagsEXT(0)")
10385 Возвращает ret
```

<a id="sym-1943234"></a>

## string_VkIndirectStateFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10388 · function

```
const char * string_VkIndirectStateFlagBitsNV(VkIndirectStateFlagBitsNV input_value)
```

AST · строки 10388–10395

```
10389 Выбор ветви — switch (input_value)
10390   Ветка VK_INDIRECT_STATE_FLAG_FRONTFACE_BIT_NV
10391     Возвращает "VK_INDIRECT_STATE_FLAG_FRONTFACE_BIT_NV"
10392   Ветка default
10393     Возвращает "Unhandled VkIndirectStateFlagBitsNV"
```

<a id="sym-1943235"></a>

## string_VkIndirectStateFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10398 · function

```
std::string string_VkIndirectStateFlagsNV(VkIndirectStateFlagsNV input_value)
```

AST · строки 10398–10411

```
10399 Объявляет — std::string ret;
10400 Объявляет — int index = 0;
10401 Цикл с условием — while(input_value)
10402   Если (input_value & 1)
10403     Если ( !ret.empty())
10403       Вызывает ret.append("|")
10404     Вызывает ret.append(string_VkIndirectStateFlagBitsNV(static_cast<VkIndirectStateFlagBitsNV>(1U << index)))
10406   Операция — ++index
10407   Обновляет input_value операцией >>= с 1
10409 Если (ret.empty())
10409   Вызывает ret.append("VkIndirectStateFlagsNV(0)")
10410 Возвращает ret
```

<a id="sym-1943236"></a>

## string_VkIndirectCommandsLayoutUsageFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10413 · function

```
const char * string_VkIndirectCommandsLayoutUsageFlagBitsNV(VkIndirectCommandsLayoutUsageFlagBitsNV input_value)
```

AST · строки 10413–10424

```
10414 Выбор ветви — switch (input_value)
10415   Ветка VK_INDIRECT_COMMANDS_LAYOUT_USAGE_EXPLICIT_PREPROCESS_BIT_NV
10416     Возвращает "VK_INDIRECT_COMMANDS_LAYOUT_USAGE_EXPLICIT_PREPROCESS_BIT_NV"
10417   Ветка VK_INDIRECT_COMMANDS_LAYOUT_USAGE_INDEXED_SEQUENCES_BIT_NV
10418     Возвращает "VK_INDIRECT_COMMANDS_LAYOUT_USAGE_INDEXED_SEQUENCES_BIT_NV"
10419   Ветка VK_INDIRECT_COMMANDS_LAYOUT_USAGE_UNORDERED_SEQUENCES_BIT_NV
10420     Возвращает "VK_INDIRECT_COMMANDS_LAYOUT_USAGE_UNORDERED_SEQUENCES_BIT_NV"
10421   Ветка default
10422     Возвращает "Unhandled VkIndirectCommandsLayoutUsageFlagBitsNV"
```

<a id="sym-1943237"></a>

## string_VkIndirectCommandsLayoutUsageFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10427 · function

```
std::string string_VkIndirectCommandsLayoutUsageFlagsNV(VkIndirectCommandsLayoutUsageFlagsNV input_value)
```

AST · строки 10427–10440

```
10428 Объявляет — std::string ret;
10429 Объявляет — int index = 0;
10430 Цикл с условием — while(input_value)
10431   Если (input_value & 1)
10432     Если ( !ret.empty())
10432       Вызывает ret.append("|")
10433     Вызывает ret.append(string_VkIndirectCommandsLayoutUsageFlagBitsNV(static_cast<VkIndirectCommandsLayoutUsageFlagBitsNV>(1U << index)))
10435   Операция — ++index
10436   Обновляет input_value операцией >>= с 1
10438 Если (ret.empty())
10438   Вызывает ret.append("VkIndirectCommandsLayoutUsageFlagsNV(0)")
10439 Возвращает ret
```

<a id="sym-1943238"></a>

## string_VkDeviceDiagnosticsConfigFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10442 · function

```
const char * string_VkDeviceDiagnosticsConfigFlagBitsNV(VkDeviceDiagnosticsConfigFlagBitsNV input_value)
```

AST · строки 10442–10455

```
10443 Выбор ветви — switch (input_value)
10444   Ветка VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_SHADER_DEBUG_INFO_BIT_NV
10445     Возвращает "VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_SHADER_DEBUG_INFO_BIT_NV"
10446   Ветка VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_RESOURCE_TRACKING_BIT_NV
10447     Возвращает "VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_RESOURCE_TRACKING_BIT_NV"
10448   Ветка VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_AUTOMATIC_CHECKPOINTS_BIT_NV
10449     Возвращает "VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_AUTOMATIC_CHECKPOINTS_BIT_NV"
10450   Ветка VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_SHADER_ERROR_REPORTING_BIT_NV
10451     Возвращает "VK_DEVICE_DIAGNOSTICS_CONFIG_ENABLE_SHADER_ERROR_REPORTING_BIT_NV"
10452   Ветка default
10453     Возвращает "Unhandled VkDeviceDiagnosticsConfigFlagBitsNV"
```

<a id="sym-1943239"></a>

## string_VkDeviceDiagnosticsConfigFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10458 · function

```
std::string string_VkDeviceDiagnosticsConfigFlagsNV(VkDeviceDiagnosticsConfigFlagsNV input_value)
```

AST · строки 10458–10471

```
10459 Объявляет — std::string ret;
10460 Объявляет — int index = 0;
10461 Цикл с условием — while(input_value)
10462   Если (input_value & 1)
10463     Если ( !ret.empty())
10463       Вызывает ret.append("|")
10464     Вызывает ret.append(string_VkDeviceDiagnosticsConfigFlagBitsNV(static_cast<VkDeviceDiagnosticsConfigFlagBitsNV>(1U << index)))
10466   Операция — ++index
10467   Обновляет input_value операцией >>= с 1
10469 Если (ret.empty())
10469   Вызывает ret.append("VkDeviceDiagnosticsConfigFlagsNV(0)")
10470 Возвращает ret
```

<a id="sym-1943240"></a>

## string_VkTileShadingRenderPassFlagBitsQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10473 · function

```
const char * string_VkTileShadingRenderPassFlagBitsQCOM(VkTileShadingRenderPassFlagBitsQCOM input_value)
```

AST · строки 10473–10482

```
10474 Выбор ветви — switch (input_value)
10475   Ветка VK_TILE_SHADING_RENDER_PASS_ENABLE_BIT_QCOM
10476     Возвращает "VK_TILE_SHADING_RENDER_PASS_ENABLE_BIT_QCOM"
10477   Ветка VK_TILE_SHADING_RENDER_PASS_PER_TILE_EXECUTION_BIT_QCOM
10478     Возвращает "VK_TILE_SHADING_RENDER_PASS_PER_TILE_EXECUTION_BIT_QCOM"
10479   Ветка default
10480     Возвращает "Unhandled VkTileShadingRenderPassFlagBitsQCOM"
```

<a id="sym-1943241"></a>

## string_VkTileShadingRenderPassFlagsQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10485 · function

```
std::string string_VkTileShadingRenderPassFlagsQCOM(VkTileShadingRenderPassFlagsQCOM input_value)
```

AST · строки 10485–10498

```
10486 Объявляет — std::string ret;
10487 Объявляет — int index = 0;
10488 Цикл с условием — while(input_value)
10489   Если (input_value & 1)
10490     Если ( !ret.empty())
10490       Вызывает ret.append("|")
10491     Вызывает ret.append(string_VkTileShadingRenderPassFlagBitsQCOM(static_cast<VkTileShadingRenderPassFlagBitsQCOM>(1U << index)))
10493   Операция — ++index
10494   Обновляет input_value операцией >>= с 1
10496 Если (ret.empty())
10496   Вызывает ret.append("VkTileShadingRenderPassFlagsQCOM(0)")
10497 Возвращает ret
```

<a id="sym-1943242"></a>

## string_VkExportMetalObjectTypeFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10501 · function

```
const char * string_VkExportMetalObjectTypeFlagBitsEXT(VkExportMetalObjectTypeFlagBitsEXT input_value)
```

AST · строки 10501–10518

```
10502 Выбор ветви — switch (input_value)
10503   Ветка VK_EXPORT_METAL_OBJECT_TYPE_METAL_DEVICE_BIT_EXT
10504     Возвращает "VK_EXPORT_METAL_OBJECT_TYPE_METAL_DEVICE_BIT_EXT"
10505   Ветка VK_EXPORT_METAL_OBJECT_TYPE_METAL_COMMAND_QUEUE_BIT_EXT
10506     Возвращает "VK_EXPORT_METAL_OBJECT_TYPE_METAL_COMMAND_QUEUE_BIT_EXT"
10507   Ветка VK_EXPORT_METAL_OBJECT_TYPE_METAL_BUFFER_BIT_EXT
10508     Возвращает "VK_EXPORT_METAL_OBJECT_TYPE_METAL_BUFFER_BIT_EXT"
10509   Ветка VK_EXPORT_METAL_OBJECT_TYPE_METAL_TEXTURE_BIT_EXT
10510     Возвращает "VK_EXPORT_METAL_OBJECT_TYPE_METAL_TEXTURE_BIT_EXT"
10511   Ветка VK_EXPORT_METAL_OBJECT_TYPE_METAL_IOSURFACE_BIT_EXT
10512     Возвращает "VK_EXPORT_METAL_OBJECT_TYPE_METAL_IOSURFACE_BIT_EXT"
10513   Ветка VK_EXPORT_METAL_OBJECT_TYPE_METAL_SHARED_EVENT_BIT_EXT
10514     Возвращает "VK_EXPORT_METAL_OBJECT_TYPE_METAL_SHARED_EVENT_BIT_EXT"
10515   Ветка default
10516     Возвращает "Unhandled VkExportMetalObjectTypeFlagBitsEXT"
```

<a id="sym-1943243"></a>

## string_VkExportMetalObjectTypeFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10521 · function

```
std::string string_VkExportMetalObjectTypeFlagsEXT(VkExportMetalObjectTypeFlagsEXT input_value)
```

AST · строки 10521–10534

```
10522 Объявляет — std::string ret;
10523 Объявляет — int index = 0;
10524 Цикл с условием — while(input_value)
10525   Если (input_value & 1)
10526     Если ( !ret.empty())
10526       Вызывает ret.append("|")
10527     Вызывает ret.append(string_VkExportMetalObjectTypeFlagBitsEXT(static_cast<VkExportMetalObjectTypeFlagBitsEXT>(1U << index)))
10529   Операция — ++index
10530   Обновляет input_value операцией >>= с 1
10532 Если (ret.empty())
10532   Вызывает ret.append("VkExportMetalObjectTypeFlagsEXT(0)")
10533 Возвращает ret
```

<a id="sym-1943244"></a>

## string_VkGraphicsPipelineLibraryFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10537 · function

```
const char * string_VkGraphicsPipelineLibraryFlagBitsEXT(VkGraphicsPipelineLibraryFlagBitsEXT input_value)
```

AST · строки 10537–10550

```
10538 Выбор ветви — switch (input_value)
10539   Ветка VK_GRAPHICS_PIPELINE_LIBRARY_VERTEX_INPUT_INTERFACE_BIT_EXT
10540     Возвращает "VK_GRAPHICS_PIPELINE_LIBRARY_VERTEX_INPUT_INTERFACE_BIT_EXT"
10541   Ветка VK_GRAPHICS_PIPELINE_LIBRARY_PRE_RASTERIZATION_SHADERS_BIT_EXT
10542     Возвращает "VK_GRAPHICS_PIPELINE_LIBRARY_PRE_RASTERIZATION_SHADERS_BIT_EXT"
10543   Ветка VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_SHADER_BIT_EXT
10544     Возвращает "VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_SHADER_BIT_EXT"
10545   Ветка VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_OUTPUT_INTERFACE_BIT_EXT
10546     Возвращает "VK_GRAPHICS_PIPELINE_LIBRARY_FRAGMENT_OUTPUT_INTERFACE_BIT_EXT"
10547   Ветка default
10548     Возвращает "Unhandled VkGraphicsPipelineLibraryFlagBitsEXT"
```

<a id="sym-1943245"></a>

## string_VkGraphicsPipelineLibraryFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10553 · function

```
std::string string_VkGraphicsPipelineLibraryFlagsEXT(VkGraphicsPipelineLibraryFlagsEXT input_value)
```

AST · строки 10553–10566

```
10554 Объявляет — std::string ret;
10555 Объявляет — int index = 0;
10556 Цикл с условием — while(input_value)
10557   Если (input_value & 1)
10558     Если ( !ret.empty())
10558       Вызывает ret.append("|")
10559     Вызывает ret.append(string_VkGraphicsPipelineLibraryFlagBitsEXT(static_cast<VkGraphicsPipelineLibraryFlagBitsEXT>(1U << index)))
10561   Операция — ++index
10562   Обновляет input_value операцией >>= с 1
10564 Если (ret.empty())
10564   Вызывает ret.append("VkGraphicsPipelineLibraryFlagsEXT(0)")
10565 Возвращает ret
```

<a id="sym-1943246"></a>

## string_VkImageCompressionFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10568 · function

```
const char * string_VkImageCompressionFlagBitsEXT(VkImageCompressionFlagBitsEXT input_value)
```

AST · строки 10568–10581

```
10569 Выбор ветви — switch (input_value)
10570   Ветка VK_IMAGE_COMPRESSION_DEFAULT_EXT
10571     Возвращает "VK_IMAGE_COMPRESSION_DEFAULT_EXT"
10572   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_DEFAULT_EXT
10573     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_DEFAULT_EXT"
10574   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_EXPLICIT_EXT
10575     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_EXPLICIT_EXT"
10576   Ветка VK_IMAGE_COMPRESSION_DISABLED_EXT
10577     Возвращает "VK_IMAGE_COMPRESSION_DISABLED_EXT"
10578   Ветка default
10579     Возвращает "Unhandled VkImageCompressionFlagBitsEXT"
```

<a id="sym-1943247"></a>

## string_VkImageCompressionFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10584 · function

```
std::string string_VkImageCompressionFlagsEXT(VkImageCompressionFlagsEXT input_value)
```

AST · строки 10584–10597

```
10585 Объявляет — std::string ret;
10586 Объявляет — int index = 0;
10587 Цикл с условием — while(input_value)
10588   Если (input_value & 1)
10589     Если ( !ret.empty())
10589       Вызывает ret.append("|")
10590     Вызывает ret.append(string_VkImageCompressionFlagBitsEXT(static_cast<VkImageCompressionFlagBitsEXT>(1U << index)))
10592   Операция — ++index
10593   Обновляет input_value операцией >>= с 1
10595 Если (ret.empty())
10595   Вызывает ret.append("VkImageCompressionFlagsEXT(0)")
10596 Возвращает ret
```

<a id="sym-1943248"></a>

## string_VkImageCompressionFixedRateFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10599 · function

```
const char * string_VkImageCompressionFixedRateFlagBitsEXT(VkImageCompressionFixedRateFlagBitsEXT input_value)
```

AST · строки 10599–10654

```
10600 Выбор ветви — switch (input_value)
10601   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_NONE_EXT
10602     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_NONE_EXT"
10603   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_1BPC_BIT_EXT
10604     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_1BPC_BIT_EXT"
10605   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_2BPC_BIT_EXT
10606     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_2BPC_BIT_EXT"
10607   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_3BPC_BIT_EXT
10608     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_3BPC_BIT_EXT"
10609   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_4BPC_BIT_EXT
10610     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_4BPC_BIT_EXT"
10611   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_5BPC_BIT_EXT
10612     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_5BPC_BIT_EXT"
10613   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_6BPC_BIT_EXT
10614     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_6BPC_BIT_EXT"
10615   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_7BPC_BIT_EXT
10616     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_7BPC_BIT_EXT"
10617   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_8BPC_BIT_EXT
10618     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_8BPC_BIT_EXT"
10619   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_9BPC_BIT_EXT
10620     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_9BPC_BIT_EXT"
10621   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_10BPC_BIT_EXT
10622     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_10BPC_BIT_EXT"
10623   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_11BPC_BIT_EXT
10624     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_11BPC_BIT_EXT"
10625   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_12BPC_BIT_EXT
10626     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_12BPC_BIT_EXT"
10627   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_13BPC_BIT_EXT
10628     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_13BPC_BIT_EXT"
10629   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_14BPC_BIT_EXT
10630     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_14BPC_BIT_EXT"
10631   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_15BPC_BIT_EXT
10632     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_15BPC_BIT_EXT"
10633   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_16BPC_BIT_EXT
10634     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_16BPC_BIT_EXT"
10635   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_17BPC_BIT_EXT
10636     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_17BPC_BIT_EXT"
10637   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_18BPC_BIT_EXT
10638     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_18BPC_BIT_EXT"
10639   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_19BPC_BIT_EXT
10640     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_19BPC_BIT_EXT"
10641   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_20BPC_BIT_EXT
10642     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_20BPC_BIT_EXT"
10643   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_21BPC_BIT_EXT
10644     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_21BPC_BIT_EXT"
10645   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_22BPC_BIT_EXT
10646     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_22BPC_BIT_EXT"
10647   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_23BPC_BIT_EXT
10648     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_23BPC_BIT_EXT"
10649   Ветка VK_IMAGE_COMPRESSION_FIXED_RATE_24BPC_BIT_EXT
10650     Возвращает "VK_IMAGE_COMPRESSION_FIXED_RATE_24BPC_BIT_EXT"
10651   Ветка default
10652     Возвращает "Unhandled VkImageCompressionFixedRateFlagBitsEXT"
```

<a id="sym-1943249"></a>

## string_VkImageCompressionFixedRateFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10657 · function

```
std::string string_VkImageCompressionFixedRateFlagsEXT(VkImageCompressionFixedRateFlagsEXT input_value)
```

AST · строки 10657–10670

```
10658 Объявляет — std::string ret;
10659 Объявляет — int index = 0;
10660 Цикл с условием — while(input_value)
10661   Если (input_value & 1)
10662     Если ( !ret.empty())
10662       Вызывает ret.append("|")
10663     Вызывает ret.append(string_VkImageCompressionFixedRateFlagBitsEXT(static_cast<VkImageCompressionFixedRateFlagBitsEXT>(1U << index)))
10665   Операция — ++index
10666   Обновляет input_value операцией >>= с 1
10668 Если (ret.empty())
10668   Вызывает ret.append("VkImageCompressionFixedRateFlagsEXT(0)")
10669 Возвращает ret
```

<a id="sym-1943250"></a>

## string_VkDeviceAddressBindingFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10672 · function

```
const char * string_VkDeviceAddressBindingFlagBitsEXT(VkDeviceAddressBindingFlagBitsEXT input_value)
```

AST · строки 10672–10679

```
10673 Выбор ветви — switch (input_value)
10674   Ветка VK_DEVICE_ADDRESS_BINDING_INTERNAL_OBJECT_BIT_EXT
10675     Возвращает "VK_DEVICE_ADDRESS_BINDING_INTERNAL_OBJECT_BIT_EXT"
10676   Ветка default
10677     Возвращает "Unhandled VkDeviceAddressBindingFlagBitsEXT"
```

<a id="sym-1943251"></a>

## string_VkDeviceAddressBindingFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10682 · function

```
std::string string_VkDeviceAddressBindingFlagsEXT(VkDeviceAddressBindingFlagsEXT input_value)
```

AST · строки 10682–10695

```
10683 Объявляет — std::string ret;
10684 Объявляет — int index = 0;
10685 Цикл с условием — while(input_value)
10686   Если (input_value & 1)
10687     Если ( !ret.empty())
10687       Вызывает ret.append("|")
10688     Вызывает ret.append(string_VkDeviceAddressBindingFlagBitsEXT(static_cast<VkDeviceAddressBindingFlagBitsEXT>(1U << index)))
10690   Операция — ++index
10691   Обновляет input_value операцией >>= с 1
10693 Если (ret.empty())
10693   Вызывает ret.append("VkDeviceAddressBindingFlagsEXT(0)")
10694 Возвращает ret
```

<a id="sym-1943252"></a>

## string_VkImageConstraintsInfoFlagBitsFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10698 · function

```
const char * string_VkImageConstraintsInfoFlagBitsFUCHSIA(VkImageConstraintsInfoFlagBitsFUCHSIA input_value)
```

AST · строки 10698–10713

```
10699 Выбор ветви — switch (input_value)
10700   Ветка VK_IMAGE_CONSTRAINTS_INFO_CPU_READ_RARELY_FUCHSIA
10701     Возвращает "VK_IMAGE_CONSTRAINTS_INFO_CPU_READ_RARELY_FUCHSIA"
10702   Ветка VK_IMAGE_CONSTRAINTS_INFO_CPU_READ_OFTEN_FUCHSIA
10703     Возвращает "VK_IMAGE_CONSTRAINTS_INFO_CPU_READ_OFTEN_FUCHSIA"
10704   Ветка VK_IMAGE_CONSTRAINTS_INFO_CPU_WRITE_RARELY_FUCHSIA
10705     Возвращает "VK_IMAGE_CONSTRAINTS_INFO_CPU_WRITE_RARELY_FUCHSIA"
10706   Ветка VK_IMAGE_CONSTRAINTS_INFO_CPU_WRITE_OFTEN_FUCHSIA
10707     Возвращает "VK_IMAGE_CONSTRAINTS_INFO_CPU_WRITE_OFTEN_FUCHSIA"
10708   Ветка VK_IMAGE_CONSTRAINTS_INFO_PROTECTED_OPTIONAL_FUCHSIA
10709     Возвращает "VK_IMAGE_CONSTRAINTS_INFO_PROTECTED_OPTIONAL_FUCHSIA"
10710   Ветка default
10711     Возвращает "Unhandled VkImageConstraintsInfoFlagBitsFUCHSIA"
```

<a id="sym-1943253"></a>

## string_VkImageConstraintsInfoFlagsFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10716 · function

```
std::string string_VkImageConstraintsInfoFlagsFUCHSIA(VkImageConstraintsInfoFlagsFUCHSIA input_value)
```

AST · строки 10716–10729

```
10717 Объявляет — std::string ret;
10718 Объявляет — int index = 0;
10719 Цикл с условием — while(input_value)
10720   Если (input_value & 1)
10721     Если ( !ret.empty())
10721       Вызывает ret.append("|")
10722     Вызывает ret.append(string_VkImageConstraintsInfoFlagBitsFUCHSIA(static_cast<VkImageConstraintsInfoFlagBitsFUCHSIA>(1U << index)))
10724   Операция — ++index
10725   Обновляет input_value операцией >>= с 1
10727 Если (ret.empty())
10727   Вызывает ret.append("VkImageConstraintsInfoFlagsFUCHSIA(0)")
10728 Возвращает ret
```

<a id="sym-1943254"></a>

## string_VkFrameBoundaryFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10732 · function

```
const char * string_VkFrameBoundaryFlagBitsEXT(VkFrameBoundaryFlagBitsEXT input_value)
```

AST · строки 10732–10739

```
10733 Выбор ветви — switch (input_value)
10734   Ветка VK_FRAME_BOUNDARY_FRAME_END_BIT_EXT
10735     Возвращает "VK_FRAME_BOUNDARY_FRAME_END_BIT_EXT"
10736   Ветка default
10737     Возвращает "Unhandled VkFrameBoundaryFlagBitsEXT"
```

<a id="sym-1943255"></a>

## string_VkFrameBoundaryFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10742 · function

```
std::string string_VkFrameBoundaryFlagsEXT(VkFrameBoundaryFlagsEXT input_value)
```

AST · строки 10742–10755

```
10743 Объявляет — std::string ret;
10744 Объявляет — int index = 0;
10745 Цикл с условием — while(input_value)
10746   Если (input_value & 1)
10747     Если ( !ret.empty())
10747       Вызывает ret.append("|")
10748     Вызывает ret.append(string_VkFrameBoundaryFlagBitsEXT(static_cast<VkFrameBoundaryFlagBitsEXT>(1U << index)))
10750   Операция — ++index
10751   Обновляет input_value операцией >>= с 1
10753 Если (ret.empty())
10753   Вызывает ret.append("VkFrameBoundaryFlagsEXT(0)")
10754 Возвращает ret
```

<a id="sym-1943256"></a>

## string_VkVideoEncodeRgbModelConversionFlagBitsVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10757 · function

```
const char * string_VkVideoEncodeRgbModelConversionFlagBitsVALVE(VkVideoEncodeRgbModelConversionFlagBitsVALVE input_value)
```

AST · строки 10757–10772

```
10758 Выбор ветви — switch (input_value)
10759   Ветка VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_RGB_IDENTITY_BIT_VALVE
10760     Возвращает "VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_RGB_IDENTITY_BIT_VALVE"
10761   Ветка VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_IDENTITY_BIT_VALVE
10762     Возвращает "VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_IDENTITY_BIT_VALVE"
10763   Ветка VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_709_BIT_VALVE
10764     Возвращает "VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_709_BIT_VALVE"
10765   Ветка VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_601_BIT_VALVE
10766     Возвращает "VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_601_BIT_VALVE"
10767   Ветка VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_2020_BIT_VALVE
10768     Возвращает "VK_VIDEO_ENCODE_RGB_MODEL_CONVERSION_YCBCR_2020_BIT_VALVE"
10769   Ветка default
10770     Возвращает "Unhandled VkVideoEncodeRgbModelConversionFlagBitsVALVE"
```

<a id="sym-1943257"></a>

## string_VkVideoEncodeRgbModelConversionFlagsVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10775 · function

```
std::string string_VkVideoEncodeRgbModelConversionFlagsVALVE(VkVideoEncodeRgbModelConversionFlagsVALVE input_value)
```

AST · строки 10775–10788

```
10776 Объявляет — std::string ret;
10777 Объявляет — int index = 0;
10778 Цикл с условием — while(input_value)
10779   Если (input_value & 1)
10780     Если ( !ret.empty())
10780       Вызывает ret.append("|")
10781     Вызывает ret.append(string_VkVideoEncodeRgbModelConversionFlagBitsVALVE(static_cast<VkVideoEncodeRgbModelConversionFlagBitsVALVE>(1U << index)))
10783   Операция — ++index
10784   Обновляет input_value операцией >>= с 1
10786 Если (ret.empty())
10786   Вызывает ret.append("VkVideoEncodeRgbModelConversionFlagsVALVE(0)")
10787 Возвращает ret
```

<a id="sym-1943258"></a>

## string_VkVideoEncodeRgbRangeCompressionFlagBitsVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10790 · function

```
const char * string_VkVideoEncodeRgbRangeCompressionFlagBitsVALVE(VkVideoEncodeRgbRangeCompressionFlagBitsVALVE input_value)
```

AST · строки 10790–10799

```
10791 Выбор ветви — switch (input_value)
10792   Ветка VK_VIDEO_ENCODE_RGB_RANGE_COMPRESSION_FULL_RANGE_BIT_VALVE
10793     Возвращает "VK_VIDEO_ENCODE_RGB_RANGE_COMPRESSION_FULL_RANGE_BIT_VALVE"
10794   Ветка VK_VIDEO_ENCODE_RGB_RANGE_COMPRESSION_NARROW_RANGE_BIT_VALVE
10795     Возвращает "VK_VIDEO_ENCODE_RGB_RANGE_COMPRESSION_NARROW_RANGE_BIT_VALVE"
10796   Ветка default
10797     Возвращает "Unhandled VkVideoEncodeRgbRangeCompressionFlagBitsVALVE"
```

<a id="sym-1943259"></a>

## string_VkVideoEncodeRgbRangeCompressionFlagsVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10802 · function

```
std::string string_VkVideoEncodeRgbRangeCompressionFlagsVALVE(VkVideoEncodeRgbRangeCompressionFlagsVALVE input_value)
```

AST · строки 10802–10815

```
10803 Объявляет — std::string ret;
10804 Объявляет — int index = 0;
10805 Цикл с условием — while(input_value)
10806   Если (input_value & 1)
10807     Если ( !ret.empty())
10807       Вызывает ret.append("|")
10808     Вызывает ret.append(string_VkVideoEncodeRgbRangeCompressionFlagBitsVALVE(static_cast<VkVideoEncodeRgbRangeCompressionFlagBitsVALVE>(1U << index)))
10810   Операция — ++index
10811   Обновляет input_value операцией >>= с 1
10813 Если (ret.empty())
10813   Вызывает ret.append("VkVideoEncodeRgbRangeCompressionFlagsVALVE(0)")
10814 Возвращает ret
```

<a id="sym-1943260"></a>

## string_VkVideoEncodeRgbChromaOffsetFlagBitsVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10817 · function

```
const char * string_VkVideoEncodeRgbChromaOffsetFlagBitsVALVE(VkVideoEncodeRgbChromaOffsetFlagBitsVALVE input_value)
```

AST · строки 10817–10826

```
10818 Выбор ветви — switch (input_value)
10819   Ветка VK_VIDEO_ENCODE_RGB_CHROMA_OFFSET_COSITED_EVEN_BIT_VALVE
10820     Возвращает "VK_VIDEO_ENCODE_RGB_CHROMA_OFFSET_COSITED_EVEN_BIT_VALVE"
10821   Ветка VK_VIDEO_ENCODE_RGB_CHROMA_OFFSET_MIDPOINT_BIT_VALVE
10822     Возвращает "VK_VIDEO_ENCODE_RGB_CHROMA_OFFSET_MIDPOINT_BIT_VALVE"
10823   Ветка default
10824     Возвращает "Unhandled VkVideoEncodeRgbChromaOffsetFlagBitsVALVE"
```

<a id="sym-1943261"></a>

## string_VkVideoEncodeRgbChromaOffsetFlagsVALVE

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10829 · function

```
std::string string_VkVideoEncodeRgbChromaOffsetFlagsVALVE(VkVideoEncodeRgbChromaOffsetFlagsVALVE input_value)
```

AST · строки 10829–10842

```
10830 Объявляет — std::string ret;
10831 Объявляет — int index = 0;
10832 Цикл с условием — while(input_value)
10833   Если (input_value & 1)
10834     Если ( !ret.empty())
10834       Вызывает ret.append("|")
10835     Вызывает ret.append(string_VkVideoEncodeRgbChromaOffsetFlagBitsVALVE(static_cast<VkVideoEncodeRgbChromaOffsetFlagBitsVALVE>(1U << index)))
10837   Операция — ++index
10838   Обновляет input_value операцией >>= с 1
10840 Если (ret.empty())
10840   Вызывает ret.append("VkVideoEncodeRgbChromaOffsetFlagsVALVE(0)")
10841 Возвращает ret
```

<a id="sym-1943262"></a>

## string_VkBuildMicromapFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10844 · function

```
const char * string_VkBuildMicromapFlagBitsEXT(VkBuildMicromapFlagBitsEXT input_value)
```

AST · строки 10844–10855

```
10845 Выбор ветви — switch (input_value)
10846   Ветка VK_BUILD_MICROMAP_PREFER_FAST_TRACE_BIT_EXT
10847     Возвращает "VK_BUILD_MICROMAP_PREFER_FAST_TRACE_BIT_EXT"
10848   Ветка VK_BUILD_MICROMAP_PREFER_FAST_BUILD_BIT_EXT
10849     Возвращает "VK_BUILD_MICROMAP_PREFER_FAST_BUILD_BIT_EXT"
10850   Ветка VK_BUILD_MICROMAP_ALLOW_COMPACTION_BIT_EXT
10851     Возвращает "VK_BUILD_MICROMAP_ALLOW_COMPACTION_BIT_EXT"
10852   Ветка default
10853     Возвращает "Unhandled VkBuildMicromapFlagBitsEXT"
```

<a id="sym-1943263"></a>

## string_VkBuildMicromapFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10858 · function

```
std::string string_VkBuildMicromapFlagsEXT(VkBuildMicromapFlagsEXT input_value)
```

AST · строки 10858–10871

```
10859 Объявляет — std::string ret;
10860 Объявляет — int index = 0;
10861 Цикл с условием — while(input_value)
10862   Если (input_value & 1)
10863     Если ( !ret.empty())
10863       Вызывает ret.append("|")
10864     Вызывает ret.append(string_VkBuildMicromapFlagBitsEXT(static_cast<VkBuildMicromapFlagBitsEXT>(1U << index)))
10866   Операция — ++index
10867   Обновляет input_value операцией >>= с 1
10869 Если (ret.empty())
10869   Вызывает ret.append("VkBuildMicromapFlagsEXT(0)")
10870 Возвращает ret
```

<a id="sym-1943264"></a>

## string_VkMicromapCreateFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10873 · function

```
const char * string_VkMicromapCreateFlagBitsEXT(VkMicromapCreateFlagBitsEXT input_value)
```

AST · строки 10873–10880

```
10874 Выбор ветви — switch (input_value)
10875   Ветка VK_MICROMAP_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT_EXT
10876     Возвращает "VK_MICROMAP_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT_EXT"
10877   Ветка default
10878     Возвращает "Unhandled VkMicromapCreateFlagBitsEXT"
```

<a id="sym-1943265"></a>

## string_VkMicromapCreateFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10883 · function

```
std::string string_VkMicromapCreateFlagsEXT(VkMicromapCreateFlagsEXT input_value)
```

AST · строки 10883–10896

```
10884 Объявляет — std::string ret;
10885 Объявляет — int index = 0;
10886 Цикл с условием — while(input_value)
10887   Если (input_value & 1)
10888     Если ( !ret.empty())
10888       Вызывает ret.append("|")
10889     Вызывает ret.append(string_VkMicromapCreateFlagBitsEXT(static_cast<VkMicromapCreateFlagBitsEXT>(1U << index)))
10891   Операция — ++index
10892   Обновляет input_value операцией >>= с 1
10894 Если (ret.empty())
10894   Вызывает ret.append("VkMicromapCreateFlagsEXT(0)")
10895 Возвращает ret
```

<a id="sym-1943266"></a>

## string_VkPhysicalDeviceSchedulingControlsFlagBitsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10898 · function

```
const char * string_VkPhysicalDeviceSchedulingControlsFlagBitsARM(uint64_t input_value)
```

AST · строки 10898–10901

```
10899 Если (input_value == VK_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_SHADER_CORE_COUNT_ARM)
10899   Возвращает "VK_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_SHADER_CORE_COUNT_ARM"
10900 Возвращает "Unhandled VkPhysicalDeviceSchedulingControlsFlagBitsARM"
```

<a id="sym-1943267"></a>

## string_VkPhysicalDeviceSchedulingControlsFlagsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10904 · function

```
std::string string_VkPhysicalDeviceSchedulingControlsFlagsARM(VkPhysicalDeviceSchedulingControlsFlagsARM input_value)
```

AST · строки 10904–10917

```
10905 Объявляет — std::string ret;
10906 Объявляет — int index = 0;
10907 Цикл с условием — while(input_value)
10908   Если (input_value & 1)
10909     Если ( !ret.empty())
10909       Вызывает ret.append("|")
10910     Вызывает ret.append(string_VkPhysicalDeviceSchedulingControlsFlagBitsARM(static_cast<uint64_t>(1ULL << index)))
10912   Операция — ++index
10913   Обновляет input_value операцией >>= с 1
10915 Если (ret.empty())
10915   Вызывает ret.append("VkPhysicalDeviceSchedulingControlsFlagsARM(0)")
10916 Возвращает ret
```

<a id="sym-1943268"></a>

## string_VkMemoryDecompressionMethodFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10919 · function

```
const char * string_VkMemoryDecompressionMethodFlagBitsEXT(uint64_t input_value)
```

AST · строки 10919–10922

```
10920 Если (input_value == VK_MEMORY_DECOMPRESSION_METHOD_GDEFLATE_1_0_BIT_EXT)
10920   Возвращает "VK_MEMORY_DECOMPRESSION_METHOD_GDEFLATE_1_0_BIT_EXT"
10921 Возвращает "Unhandled VkMemoryDecompressionMethodFlagBitsEXT"
```

<a id="sym-1943269"></a>

## string_VkMemoryDecompressionMethodFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10925 · function

```
std::string string_VkMemoryDecompressionMethodFlagsEXT(VkMemoryDecompressionMethodFlagsEXT input_value)
```

AST · строки 10925–10938

```
10926 Объявляет — std::string ret;
10927 Объявляет — int index = 0;
10928 Цикл с условием — while(input_value)
10929   Если (input_value & 1)
10930     Если ( !ret.empty())
10930       Вызывает ret.append("|")
10931     Вызывает ret.append(string_VkMemoryDecompressionMethodFlagBitsEXT(static_cast<uint64_t>(1ULL << index)))
10933   Операция — ++index
10934   Обновляет input_value операцией >>= с 1
10936 Если (ret.empty())
10936   Вызывает ret.append("VkMemoryDecompressionMethodFlagsEXT(0)")
10937 Возвращает ret
```

<a id="sym-1943270"></a>

## string_VkTensorCreateFlagBitsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10940 · function

```
const char * string_VkTensorCreateFlagBitsARM(uint64_t input_value)
```

AST · строки 10940–10946

```
10941 Если (input_value == VK_TENSOR_CREATE_MUTABLE_FORMAT_BIT_ARM)
10941   Возвращает "VK_TENSOR_CREATE_MUTABLE_FORMAT_BIT_ARM"
10942 Если (input_value == VK_TENSOR_CREATE_PROTECTED_BIT_ARM)
10942   Возвращает "VK_TENSOR_CREATE_PROTECTED_BIT_ARM"
10943 Если (input_value == VK_TENSOR_CREATE_DESCRIPTOR_HEAP_CAPTURE_REPLAY_BIT_ARM)
10943   Возвращает "VK_TENSOR_CREATE_DESCRIPTOR_HEAP_CAPTURE_REPLAY_BIT_ARM"
10944 Если (input_value == VK_TENSOR_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_ARM)
10944   Возвращает "VK_TENSOR_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_ARM"
10945 Возвращает "Unhandled VkTensorCreateFlagBitsARM"
```

<a id="sym-1943271"></a>

## string_VkTensorCreateFlagsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10949 · function

```
std::string string_VkTensorCreateFlagsARM(VkTensorCreateFlagsARM input_value)
```

AST · строки 10949–10962

```
10950 Объявляет — std::string ret;
10951 Объявляет — int index = 0;
10952 Цикл с условием — while(input_value)
10953   Если (input_value & 1)
10954     Если ( !ret.empty())
10954       Вызывает ret.append("|")
10955     Вызывает ret.append(string_VkTensorCreateFlagBitsARM(static_cast<uint64_t>(1ULL << index)))
10957   Операция — ++index
10958   Обновляет input_value операцией >>= с 1
10960 Если (ret.empty())
10960   Вызывает ret.append("VkTensorCreateFlagsARM(0)")
10961 Возвращает ret
```

<a id="sym-1943272"></a>

## string_VkTensorUsageFlagBitsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10964 · function

```
const char * string_VkTensorUsageFlagBitsARM(uint64_t input_value)
```

AST · строки 10964–10971

```
10965 Если (input_value == VK_TENSOR_USAGE_SHADER_BIT_ARM)
10965   Возвращает "VK_TENSOR_USAGE_SHADER_BIT_ARM"
10966 Если (input_value == VK_TENSOR_USAGE_TRANSFER_SRC_BIT_ARM)
10966   Возвращает "VK_TENSOR_USAGE_TRANSFER_SRC_BIT_ARM"
10967 Если (input_value == VK_TENSOR_USAGE_TRANSFER_DST_BIT_ARM)
10967   Возвращает "VK_TENSOR_USAGE_TRANSFER_DST_BIT_ARM"
10968 Если (input_value == VK_TENSOR_USAGE_IMAGE_ALIASING_BIT_ARM)
10968   Возвращает "VK_TENSOR_USAGE_IMAGE_ALIASING_BIT_ARM"
10969 Если (input_value == VK_TENSOR_USAGE_DATA_GRAPH_BIT_ARM)
10969   Возвращает "VK_TENSOR_USAGE_DATA_GRAPH_BIT_ARM"
10970 Возвращает "Unhandled VkTensorUsageFlagBitsARM"
```

<a id="sym-1943273"></a>

## string_VkTensorUsageFlagsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10974 · function

```
std::string string_VkTensorUsageFlagsARM(VkTensorUsageFlagsARM input_value)
```

AST · строки 10974–10987

```
10975 Объявляет — std::string ret;
10976 Объявляет — int index = 0;
10977 Цикл с условием — while(input_value)
10978   Если (input_value & 1)
10979     Если ( !ret.empty())
10979       Вызывает ret.append("|")
10980     Вызывает ret.append(string_VkTensorUsageFlagBitsARM(static_cast<uint64_t>(1ULL << index)))
10982   Операция — ++index
10983   Обновляет input_value операцией >>= с 1
10985 Если (ret.empty())
10985   Вызывает ret.append("VkTensorUsageFlagsARM(0)")
10986 Возвращает ret
```

<a id="sym-1943274"></a>

## string_VkOpticalFlowGridSizeFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 10989 · function

```
const char * string_VkOpticalFlowGridSizeFlagBitsNV(VkOpticalFlowGridSizeFlagBitsNV input_value)
```

AST · строки 10989–11004

```
10990 Выбор ветви — switch (input_value)
10991   Ветка VK_OPTICAL_FLOW_GRID_SIZE_UNKNOWN_NV
10992     Возвращает "VK_OPTICAL_FLOW_GRID_SIZE_UNKNOWN_NV"
10993   Ветка VK_OPTICAL_FLOW_GRID_SIZE_1X1_BIT_NV
10994     Возвращает "VK_OPTICAL_FLOW_GRID_SIZE_1X1_BIT_NV"
10995   Ветка VK_OPTICAL_FLOW_GRID_SIZE_2X2_BIT_NV
10996     Возвращает "VK_OPTICAL_FLOW_GRID_SIZE_2X2_BIT_NV"
10997   Ветка VK_OPTICAL_FLOW_GRID_SIZE_4X4_BIT_NV
10998     Возвращает "VK_OPTICAL_FLOW_GRID_SIZE_4X4_BIT_NV"
10999   Ветка VK_OPTICAL_FLOW_GRID_SIZE_8X8_BIT_NV
11000     Возвращает "VK_OPTICAL_FLOW_GRID_SIZE_8X8_BIT_NV"
11001   Ветка default
11002     Возвращает "Unhandled VkOpticalFlowGridSizeFlagBitsNV"
```

<a id="sym-1943275"></a>

## string_VkOpticalFlowGridSizeFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11007 · function

```
std::string string_VkOpticalFlowGridSizeFlagsNV(VkOpticalFlowGridSizeFlagsNV input_value)
```

AST · строки 11007–11020

```
11008 Объявляет — std::string ret;
11009 Объявляет — int index = 0;
11010 Цикл с условием — while(input_value)
11011   Если (input_value & 1)
11012     Если ( !ret.empty())
11012       Вызывает ret.append("|")
11013     Вызывает ret.append(string_VkOpticalFlowGridSizeFlagBitsNV(static_cast<VkOpticalFlowGridSizeFlagBitsNV>(1U << index)))
11015   Операция — ++index
11016   Обновляет input_value операцией >>= с 1
11018 Если (ret.empty())
11018   Вызывает ret.append("VkOpticalFlowGridSizeFlagsNV(0)")
11019 Возвращает ret
```

<a id="sym-1943276"></a>

## string_VkOpticalFlowUsageFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11022 · function

```
const char * string_VkOpticalFlowUsageFlagBitsNV(VkOpticalFlowUsageFlagBitsNV input_value)
```

AST · строки 11022–11039

```
11023 Выбор ветви — switch (input_value)
11024   Ветка VK_OPTICAL_FLOW_USAGE_UNKNOWN_NV
11025     Возвращает "VK_OPTICAL_FLOW_USAGE_UNKNOWN_NV"
11026   Ветка VK_OPTICAL_FLOW_USAGE_INPUT_BIT_NV
11027     Возвращает "VK_OPTICAL_FLOW_USAGE_INPUT_BIT_NV"
11028   Ветка VK_OPTICAL_FLOW_USAGE_OUTPUT_BIT_NV
11029     Возвращает "VK_OPTICAL_FLOW_USAGE_OUTPUT_BIT_NV"
11030   Ветка VK_OPTICAL_FLOW_USAGE_HINT_BIT_NV
11031     Возвращает "VK_OPTICAL_FLOW_USAGE_HINT_BIT_NV"
11032   Ветка VK_OPTICAL_FLOW_USAGE_COST_BIT_NV
11033     Возвращает "VK_OPTICAL_FLOW_USAGE_COST_BIT_NV"
11034   Ветка VK_OPTICAL_FLOW_USAGE_GLOBAL_FLOW_BIT_NV
11035     Возвращает "VK_OPTICAL_FLOW_USAGE_GLOBAL_FLOW_BIT_NV"
11036   Ветка default
11037     Возвращает "Unhandled VkOpticalFlowUsageFlagBitsNV"
```

<a id="sym-1943277"></a>

## string_VkOpticalFlowUsageFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11042 · function

```
std::string string_VkOpticalFlowUsageFlagsNV(VkOpticalFlowUsageFlagsNV input_value)
```

AST · строки 11042–11055

```
11043 Объявляет — std::string ret;
11044 Объявляет — int index = 0;
11045 Цикл с условием — while(input_value)
11046   Если (input_value & 1)
11047     Если ( !ret.empty())
11047       Вызывает ret.append("|")
11048     Вызывает ret.append(string_VkOpticalFlowUsageFlagBitsNV(static_cast<VkOpticalFlowUsageFlagBitsNV>(1U << index)))
11050   Операция — ++index
11051   Обновляет input_value операцией >>= с 1
11053 Если (ret.empty())
11053   Вызывает ret.append("VkOpticalFlowUsageFlagsNV(0)")
11054 Возвращает ret
```

<a id="sym-1943278"></a>

## string_VkOpticalFlowSessionCreateFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11057 · function

```
const char * string_VkOpticalFlowSessionCreateFlagBitsNV(VkOpticalFlowSessionCreateFlagBitsNV input_value)
```

AST · строки 11057–11072

```
11058 Выбор ветви — switch (input_value)
11059   Ветка VK_OPTICAL_FLOW_SESSION_CREATE_ENABLE_HINT_BIT_NV
11060     Возвращает "VK_OPTICAL_FLOW_SESSION_CREATE_ENABLE_HINT_BIT_NV"
11061   Ветка VK_OPTICAL_FLOW_SESSION_CREATE_ENABLE_COST_BIT_NV
11062     Возвращает "VK_OPTICAL_FLOW_SESSION_CREATE_ENABLE_COST_BIT_NV"
11063   Ветка VK_OPTICAL_FLOW_SESSION_CREATE_ENABLE_GLOBAL_FLOW_BIT_NV
11064     Возвращает "VK_OPTICAL_FLOW_SESSION_CREATE_ENABLE_GLOBAL_FLOW_BIT_NV"
11065   Ветка VK_OPTICAL_FLOW_SESSION_CREATE_ALLOW_REGIONS_BIT_NV
11066     Возвращает "VK_OPTICAL_FLOW_SESSION_CREATE_ALLOW_REGIONS_BIT_NV"
11067   Ветка VK_OPTICAL_FLOW_SESSION_CREATE_BOTH_DIRECTIONS_BIT_NV
11068     Возвращает "VK_OPTICAL_FLOW_SESSION_CREATE_BOTH_DIRECTIONS_BIT_NV"
11069   Ветка default
11070     Возвращает "Unhandled VkOpticalFlowSessionCreateFlagBitsNV"
```

<a id="sym-1943279"></a>

## string_VkOpticalFlowSessionCreateFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11075 · function

```
std::string string_VkOpticalFlowSessionCreateFlagsNV(VkOpticalFlowSessionCreateFlagsNV input_value)
```

AST · строки 11075–11088

```
11076 Объявляет — std::string ret;
11077 Объявляет — int index = 0;
11078 Цикл с условием — while(input_value)
11079   Если (input_value & 1)
11080     Если ( !ret.empty())
11080       Вызывает ret.append("|")
11081     Вызывает ret.append(string_VkOpticalFlowSessionCreateFlagBitsNV(static_cast<VkOpticalFlowSessionCreateFlagBitsNV>(1U << index)))
11083   Операция — ++index
11084   Обновляет input_value операцией >>= с 1
11086 Если (ret.empty())
11086   Вызывает ret.append("VkOpticalFlowSessionCreateFlagsNV(0)")
11087 Возвращает ret
```

<a id="sym-1943280"></a>

## string_VkOpticalFlowExecuteFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11090 · function

```
const char * string_VkOpticalFlowExecuteFlagBitsNV(VkOpticalFlowExecuteFlagBitsNV input_value)
```

AST · строки 11090–11097

```
11091 Выбор ветви — switch (input_value)
11092   Ветка VK_OPTICAL_FLOW_EXECUTE_DISABLE_TEMPORAL_HINTS_BIT_NV
11093     Возвращает "VK_OPTICAL_FLOW_EXECUTE_DISABLE_TEMPORAL_HINTS_BIT_NV"
11094   Ветка default
11095     Возвращает "Unhandled VkOpticalFlowExecuteFlagBitsNV"
```

<a id="sym-1943281"></a>

## string_VkOpticalFlowExecuteFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11100 · function

```
std::string string_VkOpticalFlowExecuteFlagsNV(VkOpticalFlowExecuteFlagsNV input_value)
```

AST · строки 11100–11113

```
11101 Объявляет — std::string ret;
11102 Объявляет — int index = 0;
11103 Цикл с условием — while(input_value)
11104   Если (input_value & 1)
11105     Если ( !ret.empty())
11105       Вызывает ret.append("|")
11106     Вызывает ret.append(string_VkOpticalFlowExecuteFlagBitsNV(static_cast<VkOpticalFlowExecuteFlagBitsNV>(1U << index)))
11108   Операция — ++index
11109   Обновляет input_value операцией >>= с 1
11111 Если (ret.empty())
11111   Вызывает ret.append("VkOpticalFlowExecuteFlagsNV(0)")
11112 Возвращает ret
```

<a id="sym-1943282"></a>

## string_VkShaderCreateFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11115 · function

```
const char * string_VkShaderCreateFlagBitsEXT(VkShaderCreateFlagBitsEXT input_value)
```

AST · строки 11115–11140

```
11116 Выбор ветви — switch (input_value)
11117   Ветка VK_SHADER_CREATE_LINK_STAGE_BIT_EXT
11118     Возвращает "VK_SHADER_CREATE_LINK_STAGE_BIT_EXT"
11119   Ветка VK_SHADER_CREATE_DESCRIPTOR_HEAP_BIT_EXT
11120     Возвращает "VK_SHADER_CREATE_DESCRIPTOR_HEAP_BIT_EXT"
11121   Ветка VK_SHADER_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT_EXT
11122     Возвращает "VK_SHADER_CREATE_ALLOW_VARYING_SUBGROUP_SIZE_BIT_EXT"
11123   Ветка VK_SHADER_CREATE_REQUIRE_FULL_SUBGROUPS_BIT_EXT
11124     Возвращает "VK_SHADER_CREATE_REQUIRE_FULL_SUBGROUPS_BIT_EXT"
11125   Ветка VK_SHADER_CREATE_NO_TASK_SHADER_BIT_EXT
11126     Возвращает "VK_SHADER_CREATE_NO_TASK_SHADER_BIT_EXT"
11127   Ветка VK_SHADER_CREATE_DISPATCH_BASE_BIT_EXT
11128     Возвращает "VK_SHADER_CREATE_DISPATCH_BASE_BIT_EXT"
11129   Ветка VK_SHADER_CREATE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_EXT
11130     Возвращает "VK_SHADER_CREATE_FRAGMENT_SHADING_RATE_ATTACHMENT_BIT_EXT"
11131   Ветка VK_SHADER_CREATE_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT
11132     Возвращает "VK_SHADER_CREATE_FRAGMENT_DENSITY_MAP_ATTACHMENT_BIT_EXT"
11133   Ветка VK_SHADER_CREATE_INDIRECT_BINDABLE_BIT_EXT
11134     Возвращает "VK_SHADER_CREATE_INDIRECT_BINDABLE_BIT_EXT"
11135   Ветка VK_SHADER_CREATE_64_BIT_INDEXING_BIT_EXT
11136     Возвращает "VK_SHADER_CREATE_64_BIT_INDEXING_BIT_EXT"
11137   Ветка default
11138     Возвращает "Unhandled VkShaderCreateFlagBitsEXT"
```

<a id="sym-1943283"></a>

## string_VkShaderCreateFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11143 · function

```
std::string string_VkShaderCreateFlagsEXT(VkShaderCreateFlagsEXT input_value)
```

AST · строки 11143–11156

```
11144 Объявляет — std::string ret;
11145 Объявляет — int index = 0;
11146 Цикл с условием — while(input_value)
11147   Если (input_value & 1)
11148     Если ( !ret.empty())
11148       Вызывает ret.append("|")
11149     Вызывает ret.append(string_VkShaderCreateFlagBitsEXT(static_cast<VkShaderCreateFlagBitsEXT>(1U << index)))
11151   Операция — ++index
11152   Обновляет input_value операцией >>= с 1
11154 Если (ret.empty())
11154   Вызывает ret.append("VkShaderCreateFlagsEXT(0)")
11155 Возвращает ret
```

<a id="sym-1943284"></a>

## string_VkDataGraphPipelineSessionCreateFlagBitsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11158 · function

```
const char * string_VkDataGraphPipelineSessionCreateFlagBitsARM(uint64_t input_value)
```

AST · строки 11158–11161

```
11159 Если (input_value == VK_DATA_GRAPH_PIPELINE_SESSION_CREATE_PROTECTED_BIT_ARM)
11159   Возвращает "VK_DATA_GRAPH_PIPELINE_SESSION_CREATE_PROTECTED_BIT_ARM"
11160 Возвращает "Unhandled VkDataGraphPipelineSessionCreateFlagBitsARM"
```

<a id="sym-1943285"></a>

## string_VkDataGraphPipelineSessionCreateFlagsARM

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11164 · function

```
std::string string_VkDataGraphPipelineSessionCreateFlagsARM(VkDataGraphPipelineSessionCreateFlagsARM input_value)
```

AST · строки 11164–11177

```
11165 Объявляет — std::string ret;
11166 Объявляет — int index = 0;
11167 Цикл с условием — while(input_value)
11168   Если (input_value & 1)
11169     Если ( !ret.empty())
11169       Вызывает ret.append("|")
11170     Вызывает ret.append(string_VkDataGraphPipelineSessionCreateFlagBitsARM(static_cast<uint64_t>(1ULL << index)))
11172   Операция — ++index
11173   Обновляет input_value операцией >>= с 1
11175 Если (ret.empty())
11175   Вызывает ret.append("VkDataGraphPipelineSessionCreateFlagsARM(0)")
11176 Возвращает ret
```

<a id="sym-1943286"></a>

## string_VkClusterAccelerationStructureAddressResolutionFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11179 · function

```
const char * string_VkClusterAccelerationStructureAddressResolutionFlagBitsNV(VkClusterAccelerationStructureAddressResolutionFlagBitsNV input_value)
```

AST · строки 11179–11198

```
11180 Выбор ветви — switch (input_value)
11181   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_NONE_NV
11182     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_NONE_NV"
11183   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_DST_IMPLICIT_DATA_BIT_NV
11184     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_DST_IMPLICIT_DATA_BIT_NV"
11185   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_SCRATCH_DATA_BIT_NV
11186     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_SCRATCH_DATA_BIT_NV"
11187   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_DST_ADDRESS_ARRAY_BIT_NV
11188     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_DST_ADDRESS_ARRAY_BIT_NV"
11189   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_DST_SIZES_ARRAY_BIT_NV
11190     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_DST_SIZES_ARRAY_BIT_NV"
11191   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_SRC_INFOS_ARRAY_BIT_NV
11192     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_SRC_INFOS_ARRAY_BIT_NV"
11193   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_SRC_INFOS_COUNT_BIT_NV
11194     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_ADDRESS_RESOLUTION_INDIRECTED_SRC_INFOS_COUNT_BIT_NV"
11195   Ветка default
11196     Возвращает "Unhandled VkClusterAccelerationStructureAddressResolutionFlagBitsNV"
```

<a id="sym-1943287"></a>

## string_VkClusterAccelerationStructureAddressResolutionFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11201 · function

```
std::string string_VkClusterAccelerationStructureAddressResolutionFlagsNV(VkClusterAccelerationStructureAddressResolutionFlagsNV input_value)
```

AST · строки 11201–11214

```
11202 Объявляет — std::string ret;
11203 Объявляет — int index = 0;
11204 Цикл с условием — while(input_value)
11205   Если (input_value & 1)
11206     Если ( !ret.empty())
11206       Вызывает ret.append("|")
11207     Вызывает ret.append(string_VkClusterAccelerationStructureAddressResolutionFlagBitsNV(static_cast<VkClusterAccelerationStructureAddressResolutionFlagBitsNV>(1U << index)))
11209   Операция — ++index
11210   Обновляет input_value операцией >>= с 1
11212 Если (ret.empty())
11212   Вызывает ret.append("VkClusterAccelerationStructureAddressResolutionFlagsNV(0)")
11213 Возвращает ret
```

<a id="sym-1943288"></a>

## string_VkClusterAccelerationStructureClusterFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11216 · function

```
const char * string_VkClusterAccelerationStructureClusterFlagBitsNV(VkClusterAccelerationStructureClusterFlagBitsNV input_value)
```

AST · строки 11216–11223

```
11217 Выбор ветви — switch (input_value)
11218   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_CLUSTER_ALLOW_DISABLE_OPACITY_MICROMAPS_NV
11219     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_CLUSTER_ALLOW_DISABLE_OPACITY_MICROMAPS_NV"
11220   Ветка default
11221     Возвращает "Unhandled VkClusterAccelerationStructureClusterFlagBitsNV"
```

<a id="sym-1943289"></a>

## string_VkClusterAccelerationStructureClusterFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11226 · function

```
std::string string_VkClusterAccelerationStructureClusterFlagsNV(VkClusterAccelerationStructureClusterFlagsNV input_value)
```

AST · строки 11226–11239

```
11227 Объявляет — std::string ret;
11228 Объявляет — int index = 0;
11229 Цикл с условием — while(input_value)
11230   Если (input_value & 1)
11231     Если ( !ret.empty())
11231       Вызывает ret.append("|")
11232     Вызывает ret.append(string_VkClusterAccelerationStructureClusterFlagBitsNV(static_cast<VkClusterAccelerationStructureClusterFlagBitsNV>(1U << index)))
11234   Операция — ++index
11235   Обновляет input_value операцией >>= с 1
11237 Если (ret.empty())
11237   Вызывает ret.append("VkClusterAccelerationStructureClusterFlagsNV(0)")
11238 Возвращает ret
```

<a id="sym-1943290"></a>

## string_VkClusterAccelerationStructureGeometryFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11241 · function

```
const char * string_VkClusterAccelerationStructureGeometryFlagBitsNV(VkClusterAccelerationStructureGeometryFlagBitsNV input_value)
```

AST · строки 11241–11252

```
11242 Выбор ветви — switch (input_value)
11243   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_GEOMETRY_CULL_DISABLE_BIT_NV
11244     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_GEOMETRY_CULL_DISABLE_BIT_NV"
11245   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_GEOMETRY_NO_DUPLICATE_ANYHIT_INVOCATION_BIT_NV
11246     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_GEOMETRY_NO_DUPLICATE_ANYHIT_INVOCATION_BIT_NV"
11247   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_GEOMETRY_OPAQUE_BIT_NV
11248     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_GEOMETRY_OPAQUE_BIT_NV"
11249   Ветка default
11250     Возвращает "Unhandled VkClusterAccelerationStructureGeometryFlagBitsNV"
```

<a id="sym-1943291"></a>

## string_VkClusterAccelerationStructureGeometryFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11255 · function

```
std::string string_VkClusterAccelerationStructureGeometryFlagsNV(VkClusterAccelerationStructureGeometryFlagsNV input_value)
```

AST · строки 11255–11268

```
11256 Объявляет — std::string ret;
11257 Объявляет — int index = 0;
11258 Цикл с условием — while(input_value)
11259   Если (input_value & 1)
11260     Если ( !ret.empty())
11260       Вызывает ret.append("|")
11261     Вызывает ret.append(string_VkClusterAccelerationStructureGeometryFlagBitsNV(static_cast<VkClusterAccelerationStructureGeometryFlagBitsNV>(1U << index)))
11263   Операция — ++index
11264   Обновляет input_value операцией >>= с 1
11266 Если (ret.empty())
11266   Вызывает ret.append("VkClusterAccelerationStructureGeometryFlagsNV(0)")
11267 Возвращает ret
```

<a id="sym-1943292"></a>

## string_VkClusterAccelerationStructureIndexFormatFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11270 · function

```
const char * string_VkClusterAccelerationStructureIndexFormatFlagBitsNV(VkClusterAccelerationStructureIndexFormatFlagBitsNV input_value)
```

AST · строки 11270–11281

```
11271 Выбор ветви — switch (input_value)
11272   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_INDEX_FORMAT_8BIT_NV
11273     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_INDEX_FORMAT_8BIT_NV"
11274   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_INDEX_FORMAT_16BIT_NV
11275     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_INDEX_FORMAT_16BIT_NV"
11276   Ветка VK_CLUSTER_ACCELERATION_STRUCTURE_INDEX_FORMAT_32BIT_NV
11277     Возвращает "VK_CLUSTER_ACCELERATION_STRUCTURE_INDEX_FORMAT_32BIT_NV"
11278   Ветка default
11279     Возвращает "Unhandled VkClusterAccelerationStructureIndexFormatFlagBitsNV"
```

<a id="sym-1943293"></a>

## string_VkClusterAccelerationStructureIndexFormatFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11284 · function

```
std::string string_VkClusterAccelerationStructureIndexFormatFlagsNV(VkClusterAccelerationStructureIndexFormatFlagsNV input_value)
```

AST · строки 11284–11297

```
11285 Объявляет — std::string ret;
11286 Объявляет — int index = 0;
11287 Цикл с условием — while(input_value)
11288   Если (input_value & 1)
11289     Если ( !ret.empty())
11289       Вызывает ret.append("|")
11290     Вызывает ret.append(string_VkClusterAccelerationStructureIndexFormatFlagBitsNV(static_cast<VkClusterAccelerationStructureIndexFormatFlagBitsNV>(1U << index)))
11292   Операция — ++index
11293   Обновляет input_value операцией >>= с 1
11295 Если (ret.empty())
11295   Вызывает ret.append("VkClusterAccelerationStructureIndexFormatFlagsNV(0)")
11296 Возвращает ret
```

<a id="sym-1943294"></a>

## string_VkPartitionedAccelerationStructureInstanceFlagBitsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11299 · function

```
const char * string_VkPartitionedAccelerationStructureInstanceFlagBitsNV(VkPartitionedAccelerationStructureInstanceFlagBitsNV input_value)
```

AST · строки 11299–11314

```
11300 Выбор ветви — switch (input_value)
11301   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_TRIANGLE_FACING_CULL_DISABLE_BIT_NV
11302     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_TRIANGLE_FACING_CULL_DISABLE_BIT_NV"
11303   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_TRIANGLE_FLIP_FACING_BIT_NV
11304     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_TRIANGLE_FLIP_FACING_BIT_NV"
11305   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_FORCE_OPAQUE_BIT_NV
11306     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_FORCE_OPAQUE_BIT_NV"
11307   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_FORCE_NO_OPAQUE_BIT_NV
11308     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_FORCE_NO_OPAQUE_BIT_NV"
11309   Ветка VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_ENABLE_EXPLICIT_BOUNDING_BOX_NV
11310     Возвращает "VK_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCE_FLAG_ENABLE_EXPLICIT_BOUNDING_BOX_NV"
11311   Ветка default
11312     Возвращает "Unhandled VkPartitionedAccelerationStructureInstanceFlagBitsNV"
```

<a id="sym-1943295"></a>

## string_VkPartitionedAccelerationStructureInstanceFlagsNV

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11317 · function

```
std::string string_VkPartitionedAccelerationStructureInstanceFlagsNV(VkPartitionedAccelerationStructureInstanceFlagsNV input_value)
```

AST · строки 11317–11330

```
11318 Объявляет — std::string ret;
11319 Объявляет — int index = 0;
11320 Цикл с условием — while(input_value)
11321   Если (input_value & 1)
11322     Если ( !ret.empty())
11322       Вызывает ret.append("|")
11323     Вызывает ret.append(string_VkPartitionedAccelerationStructureInstanceFlagBitsNV(static_cast<VkPartitionedAccelerationStructureInstanceFlagBitsNV>(1U << index)))
11325   Операция — ++index
11326   Обновляет input_value операцией >>= с 1
11328 Если (ret.empty())
11328   Вызывает ret.append("VkPartitionedAccelerationStructureInstanceFlagsNV(0)")
11329 Возвращает ret
```

<a id="sym-1943296"></a>

## string_VkIndirectCommandsInputModeFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11332 · function

```
const char * string_VkIndirectCommandsInputModeFlagBitsEXT(VkIndirectCommandsInputModeFlagBitsEXT input_value)
```

AST · строки 11332–11341

```
11333 Выбор ветви — switch (input_value)
11334   Ветка VK_INDIRECT_COMMANDS_INPUT_MODE_VULKAN_INDEX_BUFFER_EXT
11335     Возвращает "VK_INDIRECT_COMMANDS_INPUT_MODE_VULKAN_INDEX_BUFFER_EXT"
11336   Ветка VK_INDIRECT_COMMANDS_INPUT_MODE_DXGI_INDEX_BUFFER_EXT
11337     Возвращает "VK_INDIRECT_COMMANDS_INPUT_MODE_DXGI_INDEX_BUFFER_EXT"
11338   Ветка default
11339     Возвращает "Unhandled VkIndirectCommandsInputModeFlagBitsEXT"
```

<a id="sym-1943297"></a>

## string_VkIndirectCommandsInputModeFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11344 · function

```
std::string string_VkIndirectCommandsInputModeFlagsEXT(VkIndirectCommandsInputModeFlagsEXT input_value)
```

AST · строки 11344–11357

```
11345 Объявляет — std::string ret;
11346 Объявляет — int index = 0;
11347 Цикл с условием — while(input_value)
11348   Если (input_value & 1)
11349     Если ( !ret.empty())
11349       Вызывает ret.append("|")
11350     Вызывает ret.append(string_VkIndirectCommandsInputModeFlagBitsEXT(static_cast<VkIndirectCommandsInputModeFlagBitsEXT>(1U << index)))
11352   Операция — ++index
11353   Обновляет input_value операцией >>= с 1
11355 Если (ret.empty())
11355   Вызывает ret.append("VkIndirectCommandsInputModeFlagsEXT(0)")
11356 Возвращает ret
```

<a id="sym-1943298"></a>

## string_VkIndirectCommandsLayoutUsageFlagBitsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11359 · function

```
const char * string_VkIndirectCommandsLayoutUsageFlagBitsEXT(VkIndirectCommandsLayoutUsageFlagBitsEXT input_value)
```

AST · строки 11359–11368

```
11360 Выбор ветви — switch (input_value)
11361   Ветка VK_INDIRECT_COMMANDS_LAYOUT_USAGE_EXPLICIT_PREPROCESS_BIT_EXT
11362     Возвращает "VK_INDIRECT_COMMANDS_LAYOUT_USAGE_EXPLICIT_PREPROCESS_BIT_EXT"
11363   Ветка VK_INDIRECT_COMMANDS_LAYOUT_USAGE_UNORDERED_SEQUENCES_BIT_EXT
11364     Возвращает "VK_INDIRECT_COMMANDS_LAYOUT_USAGE_UNORDERED_SEQUENCES_BIT_EXT"
11365   Ветка default
11366     Возвращает "Unhandled VkIndirectCommandsLayoutUsageFlagBitsEXT"
```

<a id="sym-1943299"></a>

## string_VkIndirectCommandsLayoutUsageFlagsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11371 · function

```
std::string string_VkIndirectCommandsLayoutUsageFlagsEXT(VkIndirectCommandsLayoutUsageFlagsEXT input_value)
```

AST · строки 11371–11384

```
11372 Объявляет — std::string ret;
11373 Объявляет — int index = 0;
11374 Цикл с условием — while(input_value)
11375   Если (input_value & 1)
11376     Если ( !ret.empty())
11376       Вызывает ret.append("|")
11377     Вызывает ret.append(string_VkIndirectCommandsLayoutUsageFlagBitsEXT(static_cast<VkIndirectCommandsLayoutUsageFlagBitsEXT>(1U << index)))
11379   Операция — ++index
11380   Обновляет input_value операцией >>= с 1
11382 Если (ret.empty())
11382   Вызывает ret.append("VkIndirectCommandsLayoutUsageFlagsEXT(0)")
11383 Возвращает ret
```

<a id="sym-1943300"></a>

## string_VkAccelerationStructureCreateFlagBitsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11386 · function

```
const char * string_VkAccelerationStructureCreateFlagBitsKHR(VkAccelerationStructureCreateFlagBitsKHR input_value)
```

AST · строки 11386–11397

```
11387 Выбор ветви — switch (input_value)
11388   Ветка VK_ACCELERATION_STRUCTURE_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT_KHR
11389     Возвращает "VK_ACCELERATION_STRUCTURE_CREATE_DEVICE_ADDRESS_CAPTURE_REPLAY_BIT_KHR"
11390   Ветка VK_ACCELERATION_STRUCTURE_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT
11391     Возвращает "VK_ACCELERATION_STRUCTURE_CREATE_DESCRIPTOR_BUFFER_CAPTURE_REPLAY_BIT_EXT"
11392   Ветка VK_ACCELERATION_STRUCTURE_CREATE_MOTION_BIT_NV
11393     Возвращает "VK_ACCELERATION_STRUCTURE_CREATE_MOTION_BIT_NV"
11394   Ветка default
11395     Возвращает "Unhandled VkAccelerationStructureCreateFlagBitsKHR"
```

<a id="sym-1943301"></a>

## string_VkAccelerationStructureCreateFlagsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11400 · function

```
std::string string_VkAccelerationStructureCreateFlagsKHR(VkAccelerationStructureCreateFlagsKHR input_value)
```

AST · строки 11400–11413

```
11401 Объявляет — std::string ret;
11402 Объявляет — int index = 0;
11403 Цикл с условием — while(input_value)
11404   Если (input_value & 1)
11405     Если ( !ret.empty())
11405       Вызывает ret.append("|")
11406     Вызывает ret.append(string_VkAccelerationStructureCreateFlagBitsKHR(static_cast<VkAccelerationStructureCreateFlagBitsKHR>(1U << index)))
11408   Операция — ++index
11409   Обновляет input_value операцией >>= с 1
11411 Если (ret.empty())
11411   Вызывает ret.append("VkAccelerationStructureCreateFlagsKHR(0)")
11412 Возвращает ret
```

<a id="sym-1943302"></a>

## string_VkStructureName

Source/ThirdParty/Vulkan/Include/vulkan/vk_enum_string_helper.h, строка 11418 · function

```
const char * string_VkStructureName(VkStructureType input_value)
```

AST · строки 11418–13811

```
11419 Выбор ветви — switch (input_value)
11420   Ветка VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER
11421     Возвращает "VkBufferMemoryBarrier"
11422   Ветка VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER
11423     Возвращает "VkImageMemoryBarrier"
11424   Ветка VK_STRUCTURE_TYPE_MEMORY_BARRIER
11425     Возвращает "VkMemoryBarrier"
11426   Ветка VK_STRUCTURE_TYPE_APPLICATION_INFO
11427     Возвращает "VkApplicationInfo"
11428   Ветка VK_STRUCTURE_TYPE_INSTANCE_CREATE_INFO
11429     Возвращает "VkInstanceCreateInfo"
11430   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_CREATE_INFO
11431     Возвращает "VkDeviceQueueCreateInfo"
11432   Ветка VK_STRUCTURE_TYPE_DEVICE_CREATE_INFO
11433     Возвращает "VkDeviceCreateInfo"
11434   Ветка VK_STRUCTURE_TYPE_SUBMIT_INFO
11435     Возвращает "VkSubmitInfo"
11436   Ветка VK_STRUCTURE_TYPE_MAPPED_MEMORY_RANGE
11437     Возвращает "VkMappedMemoryRange"
11438   Ветка VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_INFO
11439     Возвращает "VkMemoryAllocateInfo"
11440   Ветка VK_STRUCTURE_TYPE_BIND_SPARSE_INFO
11441     Возвращает "VkBindSparseInfo"
11442   Ветка VK_STRUCTURE_TYPE_FENCE_CREATE_INFO
11443     Возвращает "VkFenceCreateInfo"
11444   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_CREATE_INFO
11445     Возвращает "VkSemaphoreCreateInfo"
11446   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_CREATE_INFO
11447     Возвращает "VkQueryPoolCreateInfo"
11448   Ветка VK_STRUCTURE_TYPE_BUFFER_CREATE_INFO
11449     Возвращает "VkBufferCreateInfo"
11450   Ветка VK_STRUCTURE_TYPE_IMAGE_CREATE_INFO
11451     Возвращает "VkImageCreateInfo"
11452   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_CREATE_INFO
11453     Возвращает "VkImageViewCreateInfo"
11454   Ветка VK_STRUCTURE_TYPE_COMMAND_POOL_CREATE_INFO
11455     Возвращает "VkCommandPoolCreateInfo"
11456   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_ALLOCATE_INFO
11457     Возвращает "VkCommandBufferAllocateInfo"
11458   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_INFO
11459     Возвращает "VkCommandBufferInheritanceInfo"
11460   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_BEGIN_INFO
11461     Возвращает "VkCommandBufferBeginInfo"
11462   Ветка VK_STRUCTURE_TYPE_EVENT_CREATE_INFO
11463     Возвращает "VkEventCreateInfo"
11464   Ветка VK_STRUCTURE_TYPE_BUFFER_VIEW_CREATE_INFO
11465     Возвращает "VkBufferViewCreateInfo"
11466   Ветка VK_STRUCTURE_TYPE_SHADER_MODULE_CREATE_INFO
11467     Возвращает "VkShaderModuleCreateInfo"
11468   Ветка VK_STRUCTURE_TYPE_PIPELINE_CACHE_CREATE_INFO
11469     Возвращает "VkPipelineCacheCreateInfo"
11470   Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_CREATE_INFO
11471     Возвращает "VkPipelineShaderStageCreateInfo"
11472   Ветка VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_CREATE_INFO
11473     Возвращает "VkComputePipelineCreateInfo"
11474   Ветка VK_STRUCTURE_TYPE_PIPELINE_LAYOUT_CREATE_INFO
11475     Возвращает "VkPipelineLayoutCreateInfo"
11476   Ветка VK_STRUCTURE_TYPE_SAMPLER_CREATE_INFO
11477     Возвращает "VkSamplerCreateInfo"
11478   Ветка VK_STRUCTURE_TYPE_COPY_DESCRIPTOR_SET
11479     Возвращает "VkCopyDescriptorSet"
11480   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_CREATE_INFO
11481     Возвращает "VkDescriptorPoolCreateInfo"
11482   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_ALLOCATE_INFO
11483     Возвращает "VkDescriptorSetAllocateInfo"
11484   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_CREATE_INFO
11485     Возвращает "VkDescriptorSetLayoutCreateInfo"
11486   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET
11487     Возвращает "VkWriteDescriptorSet"
11488   Ветка VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_STATE_CREATE_INFO
11489     Возвращает "VkPipelineVertexInputStateCreateInfo"
11490   Ветка VK_STRUCTURE_TYPE_PIPELINE_INPUT_ASSEMBLY_STATE_CREATE_INFO
11491     Возвращает "VkPipelineInputAssemblyStateCreateInfo"
11492   Ветка VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_STATE_CREATE_INFO
11493     Возвращает "VkPipelineTessellationStateCreateInfo"
11494   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_STATE_CREATE_INFO
11495     Возвращает "VkPipelineViewportStateCreateInfo"
11496   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_CREATE_INFO
11497     Возвращает "VkPipelineRasterizationStateCreateInfo"
11498   Ветка VK_STRUCTURE_TYPE_PIPELINE_MULTISAMPLE_STATE_CREATE_INFO
11499     Возвращает "VkPipelineMultisampleStateCreateInfo"
11500   Ветка VK_STRUCTURE_TYPE_PIPELINE_DEPTH_STENCIL_STATE_CREATE_INFO
11501     Возвращает "VkPipelineDepthStencilStateCreateInfo"
11502   Ветка VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_STATE_CREATE_INFO
11503     Возвращает "VkPipelineColorBlendStateCreateInfo"
11504   Ветка VK_STRUCTURE_TYPE_PIPELINE_DYNAMIC_STATE_CREATE_INFO
11505     Возвращает "VkPipelineDynamicStateCreateInfo"
11506   Ветка VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_CREATE_INFO
11507     Возвращает "VkGraphicsPipelineCreateInfo"
11508   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_CREATE_INFO
11509     Возвращает "VkFramebufferCreateInfo"
11510   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO
11511     Возвращает "VkRenderPassCreateInfo"
11512   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_BEGIN_INFO
11513     Возвращает "VkRenderPassBeginInfo"
11514   Ветка VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_INFO
11515     Возвращает "VkBindBufferMemoryInfo"
11516   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_INFO
11517     Возвращает "VkBindImageMemoryInfo"
11518   Ветка VK_STRUCTURE_TYPE_MEMORY_DEDICATED_REQUIREMENTS
11519     Возвращает "VkMemoryDedicatedRequirements"
11520   Ветка VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO
11521     Возвращает "VkMemoryDedicatedAllocateInfo"
11522   Ветка VK_STRUCTURE_TYPE_MEMORY_ALLOCATE_FLAGS_INFO
11523     Возвращает "VkMemoryAllocateFlagsInfo"
11524   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_COMMAND_BUFFER_BEGIN_INFO
11525     Возвращает "VkDeviceGroupCommandBufferBeginInfo"
11526   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_SUBMIT_INFO
11527     Возвращает "VkDeviceGroupSubmitInfo"
11528   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_BIND_SPARSE_INFO
11529     Возвращает "VkDeviceGroupBindSparseInfo"
11530   Ветка VK_STRUCTURE_TYPE_BIND_BUFFER_MEMORY_DEVICE_GROUP_INFO
11531     Возвращает "VkBindBufferMemoryDeviceGroupInfo"
11532   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_DEVICE_GROUP_INFO
11533     Возвращает "VkBindImageMemoryDeviceGroupInfo"
11534   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GROUP_PROPERTIES
11535     Возвращает "VkPhysicalDeviceGroupProperties"
11536   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_DEVICE_CREATE_INFO
11537     Возвращает "VkDeviceGroupDeviceCreateInfo"
11538   Ветка VK_STRUCTURE_TYPE_BUFFER_MEMORY_REQUIREMENTS_INFO_2
11539     Возвращает "VkBufferMemoryRequirementsInfo2"
11540   Ветка VK_STRUCTURE_TYPE_IMAGE_MEMORY_REQUIREMENTS_INFO_2
11541     Возвращает "VkImageMemoryRequirementsInfo2"
11542   Ветка VK_STRUCTURE_TYPE_IMAGE_SPARSE_MEMORY_REQUIREMENTS_INFO_2
11543     Возвращает "VkImageSparseMemoryRequirementsInfo2"
11544   Ветка VK_STRUCTURE_TYPE_MEMORY_REQUIREMENTS_2
11545     Возвращает "VkMemoryRequirements2"
11546   Ветка VK_STRUCTURE_TYPE_SPARSE_IMAGE_MEMORY_REQUIREMENTS_2
11547     Возвращает "VkSparseImageMemoryRequirements2"
11548   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FEATURES_2
11549     Возвращает "VkPhysicalDeviceFeatures2"
11550   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROPERTIES_2
11551     Возвращает "VkPhysicalDeviceProperties2"
11552   Ветка VK_STRUCTURE_TYPE_FORMAT_PROPERTIES_2
11553     Возвращает "VkFormatProperties2"
11554   Ветка VK_STRUCTURE_TYPE_IMAGE_FORMAT_PROPERTIES_2
11555     Возвращает "VkImageFormatProperties2"
11556   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_FORMAT_INFO_2
11557     Возвращает "VkPhysicalDeviceImageFormatInfo2"
11558   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_PROPERTIES_2
11559     Возвращает "VkQueueFamilyProperties2"
11560   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PROPERTIES_2
11561     Возвращает "VkPhysicalDeviceMemoryProperties2"
11562   Ветка VK_STRUCTURE_TYPE_SPARSE_IMAGE_FORMAT_PROPERTIES_2
11563     Возвращает "VkSparseImageFormatProperties2"
11564   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SPARSE_IMAGE_FORMAT_INFO_2
11565     Возвращает "VkPhysicalDeviceSparseImageFormatInfo2"
11566   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_USAGE_CREATE_INFO
11567     Возвращает "VkImageViewUsageCreateInfo"
11568   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_FEATURES
11569     Возвращает "VkPhysicalDeviceProtectedMemoryFeatures"
11570   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROTECTED_MEMORY_PROPERTIES
11571     Возвращает "VkPhysicalDeviceProtectedMemoryProperties"
11572   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_INFO_2
11573     Возвращает "VkDeviceQueueInfo2"
11574   Ветка VK_STRUCTURE_TYPE_PROTECTED_SUBMIT_INFO
11575     Возвращает "VkProtectedSubmitInfo"
11576   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_PLANE_MEMORY_INFO
11577     Возвращает "VkBindImagePlaneMemoryInfo"
11578   Ветка VK_STRUCTURE_TYPE_IMAGE_PLANE_MEMORY_REQUIREMENTS_INFO
11579     Возвращает "VkImagePlaneMemoryRequirementsInfo"
11580   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_IMAGE_FORMAT_INFO
11581     Возвращает "VkPhysicalDeviceExternalImageFormatInfo"
11582   Ветка VK_STRUCTURE_TYPE_EXTERNAL_IMAGE_FORMAT_PROPERTIES
11583     Возвращает "VkExternalImageFormatProperties"
11584   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_BUFFER_INFO
11585     Возвращает "VkPhysicalDeviceExternalBufferInfo"
11586   Ветка VK_STRUCTURE_TYPE_EXTERNAL_BUFFER_PROPERTIES
11587     Возвращает "VkExternalBufferProperties"
11588   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ID_PROPERTIES
11589     Возвращает "VkPhysicalDeviceIDProperties"
11590   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO
11591     Возвращает "VkExternalMemoryImageCreateInfo"
11592   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_BUFFER_CREATE_INFO
11593     Возвращает "VkExternalMemoryBufferCreateInfo"
11594   Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO
11595     Возвращает "VkExportMemoryAllocateInfo"
11596   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FENCE_INFO
11597     Возвращает "VkPhysicalDeviceExternalFenceInfo"
11598   Ветка VK_STRUCTURE_TYPE_EXTERNAL_FENCE_PROPERTIES
11599     Возвращает "VkExternalFenceProperties"
11600   Ветка VK_STRUCTURE_TYPE_EXPORT_FENCE_CREATE_INFO
11601     Возвращает "VkExportFenceCreateInfo"
11602   Ветка VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_CREATE_INFO
11603     Возвращает "VkExportSemaphoreCreateInfo"
11604   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_SEMAPHORE_INFO
11605     Возвращает "VkPhysicalDeviceExternalSemaphoreInfo"
11606   Ветка VK_STRUCTURE_TYPE_EXTERNAL_SEMAPHORE_PROPERTIES
11607     Возвращает "VkExternalSemaphoreProperties"
11608   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_PROPERTIES
11609     Возвращает "VkPhysicalDeviceSubgroupProperties"
11610   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_16BIT_STORAGE_FEATURES
11611     Возвращает "VkPhysicalDevice16BitStorageFeatures"
11612   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VARIABLE_POINTERS_FEATURES
11613     Возвращает "VkPhysicalDeviceVariablePointersFeatures"
11614   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_UPDATE_TEMPLATE_CREATE_INFO
11615     Возвращает "VkDescriptorUpdateTemplateCreateInfo"
11616   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_3_PROPERTIES
11617     Возвращает "VkPhysicalDeviceMaintenance3Properties"
11618   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_SUPPORT
11619     Возвращает "VkDescriptorSetLayoutSupport"
11620   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_CREATE_INFO
11621     Возвращает "VkSamplerYcbcrConversionCreateInfo"
11622   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_INFO
11623     Возвращает "VkSamplerYcbcrConversionInfo"
11624   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_YCBCR_CONVERSION_FEATURES
11625     Возвращает "VkPhysicalDeviceSamplerYcbcrConversionFeatures"
11626   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_IMAGE_FORMAT_PROPERTIES
11627     Возвращает "VkSamplerYcbcrConversionImageFormatProperties"
11628   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_RENDER_PASS_BEGIN_INFO
11629     Возвращает "VkDeviceGroupRenderPassBeginInfo"
11630   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_POINT_CLIPPING_PROPERTIES
11631     Возвращает "VkPhysicalDevicePointClippingProperties"
11632   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_INPUT_ATTACHMENT_ASPECT_CREATE_INFO
11633     Возвращает "VkRenderPassInputAttachmentAspectCreateInfo"
11634   Ветка VK_STRUCTURE_TYPE_PIPELINE_TESSELLATION_DOMAIN_ORIGIN_STATE_CREATE_INFO
11635     Возвращает "VkPipelineTessellationDomainOriginStateCreateInfo"
11636   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_MULTIVIEW_CREATE_INFO
11637     Возвращает "VkRenderPassMultiviewCreateInfo"
11638   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_FEATURES
11639     Возвращает "VkPhysicalDeviceMultiviewFeatures"
11640   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PROPERTIES
11641     Возвращает "VkPhysicalDeviceMultiviewProperties"
11642   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DRAW_PARAMETERS_FEATURES
11643     Возвращает "VkPhysicalDeviceShaderDrawParametersFeatures"
11644   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_FEATURES
11645     Возвращает "VkPhysicalDeviceVulkan11Features"
11646   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_1_PROPERTIES
11647     Возвращает "VkPhysicalDeviceVulkan11Properties"
11648   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_FEATURES
11649     Возвращает "VkPhysicalDeviceVulkan12Features"
11650   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_2_PROPERTIES
11651     Возвращает "VkPhysicalDeviceVulkan12Properties"
11652   Ветка VK_STRUCTURE_TYPE_IMAGE_FORMAT_LIST_CREATE_INFO
11653     Возвращает "VkImageFormatListCreateInfo"
11654   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRIVER_PROPERTIES
11655     Возвращает "VkPhysicalDeviceDriverProperties"
11656   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_MEMORY_MODEL_FEATURES
11657     Возвращает "VkPhysicalDeviceVulkanMemoryModelFeatures"
11658   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_QUERY_RESET_FEATURES
11659     Возвращает "VkPhysicalDeviceHostQueryResetFeatures"
11660   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_FEATURES
11661     Возвращает "VkPhysicalDeviceTimelineSemaphoreFeatures"
11662   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TIMELINE_SEMAPHORE_PROPERTIES
11663     Возвращает "VkPhysicalDeviceTimelineSemaphoreProperties"
11664   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_TYPE_CREATE_INFO
11665     Возвращает "VkSemaphoreTypeCreateInfo"
11666   Ветка VK_STRUCTURE_TYPE_TIMELINE_SEMAPHORE_SUBMIT_INFO
11667     Возвращает "VkTimelineSemaphoreSubmitInfo"
11668   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_WAIT_INFO
11669     Возвращает "VkSemaphoreWaitInfo"
11670   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_SIGNAL_INFO
11671     Возвращает "VkSemaphoreSignalInfo"
11672   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES
11673     Возвращает "VkPhysicalDeviceBufferDeviceAddressFeatures"
11674   Ветка VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_INFO
11675     Возвращает "VkBufferDeviceAddressInfo"
11676   Ветка VK_STRUCTURE_TYPE_BUFFER_OPAQUE_CAPTURE_ADDRESS_CREATE_INFO
11677     Возвращает "VkBufferOpaqueCaptureAddressCreateInfo"
11678   Ветка VK_STRUCTURE_TYPE_MEMORY_OPAQUE_CAPTURE_ADDRESS_ALLOCATE_INFO
11679     Возвращает "VkMemoryOpaqueCaptureAddressAllocateInfo"
11680   Ветка VK_STRUCTURE_TYPE_DEVICE_MEMORY_OPAQUE_CAPTURE_ADDRESS_INFO
11681     Возвращает "VkDeviceMemoryOpaqueCaptureAddressInfo"
11682   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_8BIT_STORAGE_FEATURES
11683     Возвращает "VkPhysicalDevice8BitStorageFeatures"
11684   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_INT64_FEATURES
11685     Возвращает "VkPhysicalDeviceShaderAtomicInt64Features"
11686   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT16_INT8_FEATURES
11687     Возвращает "VkPhysicalDeviceShaderFloat16Int8Features"
11688   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FLOAT_CONTROLS_PROPERTIES
11689     Возвращает "VkPhysicalDeviceFloatControlsProperties"
11690   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_BINDING_FLAGS_CREATE_INFO
11691     Возвращает "VkDescriptorSetLayoutBindingFlagsCreateInfo"
11692   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_FEATURES
11693     Возвращает "VkPhysicalDeviceDescriptorIndexingFeatures"
11694   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_INDEXING_PROPERTIES
11695     Возвращает "VkPhysicalDeviceDescriptorIndexingProperties"
11696   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_ALLOCATE_INFO
11697     Возвращает "VkDescriptorSetVariableDescriptorCountAllocateInfo"
11698   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_VARIABLE_DESCRIPTOR_COUNT_LAYOUT_SUPPORT
11699     Возвращает "VkDescriptorSetVariableDescriptorCountLayoutSupport"
11700   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCALAR_BLOCK_LAYOUT_FEATURES
11701     Возвращает "VkPhysicalDeviceScalarBlockLayoutFeatures"
11702   Ветка VK_STRUCTURE_TYPE_SAMPLER_REDUCTION_MODE_CREATE_INFO
11703     Возвращает "VkSamplerReductionModeCreateInfo"
11704   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLER_FILTER_MINMAX_PROPERTIES
11705     Возвращает "VkPhysicalDeviceSamplerFilterMinmaxProperties"
11706   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFORM_BUFFER_STANDARD_LAYOUT_FEATURES
11707     Возвращает "VkPhysicalDeviceUniformBufferStandardLayoutFeatures"
11708   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_EXTENDED_TYPES_FEATURES
11709     Возвращает "VkPhysicalDeviceShaderSubgroupExtendedTypesFeatures"
11710   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_2
11711     Возвращает "VkAttachmentDescription2"
11712   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_2
11713     Возвращает "VkAttachmentReference2"
11714   Ветка VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_2
11715     Возвращает "VkSubpassDescription2"
11716   Ветка VK_STRUCTURE_TYPE_SUBPASS_DEPENDENCY_2
11717     Возвращает "VkSubpassDependency2"
11718   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATE_INFO_2
11719     Возвращает "VkRenderPassCreateInfo2"
11720   Ветка VK_STRUCTURE_TYPE_SUBPASS_BEGIN_INFO
11721     Возвращает "VkSubpassBeginInfo"
11722   Ветка VK_STRUCTURE_TYPE_SUBPASS_END_INFO
11723     Возвращает "VkSubpassEndInfo"
11724   Ветка VK_STRUCTURE_TYPE_SUBPASS_DESCRIPTION_DEPTH_STENCIL_RESOLVE
11725     Возвращает "VkSubpassDescriptionDepthStencilResolve"
11726   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_STENCIL_RESOLVE_PROPERTIES
11727     Возвращает "VkPhysicalDeviceDepthStencilResolveProperties"
11728   Ветка VK_STRUCTURE_TYPE_IMAGE_STENCIL_USAGE_CREATE_INFO
11729     Возвращает "VkImageStencilUsageCreateInfo"
11730   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGELESS_FRAMEBUFFER_FEATURES
11731     Возвращает "VkPhysicalDeviceImagelessFramebufferFeatures"
11732   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENT_IMAGE_INFO
11733     Возвращает "VkFramebufferAttachmentImageInfo"
11734   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_ATTACHMENTS_CREATE_INFO
11735     Возвращает "VkFramebufferAttachmentsCreateInfo"
11736   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_ATTACHMENT_BEGIN_INFO
11737     Возвращает "VkRenderPassAttachmentBeginInfo"
11738   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SEPARATE_DEPTH_STENCIL_LAYOUTS_FEATURES
11739     Возвращает "VkPhysicalDeviceSeparateDepthStencilLayoutsFeatures"
11740   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_REFERENCE_STENCIL_LAYOUT
11741     Возвращает "VkAttachmentReferenceStencilLayout"
11742   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_DESCRIPTION_STENCIL_LAYOUT
11743     Возвращает "VkAttachmentDescriptionStencilLayout"
11744   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_FEATURES
11745     Возвращает "VkPhysicalDeviceVulkan13Features"
11746   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_3_PROPERTIES
11747     Возвращает "VkPhysicalDeviceVulkan13Properties"
11748   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TOOL_PROPERTIES
11749     Возвращает "VkPhysicalDeviceToolProperties"
11750   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIVATE_DATA_FEATURES
11751     Возвращает "VkPhysicalDevicePrivateDataFeatures"
11752   Ветка VK_STRUCTURE_TYPE_DEVICE_PRIVATE_DATA_CREATE_INFO
11753     Возвращает "VkDevicePrivateDataCreateInfo"
11754   Ветка VK_STRUCTURE_TYPE_PRIVATE_DATA_SLOT_CREATE_INFO
11755     Возвращает "VkPrivateDataSlotCreateInfo"
11756   Ветка VK_STRUCTURE_TYPE_MEMORY_BARRIER_2
11757     Возвращает "VkMemoryBarrier2"
11758   Ветка VK_STRUCTURE_TYPE_BUFFER_MEMORY_BARRIER_2
11759     Возвращает "VkBufferMemoryBarrier2"
11760   Ветка VK_STRUCTURE_TYPE_IMAGE_MEMORY_BARRIER_2
11761     Возвращает "VkImageMemoryBarrier2"
11762   Ветка VK_STRUCTURE_TYPE_DEPENDENCY_INFO
11763     Возвращает "VkDependencyInfo"
11764   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_SUBMIT_INFO
11765     Возвращает "VkSemaphoreSubmitInfo"
11766   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_SUBMIT_INFO
11767     Возвращает "VkCommandBufferSubmitInfo"
11768   Ветка VK_STRUCTURE_TYPE_SUBMIT_INFO_2
11769     Возвращает "VkSubmitInfo2"
11770   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SYNCHRONIZATION_2_FEATURES
11771     Возвращает "VkPhysicalDeviceSynchronization2Features"
11772   Ветка VK_STRUCTURE_TYPE_BUFFER_COPY_2
11773     Возвращает "VkBufferCopy2"
11774   Ветка VK_STRUCTURE_TYPE_COPY_BUFFER_INFO_2
11775     Возвращает "VkCopyBufferInfo2"
11776   Ветка VK_STRUCTURE_TYPE_IMAGE_COPY_2
11777     Возвращает "VkImageCopy2"
11778   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_INFO_2
11779     Возвращает "VkCopyImageInfo2"
11780   Ветка VK_STRUCTURE_TYPE_BUFFER_IMAGE_COPY_2
11781     Возвращает "VkBufferImageCopy2"
11782   Ветка VK_STRUCTURE_TYPE_COPY_BUFFER_TO_IMAGE_INFO_2
11783     Возвращает "VkCopyBufferToImageInfo2"
11784   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_TO_BUFFER_INFO_2
11785     Возвращает "VkCopyImageToBufferInfo2"
11786   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_HDR_FEATURES
11787     Возвращает "VkPhysicalDeviceTextureCompressionASTCHDRFeatures"
11788   Ветка VK_STRUCTURE_TYPE_FORMAT_PROPERTIES_3
11789     Возвращает "VkFormatProperties3"
11790   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_FEATURES
11791     Возвращает "VkPhysicalDeviceMaintenance4Features"
11792   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_4_PROPERTIES
11793     Возвращает "VkPhysicalDeviceMaintenance4Properties"
11794   Ветка VK_STRUCTURE_TYPE_DEVICE_BUFFER_MEMORY_REQUIREMENTS
11795     Возвращает "VkDeviceBufferMemoryRequirements"
11796   Ветка VK_STRUCTURE_TYPE_DEVICE_IMAGE_MEMORY_REQUIREMENTS
11797     Возвращает "VkDeviceImageMemoryRequirements"
11798   Ветка VK_STRUCTURE_TYPE_PIPELINE_CREATION_FEEDBACK_CREATE_INFO
11799     Возвращает "VkPipelineCreationFeedbackCreateInfo"
11800   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TERMINATE_INVOCATION_FEATURES
11801     Возвращает "VkPhysicalDeviceShaderTerminateInvocationFeatures"
11802   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_DEMOTE_TO_HELPER_INVOCATION_FEATURES
11803     Возвращает "VkPhysicalDeviceShaderDemoteToHelperInvocationFeatures"
11804   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CREATION_CACHE_CONTROL_FEATURES
11805     Возвращает "VkPhysicalDevicePipelineCreationCacheControlFeatures"
11806   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_WORKGROUP_MEMORY_FEATURES
11807     Возвращает "VkPhysicalDeviceZeroInitializeWorkgroupMemoryFeatures"
11808   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ROBUSTNESS_FEATURES
11809     Возвращает "VkPhysicalDeviceImageRobustnessFeatures"
11810   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_FEATURES
11811     Возвращает "VkPhysicalDeviceSubgroupSizeControlFeatures"
11812   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBGROUP_SIZE_CONTROL_PROPERTIES
11813     Возвращает "VkPhysicalDeviceSubgroupSizeControlProperties"
11814   Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_REQUIRED_SUBGROUP_SIZE_CREATE_INFO
11815     Возвращает "VkPipelineShaderStageRequiredSubgroupSizeCreateInfo"
11816   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_FEATURES
11817     Возвращает "VkPhysicalDeviceInlineUniformBlockFeatures"
11818   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INLINE_UNIFORM_BLOCK_PROPERTIES
11819     Возвращает "VkPhysicalDeviceInlineUniformBlockProperties"
11820   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_INLINE_UNIFORM_BLOCK
11821     Возвращает "VkWriteDescriptorSetInlineUniformBlock"
11822   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_POOL_INLINE_UNIFORM_BLOCK_CREATE_INFO
11823     Возвращает "VkDescriptorPoolInlineUniformBlockCreateInfo"
11824   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_FEATURES
11825     Возвращает "VkPhysicalDeviceShaderIntegerDotProductFeatures"
11826   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_DOT_PRODUCT_PROPERTIES
11827     Возвращает "VkPhysicalDeviceShaderIntegerDotProductProperties"
11828   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_PROPERTIES
11829     Возвращает "VkPhysicalDeviceTexelBufferAlignmentProperties"
11830   Ветка VK_STRUCTURE_TYPE_IMAGE_BLIT_2
11831     Возвращает "VkImageBlit2"
11832   Ветка VK_STRUCTURE_TYPE_BLIT_IMAGE_INFO_2
11833     Возвращает "VkBlitImageInfo2"
11834   Ветка VK_STRUCTURE_TYPE_IMAGE_RESOLVE_2
11835     Возвращает "VkImageResolve2"
11836   Ветка VK_STRUCTURE_TYPE_RESOLVE_IMAGE_INFO_2
11837     Возвращает "VkResolveImageInfo2"
11838   Ветка VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_INFO
11839     Возвращает "VkRenderingAttachmentInfo"
11840   Ветка VK_STRUCTURE_TYPE_RENDERING_INFO
11841     Возвращает "VkRenderingInfo"
11842   Ветка VK_STRUCTURE_TYPE_PIPELINE_RENDERING_CREATE_INFO
11843     Возвращает "VkPipelineRenderingCreateInfo"
11844   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_FEATURES
11845     Возвращает "VkPhysicalDeviceDynamicRenderingFeatures"
11846   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDERING_INFO
11847     Возвращает "VkCommandBufferInheritanceRenderingInfo"
11848   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_FEATURES
11849     Возвращает "VkPhysicalDeviceVulkan14Features"
11850   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VULKAN_1_4_PROPERTIES
11851     Возвращает "VkPhysicalDeviceVulkan14Properties"
11852   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_GLOBAL_PRIORITY_CREATE_INFO
11853     Возвращает "VkDeviceQueueGlobalPriorityCreateInfo"
11854   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GLOBAL_PRIORITY_QUERY_FEATURES
11855     Возвращает "VkPhysicalDeviceGlobalPriorityQueryFeatures"
11856   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_GLOBAL_PRIORITY_PROPERTIES
11857     Возвращает "VkQueueFamilyGlobalPriorityProperties"
11858   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INDEX_TYPE_UINT8_FEATURES
11859     Возвращает "VkPhysicalDeviceIndexTypeUint8Features"
11860   Ветка VK_STRUCTURE_TYPE_MEMORY_MAP_INFO
11861     Возвращает "VkMemoryMapInfo"
11862   Ветка VK_STRUCTURE_TYPE_MEMORY_UNMAP_INFO
11863     Возвращает "VkMemoryUnmapInfo"
11864   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_FEATURES
11865     Возвращает "VkPhysicalDeviceMaintenance5Features"
11866   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_5_PROPERTIES
11867     Возвращает "VkPhysicalDeviceMaintenance5Properties"
11868   Ветка VK_STRUCTURE_TYPE_IMAGE_SUBRESOURCE_2
11869     Возвращает "VkImageSubresource2"
11870   Ветка VK_STRUCTURE_TYPE_DEVICE_IMAGE_SUBRESOURCE_INFO
11871     Возвращает "VkDeviceImageSubresourceInfo"
11872   Ветка VK_STRUCTURE_TYPE_SUBRESOURCE_LAYOUT_2
11873     Возвращает "VkSubresourceLayout2"
11874   Ветка VK_STRUCTURE_TYPE_BUFFER_USAGE_FLAGS_2_CREATE_INFO
11875     Возвращает "VkBufferUsageFlags2CreateInfo"
11876   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_FEATURES
11877     Возвращает "VkPhysicalDeviceMaintenance6Features"
11878   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_6_PROPERTIES
11879     Возвращает "VkPhysicalDeviceMaintenance6Properties"
11880   Ветка VK_STRUCTURE_TYPE_BIND_MEMORY_STATUS
11881     Возвращает "VkBindMemoryStatus"
11882   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_FEATURES
11883     Возвращает "VkPhysicalDeviceHostImageCopyFeatures"
11884   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HOST_IMAGE_COPY_PROPERTIES
11885     Возвращает "VkPhysicalDeviceHostImageCopyProperties"
11886   Ветка VK_STRUCTURE_TYPE_MEMORY_TO_IMAGE_COPY
11887     Возвращает "VkMemoryToImageCopy"
11888   Ветка VK_STRUCTURE_TYPE_IMAGE_TO_MEMORY_COPY
11889     Возвращает "VkImageToMemoryCopy"
11890   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INFO
11891     Возвращает "VkCopyMemoryToImageInfo"
11892   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_TO_MEMORY_INFO
11893     Возвращает "VkCopyImageToMemoryInfo"
11894   Ветка VK_STRUCTURE_TYPE_COPY_IMAGE_TO_IMAGE_INFO
11895     Возвращает "VkCopyImageToImageInfo"
11896   Ветка VK_STRUCTURE_TYPE_HOST_IMAGE_LAYOUT_TRANSITION_INFO
11897     Возвращает "VkHostImageLayoutTransitionInfo"
11898   Ветка VK_STRUCTURE_TYPE_SUBRESOURCE_HOST_MEMCPY_SIZE
11899     Возвращает "VkSubresourceHostMemcpySize"
11900   Ветка VK_STRUCTURE_TYPE_HOST_IMAGE_COPY_DEVICE_PERFORMANCE_QUERY
11901     Возвращает "VkHostImageCopyDevicePerformanceQuery"
11902   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_ROTATE_FEATURES
11903     Возвращает "VkPhysicalDeviceShaderSubgroupRotateFeatures"
11904   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT_CONTROLS_2_FEATURES
11905     Возвращает "VkPhysicalDeviceShaderFloatControls2Features"
11906   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EXPECT_ASSUME_FEATURES
11907     Возвращает "VkPhysicalDeviceShaderExpectAssumeFeatures"
11908   Ветка VK_STRUCTURE_TYPE_PIPELINE_CREATE_FLAGS_2_CREATE_INFO
11909     Возвращает "VkPipelineCreateFlags2CreateInfo"
11910   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_DESCRIPTOR_PROPERTIES
11911     Возвращает "VkPhysicalDevicePushDescriptorProperties"
11912   Ветка VK_STRUCTURE_TYPE_BIND_DESCRIPTOR_SETS_INFO
11913     Возвращает "VkBindDescriptorSetsInfo"
11914   Ветка VK_STRUCTURE_TYPE_PUSH_CONSTANTS_INFO
11915     Возвращает "VkPushConstantsInfo"
11916   Ветка VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_INFO
11917     Возвращает "VkPushDescriptorSetInfo"
11918   Ветка VK_STRUCTURE_TYPE_PUSH_DESCRIPTOR_SET_WITH_TEMPLATE_INFO
11919     Возвращает "VkPushDescriptorSetWithTemplateInfo"
11920   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROTECTED_ACCESS_FEATURES
11921     Возвращает "VkPhysicalDevicePipelineProtectedAccessFeatures"
11922   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_FEATURES
11923     Возвращает "VkPhysicalDevicePipelineRobustnessFeatures"
11924   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_ROBUSTNESS_PROPERTIES
11925     Возвращает "VkPhysicalDevicePipelineRobustnessProperties"
11926   Ветка VK_STRUCTURE_TYPE_PIPELINE_ROBUSTNESS_CREATE_INFO
11927     Возвращает "VkPipelineRobustnessCreateInfo"
11928   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_FEATURES
11929     Возвращает "VkPhysicalDeviceLineRasterizationFeatures"
11930   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINE_RASTERIZATION_PROPERTIES
11931     Возвращает "VkPhysicalDeviceLineRasterizationProperties"
11932   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_LINE_STATE_CREATE_INFO
11933     Возвращает "VkPipelineRasterizationLineStateCreateInfo"
11934   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES
11935     Возвращает "VkPhysicalDeviceVertexAttributeDivisorProperties"
11936   Ветка VK_STRUCTURE_TYPE_PIPELINE_VERTEX_INPUT_DIVISOR_STATE_CREATE_INFO
11937     Возвращает "VkPipelineVertexInputDivisorStateCreateInfo"
11938   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_FEATURES
11939     Возвращает "VkPhysicalDeviceVertexAttributeDivisorFeatures"
11940   Ветка VK_STRUCTURE_TYPE_RENDERING_AREA_INFO
11941     Возвращает "VkRenderingAreaInfo"
11942   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_LOCAL_READ_FEATURES
11943     Возвращает "VkPhysicalDeviceDynamicRenderingLocalReadFeatures"
11944   Ветка VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_LOCATION_INFO
11945     Возвращает "VkRenderingAttachmentLocationInfo"
11946   Ветка VK_STRUCTURE_TYPE_RENDERING_INPUT_ATTACHMENT_INDEX_INFO
11947     Возвращает "VkRenderingInputAttachmentIndexInfo"
11948   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_CREATE_INFO_KHR
11949     Возвращает "VkSwapchainCreateInfoKHR"
11950   Ветка VK_STRUCTURE_TYPE_PRESENT_INFO_KHR
11951     Возвращает "VkPresentInfoKHR"
11952   Ветка VK_STRUCTURE_TYPE_IMAGE_SWAPCHAIN_CREATE_INFO_KHR
11953     Возвращает "VkImageSwapchainCreateInfoKHR"
11954   Ветка VK_STRUCTURE_TYPE_BIND_IMAGE_MEMORY_SWAPCHAIN_INFO_KHR
11955     Возвращает "VkBindImageMemorySwapchainInfoKHR"
11956   Ветка VK_STRUCTURE_TYPE_ACQUIRE_NEXT_IMAGE_INFO_KHR
11957     Возвращает "VkAcquireNextImageInfoKHR"
11958   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_CAPABILITIES_KHR
11959     Возвращает "VkDeviceGroupPresentCapabilitiesKHR"
11960   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_PRESENT_INFO_KHR
11961     Возвращает "VkDeviceGroupPresentInfoKHR"
11962   Ветка VK_STRUCTURE_TYPE_DEVICE_GROUP_SWAPCHAIN_CREATE_INFO_KHR
11963     Возвращает "VkDeviceGroupSwapchainCreateInfoKHR"
11964   Ветка VK_STRUCTURE_TYPE_DISPLAY_MODE_CREATE_INFO_KHR
11965     Возвращает "VkDisplayModeCreateInfoKHR"
11966   Ветка VK_STRUCTURE_TYPE_DISPLAY_SURFACE_CREATE_INFO_KHR
11967     Возвращает "VkDisplaySurfaceCreateInfoKHR"
11968   Ветка VK_STRUCTURE_TYPE_DISPLAY_PRESENT_INFO_KHR
11969     Возвращает "VkDisplayPresentInfoKHR"
11970   Ветка препроцессора — #ifdef VK_USE_PLATFORM_XLIB_KHR
11971     Ветка VK_STRUCTURE_TYPE_XLIB_SURFACE_CREATE_INFO_KHR
11972       Возвращает "VkXlibSurfaceCreateInfoKHR"
11974   Ветка препроцессора — #ifdef VK_USE_PLATFORM_XCB_KHR
11975     Ветка VK_STRUCTURE_TYPE_XCB_SURFACE_CREATE_INFO_KHR
11976       Возвращает "VkXcbSurfaceCreateInfoKHR"
11978   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WAYLAND_KHR
11979     Ветка VK_STRUCTURE_TYPE_WAYLAND_SURFACE_CREATE_INFO_KHR
11980       Возвращает "VkWaylandSurfaceCreateInfoKHR"
11982   Ветка препроцессора — #ifdef VK_USE_PLATFORM_ANDROID_KHR
11983     Ветка VK_STRUCTURE_TYPE_ANDROID_SURFACE_CREATE_INFO_KHR
11984       Возвращает "VkAndroidSurfaceCreateInfoKHR"
11986   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WIN32_KHR
11987     Ветка VK_STRUCTURE_TYPE_WIN32_SURFACE_CREATE_INFO_KHR
11988       Возвращает "VkWin32SurfaceCreateInfoKHR"
11990   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_QUERY_RESULT_STATUS_PROPERTIES_KHR
11991     Возвращает "VkQueueFamilyQueryResultStatusPropertiesKHR"
11992   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_VIDEO_PROPERTIES_KHR
11993     Возвращает "VkQueueFamilyVideoPropertiesKHR"
11994   Ветка VK_STRUCTURE_TYPE_VIDEO_PROFILE_INFO_KHR
11995     Возвращает "VkVideoProfileInfoKHR"
11996   Ветка VK_STRUCTURE_TYPE_VIDEO_PROFILE_LIST_INFO_KHR
11997     Возвращает "VkVideoProfileListInfoKHR"
11998   Ветка VK_STRUCTURE_TYPE_VIDEO_CAPABILITIES_KHR
11999     Возвращает "VkVideoCapabilitiesKHR"
12000   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_FORMAT_INFO_KHR
12001     Возвращает "VkPhysicalDeviceVideoFormatInfoKHR"
12002   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_PROPERTIES_KHR
12003     Возвращает "VkVideoFormatPropertiesKHR"
12004   Ветка VK_STRUCTURE_TYPE_VIDEO_PICTURE_RESOURCE_INFO_KHR
12005     Возвращает "VkVideoPictureResourceInfoKHR"
12006   Ветка VK_STRUCTURE_TYPE_VIDEO_REFERENCE_SLOT_INFO_KHR
12007     Возвращает "VkVideoReferenceSlotInfoKHR"
12008   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_MEMORY_REQUIREMENTS_KHR
12009     Возвращает "VkVideoSessionMemoryRequirementsKHR"
12010   Ветка VK_STRUCTURE_TYPE_BIND_VIDEO_SESSION_MEMORY_INFO_KHR
12011     Возвращает "VkBindVideoSessionMemoryInfoKHR"
12012   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_CREATE_INFO_KHR
12013     Возвращает "VkVideoSessionCreateInfoKHR"
12014   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_CREATE_INFO_KHR
12015     Возвращает "VkVideoSessionParametersCreateInfoKHR"
12016   Ветка VK_STRUCTURE_TYPE_VIDEO_SESSION_PARAMETERS_UPDATE_INFO_KHR
12017     Возвращает "VkVideoSessionParametersUpdateInfoKHR"
12018   Ветка VK_STRUCTURE_TYPE_VIDEO_BEGIN_CODING_INFO_KHR
12019     Возвращает "VkVideoBeginCodingInfoKHR"
12020   Ветка VK_STRUCTURE_TYPE_VIDEO_END_CODING_INFO_KHR
12021     Возвращает "VkVideoEndCodingInfoKHR"
12022   Ветка VK_STRUCTURE_TYPE_VIDEO_CODING_CONTROL_INFO_KHR
12023     Возвращает "VkVideoCodingControlInfoKHR"
12024   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_CAPABILITIES_KHR
12025     Возвращает "VkVideoDecodeCapabilitiesKHR"
12026   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_USAGE_INFO_KHR
12027     Возвращает "VkVideoDecodeUsageInfoKHR"
12028   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_INFO_KHR
12029     Возвращает "VkVideoDecodeInfoKHR"
12030   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_CAPABILITIES_KHR
12031     Возвращает "VkVideoEncodeH264CapabilitiesKHR"
12032   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUALITY_LEVEL_PROPERTIES_KHR
12033     Возвращает "VkVideoEncodeH264QualityLevelPropertiesKHR"
12034   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_CREATE_INFO_KHR
12035     Возвращает "VkVideoEncodeH264SessionCreateInfoKHR"
12036   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR
12037     Возвращает "VkVideoEncodeH264SessionParametersAddInfoKHR"
12038   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR
12039     Возвращает "VkVideoEncodeH264SessionParametersCreateInfoKHR"
12040   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_GET_INFO_KHR
12041     Возвращает "VkVideoEncodeH264SessionParametersGetInfoKHR"
12042   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_SESSION_PARAMETERS_FEEDBACK_INFO_KHR
12043     Возвращает "VkVideoEncodeH264SessionParametersFeedbackInfoKHR"
12044   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_NALU_SLICE_INFO_KHR
12045     Возвращает "VkVideoEncodeH264NaluSliceInfoKHR"
12046   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PICTURE_INFO_KHR
12047     Возвращает "VkVideoEncodeH264PictureInfoKHR"
12048   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_DPB_SLOT_INFO_KHR
12049     Возвращает "VkVideoEncodeH264DpbSlotInfoKHR"
12050   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_PROFILE_INFO_KHR
12051     Возвращает "VkVideoEncodeH264ProfileInfoKHR"
12052   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_INFO_KHR
12053     Возвращает "VkVideoEncodeH264RateControlInfoKHR"
12054   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_RATE_CONTROL_LAYER_INFO_KHR
12055     Возвращает "VkVideoEncodeH264RateControlLayerInfoKHR"
12056   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_GOP_REMAINING_FRAME_INFO_KHR
12057     Возвращает "VkVideoEncodeH264GopRemainingFrameInfoKHR"
12058   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_CAPABILITIES_KHR
12059     Возвращает "VkVideoEncodeH265CapabilitiesKHR"
12060   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_CREATE_INFO_KHR
12061     Возвращает "VkVideoEncodeH265SessionCreateInfoKHR"
12062   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUALITY_LEVEL_PROPERTIES_KHR
12063     Возвращает "VkVideoEncodeH265QualityLevelPropertiesKHR"
12064   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR
12065     Возвращает "VkVideoEncodeH265SessionParametersAddInfoKHR"
12066   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR
12067     Возвращает "VkVideoEncodeH265SessionParametersCreateInfoKHR"
12068   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_GET_INFO_KHR
12069     Возвращает "VkVideoEncodeH265SessionParametersGetInfoKHR"
12070   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_SESSION_PARAMETERS_FEEDBACK_INFO_KHR
12071     Возвращает "VkVideoEncodeH265SessionParametersFeedbackInfoKHR"
12072   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_NALU_SLICE_SEGMENT_INFO_KHR
12073     Возвращает "VkVideoEncodeH265NaluSliceSegmentInfoKHR"
12074   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PICTURE_INFO_KHR
12075     Возвращает "VkVideoEncodeH265PictureInfoKHR"
12076   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_DPB_SLOT_INFO_KHR
12077     Возвращает "VkVideoEncodeH265DpbSlotInfoKHR"
12078   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_PROFILE_INFO_KHR
12079     Возвращает "VkVideoEncodeH265ProfileInfoKHR"
12080   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_INFO_KHR
12081     Возвращает "VkVideoEncodeH265RateControlInfoKHR"
12082   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_RATE_CONTROL_LAYER_INFO_KHR
12083     Возвращает "VkVideoEncodeH265RateControlLayerInfoKHR"
12084   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_GOP_REMAINING_FRAME_INFO_KHR
12085     Возвращает "VkVideoEncodeH265GopRemainingFrameInfoKHR"
12086   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PROFILE_INFO_KHR
12087     Возвращает "VkVideoDecodeH264ProfileInfoKHR"
12088   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_CAPABILITIES_KHR
12089     Возвращает "VkVideoDecodeH264CapabilitiesKHR"
12090   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_ADD_INFO_KHR
12091     Возвращает "VkVideoDecodeH264SessionParametersAddInfoKHR"
12092   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_SESSION_PARAMETERS_CREATE_INFO_KHR
12093     Возвращает "VkVideoDecodeH264SessionParametersCreateInfoKHR"
12094   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_PICTURE_INFO_KHR
12095     Возвращает "VkVideoDecodeH264PictureInfoKHR"
12096   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_DPB_SLOT_INFO_KHR
12097     Возвращает "VkVideoDecodeH264DpbSlotInfoKHR"
12098   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WIN32_KHR
12099     Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_KHR
12100       Возвращает "VkImportMemoryWin32HandleInfoKHR"
12101     Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_KHR
12102       Возвращает "VkExportMemoryWin32HandleInfoKHR"
12103     Ветка VK_STRUCTURE_TYPE_MEMORY_WIN32_HANDLE_PROPERTIES_KHR
12104       Возвращает "VkMemoryWin32HandlePropertiesKHR"
12105     Ветка VK_STRUCTURE_TYPE_MEMORY_GET_WIN32_HANDLE_INFO_KHR
12106       Возвращает "VkMemoryGetWin32HandleInfoKHR"
12108   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_FD_INFO_KHR
12109     Возвращает "VkImportMemoryFdInfoKHR"
12110   Ветка VK_STRUCTURE_TYPE_MEMORY_FD_PROPERTIES_KHR
12111     Возвращает "VkMemoryFdPropertiesKHR"
12112   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_FD_INFO_KHR
12113     Возвращает "VkMemoryGetFdInfoKHR"
12114   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WIN32_KHR
12115     Ветка VK_STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_KHR
12116       Возвращает "VkWin32KeyedMutexAcquireReleaseInfoKHR"
12117     Ветка VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR
12118       Возвращает "VkImportSemaphoreWin32HandleInfoKHR"
12119     Ветка VK_STRUCTURE_TYPE_EXPORT_SEMAPHORE_WIN32_HANDLE_INFO_KHR
12120       Возвращает "VkExportSemaphoreWin32HandleInfoKHR"
12121     Ветка VK_STRUCTURE_TYPE_D3D12_FENCE_SUBMIT_INFO_KHR
12122       Возвращает "VkD3D12FenceSubmitInfoKHR"
12123     Ветка VK_STRUCTURE_TYPE_SEMAPHORE_GET_WIN32_HANDLE_INFO_KHR
12124       Возвращает "VkSemaphoreGetWin32HandleInfoKHR"
12126   Ветка VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_FD_INFO_KHR
12127     Возвращает "VkImportSemaphoreFdInfoKHR"
12128   Ветка VK_STRUCTURE_TYPE_SEMAPHORE_GET_FD_INFO_KHR
12129     Возвращает "VkSemaphoreGetFdInfoKHR"
12130   Ветка VK_STRUCTURE_TYPE_PRESENT_REGIONS_KHR
12131     Возвращает "VkPresentRegionsKHR"
12132   Ветка VK_STRUCTURE_TYPE_SHARED_PRESENT_SURFACE_CAPABILITIES_KHR
12133     Возвращает "VkSharedPresentSurfaceCapabilitiesKHR"
12134   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WIN32_KHR
12135     Ветка VK_STRUCTURE_TYPE_IMPORT_FENCE_WIN32_HANDLE_INFO_KHR
12136       Возвращает "VkImportFenceWin32HandleInfoKHR"
12137     Ветка VK_STRUCTURE_TYPE_EXPORT_FENCE_WIN32_HANDLE_INFO_KHR
12138       Возвращает "VkExportFenceWin32HandleInfoKHR"
12139     Ветка VK_STRUCTURE_TYPE_FENCE_GET_WIN32_HANDLE_INFO_KHR
12140       Возвращает "VkFenceGetWin32HandleInfoKHR"
12142   Ветка VK_STRUCTURE_TYPE_IMPORT_FENCE_FD_INFO_KHR
12143     Возвращает "VkImportFenceFdInfoKHR"
12144   Ветка VK_STRUCTURE_TYPE_FENCE_GET_FD_INFO_KHR
12145     Возвращает "VkFenceGetFdInfoKHR"
12146   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_FEATURES_KHR
12147     Возвращает "VkPhysicalDevicePerformanceQueryFeaturesKHR"
12148   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_QUERY_PROPERTIES_KHR
12149     Возвращает "VkPhysicalDevicePerformanceQueryPropertiesKHR"
12150   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_KHR
12151     Возвращает "VkPerformanceCounterKHR"
12152   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_KHR
12153     Возвращает "VkPerformanceCounterDescriptionKHR"
12154   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_CREATE_INFO_KHR
12155     Возвращает "VkQueryPoolPerformanceCreateInfoKHR"
12156   Ветка VK_STRUCTURE_TYPE_ACQUIRE_PROFILING_LOCK_INFO_KHR
12157     Возвращает "VkAcquireProfilingLockInfoKHR"
12158   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_QUERY_SUBMIT_INFO_KHR
12159     Возвращает "VkPerformanceQuerySubmitInfoKHR"
12160   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SURFACE_INFO_2_KHR
12161     Возвращает "VkPhysicalDeviceSurfaceInfo2KHR"
12162   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_KHR
12163     Возвращает "VkSurfaceCapabilities2KHR"
12164   Ветка VK_STRUCTURE_TYPE_SURFACE_FORMAT_2_KHR
12165     Возвращает "VkSurfaceFormat2KHR"
12166   Ветка VK_STRUCTURE_TYPE_DISPLAY_PROPERTIES_2_KHR
12167     Возвращает "VkDisplayProperties2KHR"
12168   Ветка VK_STRUCTURE_TYPE_DISPLAY_PLANE_PROPERTIES_2_KHR
12169     Возвращает "VkDisplayPlaneProperties2KHR"
12170   Ветка VK_STRUCTURE_TYPE_DISPLAY_MODE_PROPERTIES_2_KHR
12171     Возвращает "VkDisplayModeProperties2KHR"
12172   Ветка VK_STRUCTURE_TYPE_DISPLAY_PLANE_INFO_2_KHR
12173     Возвращает "VkDisplayPlaneInfo2KHR"
12174   Ветка VK_STRUCTURE_TYPE_DISPLAY_PLANE_CAPABILITIES_2_KHR
12175     Возвращает "VkDisplayPlaneCapabilities2KHR"
12176   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_BFLOAT16_FEATURES_KHR
12177     Возвращает "VkPhysicalDeviceShaderBfloat16FeaturesKHR"
12178   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
12179     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_FEATURES_KHR
12180       Возвращает "VkPhysicalDevicePortabilitySubsetFeaturesKHR"
12181     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PORTABILITY_SUBSET_PROPERTIES_KHR
12182       Возвращает "VkPhysicalDevicePortabilitySubsetPropertiesKHR"
12184   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CLOCK_FEATURES_KHR
12185     Возвращает "VkPhysicalDeviceShaderClockFeaturesKHR"
12186   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PROFILE_INFO_KHR
12187     Возвращает "VkVideoDecodeH265ProfileInfoKHR"
12188   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_CAPABILITIES_KHR
12189     Возвращает "VkVideoDecodeH265CapabilitiesKHR"
12190   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_ADD_INFO_KHR
12191     Возвращает "VkVideoDecodeH265SessionParametersAddInfoKHR"
12192   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_SESSION_PARAMETERS_CREATE_INFO_KHR
12193     Возвращает "VkVideoDecodeH265SessionParametersCreateInfoKHR"
12194   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_PICTURE_INFO_KHR
12195     Возвращает "VkVideoDecodeH265PictureInfoKHR"
12196   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_DPB_SLOT_INFO_KHR
12197     Возвращает "VkVideoDecodeH265DpbSlotInfoKHR"
12198   Ветка VK_STRUCTURE_TYPE_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR
12199     Возвращает "VkFragmentShadingRateAttachmentInfoKHR"
12200   Ветка VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_STATE_CREATE_INFO_KHR
12201     Возвращает "VkPipelineFragmentShadingRateStateCreateInfoKHR"
12202   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_FEATURES_KHR
12203     Возвращает "VkPhysicalDeviceFragmentShadingRateFeaturesKHR"
12204   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_PROPERTIES_KHR
12205     Возвращает "VkPhysicalDeviceFragmentShadingRatePropertiesKHR"
12206   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_KHR
12207     Возвращает "VkPhysicalDeviceFragmentShadingRateKHR"
12208   Ветка VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_SHADING_RATE_ATTACHMENT_INFO_KHR
12209     Возвращает "VkRenderingFragmentShadingRateAttachmentInfoKHR"
12210   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_QUAD_CONTROL_FEATURES_KHR
12211     Возвращает "VkPhysicalDeviceShaderQuadControlFeaturesKHR"
12212   Ветка VK_STRUCTURE_TYPE_SURFACE_PROTECTED_CAPABILITIES_KHR
12213     Возвращает "VkSurfaceProtectedCapabilitiesKHR"
12214   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_FEATURES_KHR
12215     Возвращает "VkPhysicalDevicePresentWaitFeaturesKHR"
12216   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_EXECUTABLE_PROPERTIES_FEATURES_KHR
12217     Возвращает "VkPhysicalDevicePipelineExecutablePropertiesFeaturesKHR"
12218   Ветка VK_STRUCTURE_TYPE_PIPELINE_INFO_KHR
12219     Возвращает "VkPipelineInfoKHR"
12220   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_PROPERTIES_KHR
12221     Возвращает "VkPipelineExecutablePropertiesKHR"
12222   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INFO_KHR
12223     Возвращает "VkPipelineExecutableInfoKHR"
12224   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_STATISTIC_KHR
12225     Возвращает "VkPipelineExecutableStatisticKHR"
12226   Ветка VK_STRUCTURE_TYPE_PIPELINE_EXECUTABLE_INTERNAL_REPRESENTATION_KHR
12227     Возвращает "VkPipelineExecutableInternalRepresentationKHR"
12228   Ветка VK_STRUCTURE_TYPE_PIPELINE_LIBRARY_CREATE_INFO_KHR
12229     Возвращает "VkPipelineLibraryCreateInfoKHR"
12230   Ветка VK_STRUCTURE_TYPE_PRESENT_ID_KHR
12231     Возвращает "VkPresentIdKHR"
12232   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_FEATURES_KHR
12233     Возвращает "VkPhysicalDevicePresentIdFeaturesKHR"
12234   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_INFO_KHR
12235     Возвращает "VkVideoEncodeInfoKHR"
12236   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_CAPABILITIES_KHR
12237     Возвращает "VkVideoEncodeCapabilitiesKHR"
12238   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_VIDEO_ENCODE_FEEDBACK_CREATE_INFO_KHR
12239     Возвращает "VkQueryPoolVideoEncodeFeedbackCreateInfoKHR"
12240   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_USAGE_INFO_KHR
12241     Возвращает "VkVideoEncodeUsageInfoKHR"
12242   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_LAYER_INFO_KHR
12243     Возвращает "VkVideoEncodeRateControlLayerInfoKHR"
12244   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_RATE_CONTROL_INFO_KHR
12245     Возвращает "VkVideoEncodeRateControlInfoKHR"
12246   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR
12247     Возвращает "VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR"
12248   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_PROPERTIES_KHR
12249     Возвращает "VkVideoEncodeQualityLevelPropertiesKHR"
12250   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUALITY_LEVEL_INFO_KHR
12251     Возвращает "VkVideoEncodeQualityLevelInfoKHR"
12252   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_GET_INFO_KHR
12253     Возвращает "VkVideoEncodeSessionParametersGetInfoKHR"
12254   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_PARAMETERS_FEEDBACK_INFO_KHR
12255     Возвращает "VkVideoEncodeSessionParametersFeedbackInfoKHR"
12256   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_FEATURES_KHR
12257     Возвращает "VkPhysicalDeviceFragmentShaderBarycentricFeaturesKHR"
12258   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_BARYCENTRIC_PROPERTIES_KHR
12259     Возвращает "VkPhysicalDeviceFragmentShaderBarycentricPropertiesKHR"
12260   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_UNIFORM_CONTROL_FLOW_FEATURES_KHR
12261     Возвращает "VkPhysicalDeviceShaderSubgroupUniformControlFlowFeaturesKHR"
12262   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_WORKGROUP_MEMORY_EXPLICIT_LAYOUT_FEATURES_KHR
12263     Возвращает "VkPhysicalDeviceWorkgroupMemoryExplicitLayoutFeaturesKHR"
12264   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MAINTENANCE_1_FEATURES_KHR
12265     Возвращает "VkPhysicalDeviceRayTracingMaintenance1FeaturesKHR"
12266   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNTYPED_POINTERS_FEATURES_KHR
12267     Возвращает "VkPhysicalDeviceShaderUntypedPointersFeaturesKHR"
12268   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MAXIMAL_RECONVERGENCE_FEATURES_KHR
12269     Возвращает "VkPhysicalDeviceShaderMaximalReconvergenceFeaturesKHR"
12270   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_ID_2_KHR
12271     Возвращает "VkSurfaceCapabilitiesPresentId2KHR"
12272   Ветка VK_STRUCTURE_TYPE_PRESENT_ID_2_KHR
12273     Возвращает "VkPresentId2KHR"
12274   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_ID_2_FEATURES_KHR
12275     Возвращает "VkPhysicalDevicePresentId2FeaturesKHR"
12276   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_WAIT_2_KHR
12277     Возвращает "VkSurfaceCapabilitiesPresentWait2KHR"
12278   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_WAIT_2_FEATURES_KHR
12279     Возвращает "VkPhysicalDevicePresentWait2FeaturesKHR"
12280   Ветка VK_STRUCTURE_TYPE_PRESENT_WAIT_2_INFO_KHR
12281     Возвращает "VkPresentWait2InfoKHR"
12282   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_POSITION_FETCH_FEATURES_KHR
12283     Возвращает "VkPhysicalDeviceRayTracingPositionFetchFeaturesKHR"
12284   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_FEATURES_KHR
12285     Возвращает "VkPhysicalDevicePipelineBinaryFeaturesKHR"
12286   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_BINARY_PROPERTIES_KHR
12287     Возвращает "VkPhysicalDevicePipelineBinaryPropertiesKHR"
12288   Ветка VK_STRUCTURE_TYPE_DEVICE_PIPELINE_BINARY_INTERNAL_CACHE_CONTROL_KHR
12289     Возвращает "VkDevicePipelineBinaryInternalCacheControlKHR"
12290   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_KEY_KHR
12291     Возвращает "VkPipelineBinaryKeyKHR"
12292   Ветка VK_STRUCTURE_TYPE_PIPELINE_CREATE_INFO_KHR
12293     Возвращает "VkPipelineCreateInfoKHR"
12294   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_CREATE_INFO_KHR
12295     Возвращает "VkPipelineBinaryCreateInfoKHR"
12296   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_INFO_KHR
12297     Возвращает "VkPipelineBinaryInfoKHR"
12298   Ветка VK_STRUCTURE_TYPE_RELEASE_CAPTURED_PIPELINE_DATA_INFO_KHR
12299     Возвращает "VkReleaseCapturedPipelineDataInfoKHR"
12300   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_DATA_INFO_KHR
12301     Возвращает "VkPipelineBinaryDataInfoKHR"
12302   Ветка VK_STRUCTURE_TYPE_PIPELINE_BINARY_HANDLES_INFO_KHR
12303     Возвращает "VkPipelineBinaryHandlesInfoKHR"
12304   Ветка VK_STRUCTURE_TYPE_SURFACE_PRESENT_MODE_KHR
12305     Возвращает "VkSurfacePresentModeKHR"
12306   Ветка VK_STRUCTURE_TYPE_SURFACE_PRESENT_SCALING_CAPABILITIES_KHR
12307     Возвращает "VkSurfacePresentScalingCapabilitiesKHR"
12308   Ветка VK_STRUCTURE_TYPE_SURFACE_PRESENT_MODE_COMPATIBILITY_KHR
12309     Возвращает "VkSurfacePresentModeCompatibilityKHR"
12310   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SWAPCHAIN_MAINTENANCE_1_FEATURES_KHR
12311     Возвращает "VkPhysicalDeviceSwapchainMaintenance1FeaturesKHR"
12312   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_FENCE_INFO_KHR
12313     Возвращает "VkSwapchainPresentFenceInfoKHR"
12314   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODES_CREATE_INFO_KHR
12315     Возвращает "VkSwapchainPresentModesCreateInfoKHR"
12316   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_MODE_INFO_KHR
12317     Возвращает "VkSwapchainPresentModeInfoKHR"
12318   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_SCALING_CREATE_INFO_KHR
12319     Возвращает "VkSwapchainPresentScalingCreateInfoKHR"
12320   Ветка VK_STRUCTURE_TYPE_RELEASE_SWAPCHAIN_IMAGES_INFO_KHR
12321     Возвращает "VkReleaseSwapchainImagesInfoKHR"
12322   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INTERNALLY_SYNCHRONIZED_QUEUES_FEATURES_KHR
12323     Возвращает "VkPhysicalDeviceInternallySynchronizedQueuesFeaturesKHR"
12324   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_KHR
12325     Возвращает "VkCooperativeMatrixPropertiesKHR"
12326   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_KHR
12327     Возвращает "VkPhysicalDeviceCooperativeMatrixFeaturesKHR"
12328   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_KHR
12329     Возвращает "VkPhysicalDeviceCooperativeMatrixPropertiesKHR"
12330   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_FEATURES_KHR
12331     Возвращает "VkPhysicalDeviceComputeShaderDerivativesFeaturesKHR"
12332   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_SHADER_DERIVATIVES_PROPERTIES_KHR
12333     Возвращает "VkPhysicalDeviceComputeShaderDerivativesPropertiesKHR"
12334   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PROFILE_INFO_KHR
12335     Возвращает "VkVideoDecodeAV1ProfileInfoKHR"
12336   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_CAPABILITIES_KHR
12337     Возвращает "VkVideoDecodeAV1CapabilitiesKHR"
12338   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR
12339     Возвращает "VkVideoDecodeAV1SessionParametersCreateInfoKHR"
12340   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_PICTURE_INFO_KHR
12341     Возвращает "VkVideoDecodeAV1PictureInfoKHR"
12342   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_DPB_SLOT_INFO_KHR
12343     Возвращает "VkVideoDecodeAV1DpbSlotInfoKHR"
12344   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_AV1_FEATURES_KHR
12345     Возвращает "VkPhysicalDeviceVideoEncodeAV1FeaturesKHR"
12346   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_CAPABILITIES_KHR
12347     Возвращает "VkVideoEncodeAV1CapabilitiesKHR"
12348   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUALITY_LEVEL_PROPERTIES_KHR
12349     Возвращает "VkVideoEncodeAV1QualityLevelPropertiesKHR"
12350   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_CREATE_INFO_KHR
12351     Возвращает "VkVideoEncodeAV1SessionCreateInfoKHR"
12352   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_SESSION_PARAMETERS_CREATE_INFO_KHR
12353     Возвращает "VkVideoEncodeAV1SessionParametersCreateInfoKHR"
12354   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PICTURE_INFO_KHR
12355     Возвращает "VkVideoEncodeAV1PictureInfoKHR"
12356   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_DPB_SLOT_INFO_KHR
12357     Возвращает "VkVideoEncodeAV1DpbSlotInfoKHR"
12358   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_PROFILE_INFO_KHR
12359     Возвращает "VkVideoEncodeAV1ProfileInfoKHR"
12360   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_GOP_REMAINING_FRAME_INFO_KHR
12361     Возвращает "VkVideoEncodeAV1GopRemainingFrameInfoKHR"
12362   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_INFO_KHR
12363     Возвращает "VkVideoEncodeAV1RateControlInfoKHR"
12364   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_RATE_CONTROL_LAYER_INFO_KHR
12365     Возвращает "VkVideoEncodeAV1RateControlLayerInfoKHR"
12366   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_DECODE_VP9_FEATURES_KHR
12367     Возвращает "VkPhysicalDeviceVideoDecodeVP9FeaturesKHR"
12368   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PROFILE_INFO_KHR
12369     Возвращает "VkVideoDecodeVP9ProfileInfoKHR"
12370   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_CAPABILITIES_KHR
12371     Возвращает "VkVideoDecodeVP9CapabilitiesKHR"
12372   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_VP9_PICTURE_INFO_KHR
12373     Возвращает "VkVideoDecodeVP9PictureInfoKHR"
12374   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_1_FEATURES_KHR
12375     Возвращает "VkPhysicalDeviceVideoMaintenance1FeaturesKHR"
12376   Ветка VK_STRUCTURE_TYPE_VIDEO_INLINE_QUERY_INFO_KHR
12377     Возвращает "VkVideoInlineQueryInfoKHR"
12378   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_UNIFIED_IMAGE_LAYOUTS_FEATURES_KHR
12379     Возвращает "VkPhysicalDeviceUnifiedImageLayoutsFeaturesKHR"
12380   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_FEEDBACK_LOOP_INFO_EXT
12381     Возвращает "VkAttachmentFeedbackLoopInfoEXT"
12382   Ветка VK_STRUCTURE_TYPE_CALIBRATED_TIMESTAMP_INFO_KHR
12383     Возвращает "VkCalibratedTimestampInfoKHR"
12384   Ветка VK_STRUCTURE_TYPE_SET_DESCRIPTOR_BUFFER_OFFSETS_INFO_EXT
12385     Возвращает "VkSetDescriptorBufferOffsetsInfoEXT"
12386   Ветка VK_STRUCTURE_TYPE_BIND_DESCRIPTOR_BUFFER_EMBEDDED_SAMPLERS_INFO_EXT
12387     Возвращает "VkBindDescriptorBufferEmbeddedSamplersInfoEXT"
12388   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_INDIRECT_INFO_KHR
12389     Возвращает "VkCopyMemoryIndirectInfoKHR"
12390   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_IMAGE_INDIRECT_INFO_KHR
12391     Возвращает "VkCopyMemoryToImageIndirectInfoKHR"
12392   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_KHR
12393     Возвращает "VkPhysicalDeviceCopyMemoryIndirectFeaturesKHR"
12394   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_PROPERTIES_KHR
12395     Возвращает "VkPhysicalDeviceCopyMemoryIndirectPropertiesKHR"
12396   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_CAPABILITIES_KHR
12397     Возвращает "VkVideoEncodeIntraRefreshCapabilitiesKHR"
12398   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_INTRA_REFRESH_CREATE_INFO_KHR
12399     Возвращает "VkVideoEncodeSessionIntraRefreshCreateInfoKHR"
12400   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_INTRA_REFRESH_INFO_KHR
12401     Возвращает "VkVideoEncodeIntraRefreshInfoKHR"
12402   Ветка VK_STRUCTURE_TYPE_VIDEO_REFERENCE_INTRA_REFRESH_INFO_KHR
12403     Возвращает "VkVideoReferenceIntraRefreshInfoKHR"
12404   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_INTRA_REFRESH_FEATURES_KHR
12405     Возвращает "VkPhysicalDeviceVideoEncodeIntraRefreshFeaturesKHR"
12406   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_CAPABILITIES_KHR
12407     Возвращает "VkVideoEncodeQuantizationMapCapabilitiesKHR"
12408   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_QUANTIZATION_MAP_PROPERTIES_KHR
12409     Возвращает "VkVideoFormatQuantizationMapPropertiesKHR"
12410   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_INFO_KHR
12411     Возвращает "VkVideoEncodeQuantizationMapInfoKHR"
12412   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_QUANTIZATION_MAP_SESSION_PARAMETERS_CREATE_INFO_KHR
12413     Возвращает "VkVideoEncodeQuantizationMapSessionParametersCreateInfoKHR"
12414   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_QUANTIZATION_MAP_FEATURES_KHR
12415     Возвращает "VkPhysicalDeviceVideoEncodeQuantizationMapFeaturesKHR"
12416   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H264_QUANTIZATION_MAP_CAPABILITIES_KHR
12417     Возвращает "VkVideoEncodeH264QuantizationMapCapabilitiesKHR"
12418   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_H265_QUANTIZATION_MAP_CAPABILITIES_KHR
12419     Возвращает "VkVideoEncodeH265QuantizationMapCapabilitiesKHR"
12420   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_H265_QUANTIZATION_MAP_PROPERTIES_KHR
12421     Возвращает "VkVideoFormatH265QuantizationMapPropertiesKHR"
12422   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_AV1_QUANTIZATION_MAP_CAPABILITIES_KHR
12423     Возвращает "VkVideoEncodeAV1QuantizationMapCapabilitiesKHR"
12424   Ветка VK_STRUCTURE_TYPE_VIDEO_FORMAT_AV1_QUANTIZATION_MAP_PROPERTIES_KHR
12425     Возвращает "VkVideoFormatAV1QuantizationMapPropertiesKHR"
12426   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_RELAXED_EXTENDED_INSTRUCTION_FEATURES_KHR
12427     Возвращает "VkPhysicalDeviceShaderRelaxedExtendedInstructionFeaturesKHR"
12428   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_FEATURES_KHR
12429     Возвращает "VkPhysicalDeviceMaintenance7FeaturesKHR"
12430   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_7_PROPERTIES_KHR
12431     Возвращает "VkPhysicalDeviceMaintenance7PropertiesKHR"
12432   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_KHR
12433     Возвращает "VkPhysicalDeviceLayeredApiPropertiesKHR"
12434   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_PROPERTIES_LIST_KHR
12435     Возвращает "VkPhysicalDeviceLayeredApiPropertiesListKHR"
12436   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_API_VULKAN_PROPERTIES_KHR
12437     Возвращает "VkPhysicalDeviceLayeredApiVulkanPropertiesKHR"
12438   Ветка VK_STRUCTURE_TYPE_MEMORY_BARRIER_ACCESS_FLAGS_3_KHR
12439     Возвращает "VkMemoryBarrierAccessFlags3KHR"
12440   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_8_FEATURES_KHR
12441     Возвращает "VkPhysicalDeviceMaintenance8FeaturesKHR"
12442   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FMA_FEATURES_KHR
12443     Возвращает "VkPhysicalDeviceShaderFmaFeaturesKHR"
12444   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_FEATURES_KHR
12445     Возвращает "VkPhysicalDeviceMaintenance9FeaturesKHR"
12446   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_9_PROPERTIES_KHR
12447     Возвращает "VkPhysicalDeviceMaintenance9PropertiesKHR"
12448   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_OWNERSHIP_TRANSFER_PROPERTIES_KHR
12449     Возвращает "VkQueueFamilyOwnershipTransferPropertiesKHR"
12450   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_MAINTENANCE_2_FEATURES_KHR
12451     Возвращает "VkPhysicalDeviceVideoMaintenance2FeaturesKHR"
12452   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H264_INLINE_SESSION_PARAMETERS_INFO_KHR
12453     Возвращает "VkVideoDecodeH264InlineSessionParametersInfoKHR"
12454   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_H265_INLINE_SESSION_PARAMETERS_INFO_KHR
12455     Возвращает "VkVideoDecodeH265InlineSessionParametersInfoKHR"
12456   Ветка VK_STRUCTURE_TYPE_VIDEO_DECODE_AV1_INLINE_SESSION_PARAMETERS_INFO_KHR
12457     Возвращает "VkVideoDecodeAV1InlineSessionParametersInfoKHR"
12458   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_ZERO_ONE_FEATURES_KHR
12459     Возвращает "VkPhysicalDeviceDepthClampZeroOneFeaturesKHR"
12460   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_FEATURES_KHR
12461     Возвращает "VkPhysicalDeviceRobustness2FeaturesKHR"
12462   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ROBUSTNESS_2_PROPERTIES_KHR
12463     Возвращает "VkPhysicalDeviceRobustness2PropertiesKHR"
12464   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_MODE_FIFO_LATEST_READY_FEATURES_KHR
12465     Возвращает "VkPhysicalDevicePresentModeFifoLatestReadyFeaturesKHR"
12466   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_FEATURES_KHR
12467     Возвращает "VkPhysicalDeviceMaintenance10FeaturesKHR"
12468   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAINTENANCE_10_PROPERTIES_KHR
12469     Возвращает "VkPhysicalDeviceMaintenance10PropertiesKHR"
12470   Ветка VK_STRUCTURE_TYPE_RENDERING_END_INFO_KHR
12471     Возвращает "VkRenderingEndInfoKHR"
12472   Ветка VK_STRUCTURE_TYPE_RENDERING_ATTACHMENT_FLAGS_INFO_KHR
12473     Возвращает "VkRenderingAttachmentFlagsInfoKHR"
12474   Ветка VK_STRUCTURE_TYPE_RESOLVE_IMAGE_MODE_INFO_KHR
12475     Возвращает "VkResolveImageModeInfoKHR"
12476   Ветка VK_STRUCTURE_TYPE_DEBUG_REPORT_CALLBACK_CREATE_INFO_EXT
12477     Возвращает "VkDebugReportCallbackCreateInfoEXT"
12478   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_RASTERIZATION_ORDER_AMD
12479     Возвращает "VkPipelineRasterizationStateRasterizationOrderAMD"
12480   Ветка VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_NAME_INFO_EXT
12481     Возвращает "VkDebugMarkerObjectNameInfoEXT"
12482   Ветка VK_STRUCTURE_TYPE_DEBUG_MARKER_OBJECT_TAG_INFO_EXT
12483     Возвращает "VkDebugMarkerObjectTagInfoEXT"
12484   Ветка VK_STRUCTURE_TYPE_DEBUG_MARKER_MARKER_INFO_EXT
12485     Возвращает "VkDebugMarkerMarkerInfoEXT"
12486   Ветка VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_IMAGE_CREATE_INFO_NV
12487     Возвращает "VkDedicatedAllocationImageCreateInfoNV"
12488   Ветка VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_BUFFER_CREATE_INFO_NV
12489     Возвращает "VkDedicatedAllocationBufferCreateInfoNV"
12490   Ветка VK_STRUCTURE_TYPE_DEDICATED_ALLOCATION_MEMORY_ALLOCATE_INFO_NV
12491     Возвращает "VkDedicatedAllocationMemoryAllocateInfoNV"
12492   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_FEATURES_EXT
12493     Возвращает "VkPhysicalDeviceTransformFeedbackFeaturesEXT"
12494   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TRANSFORM_FEEDBACK_PROPERTIES_EXT
12495     Возвращает "VkPhysicalDeviceTransformFeedbackPropertiesEXT"
12496   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_STATE_STREAM_CREATE_INFO_EXT
12497     Возвращает "VkPipelineRasterizationStateStreamCreateInfoEXT"
12498   Ветка VK_STRUCTURE_TYPE_CU_MODULE_CREATE_INFO_NVX
12499     Возвращает "VkCuModuleCreateInfoNVX"
12500   Ветка VK_STRUCTURE_TYPE_CU_MODULE_TEXTURING_MODE_CREATE_INFO_NVX
12501     Возвращает "VkCuModuleTexturingModeCreateInfoNVX"
12502   Ветка VK_STRUCTURE_TYPE_CU_FUNCTION_CREATE_INFO_NVX
12503     Возвращает "VkCuFunctionCreateInfoNVX"
12504   Ветка VK_STRUCTURE_TYPE_CU_LAUNCH_INFO_NVX
12505     Возвращает "VkCuLaunchInfoNVX"
12506   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_HANDLE_INFO_NVX
12507     Возвращает "VkImageViewHandleInfoNVX"
12508   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_ADDRESS_PROPERTIES_NVX
12509     Возвращает "VkImageViewAddressPropertiesNVX"
12510   Ветка VK_STRUCTURE_TYPE_TEXTURE_LOD_GATHER_FORMAT_PROPERTIES_AMD
12511     Возвращает "VkTextureLODGatherFormatPropertiesAMD"
12512   Ветка препроцессора — #ifdef VK_USE_PLATFORM_GGP
12513     Ветка VK_STRUCTURE_TYPE_STREAM_DESCRIPTOR_SURFACE_CREATE_INFO_GGP
12514       Возвращает "VkStreamDescriptorSurfaceCreateInfoGGP"
12516   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CORNER_SAMPLED_IMAGE_FEATURES_NV
12517     Возвращает "VkPhysicalDeviceCornerSampledImageFeaturesNV"
12518   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_IMAGE_CREATE_INFO_NV
12519     Возвращает "VkExternalMemoryImageCreateInfoNV"
12520   Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_ALLOCATE_INFO_NV
12521     Возвращает "VkExportMemoryAllocateInfoNV"
12522   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WIN32_KHR
12523     Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_WIN32_HANDLE_INFO_NV
12524       Возвращает "VkImportMemoryWin32HandleInfoNV"
12525     Ветка VK_STRUCTURE_TYPE_EXPORT_MEMORY_WIN32_HANDLE_INFO_NV
12526       Возвращает "VkExportMemoryWin32HandleInfoNV"
12527     Ветка VK_STRUCTURE_TYPE_WIN32_KEYED_MUTEX_ACQUIRE_RELEASE_INFO_NV
12528       Возвращает "VkWin32KeyedMutexAcquireReleaseInfoNV"
12530   Ветка VK_STRUCTURE_TYPE_VALIDATION_FLAGS_EXT
12531     Возвращает "VkValidationFlagsEXT"
12532   Ветка препроцессора — #ifdef VK_USE_PLATFORM_VI_NN
12533     Ветка VK_STRUCTURE_TYPE_VI_SURFACE_CREATE_INFO_NN
12534       Возвращает "VkViSurfaceCreateInfoNN"
12536   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_ASTC_DECODE_MODE_EXT
12537     Возвращает "VkImageViewASTCDecodeModeEXT"
12538   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ASTC_DECODE_FEATURES_EXT
12539     Возвращает "VkPhysicalDeviceASTCDecodeFeaturesEXT"
12540   Ветка VK_STRUCTURE_TYPE_CONDITIONAL_RENDERING_BEGIN_INFO_EXT
12541     Возвращает "VkConditionalRenderingBeginInfoEXT"
12542   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONDITIONAL_RENDERING_FEATURES_EXT
12543     Возвращает "VkPhysicalDeviceConditionalRenderingFeaturesEXT"
12544   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_CONDITIONAL_RENDERING_INFO_EXT
12545     Возвращает "VkCommandBufferInheritanceConditionalRenderingInfoEXT"
12546   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_W_SCALING_STATE_CREATE_INFO_NV
12547     Возвращает "VkPipelineViewportWScalingStateCreateInfoNV"
12548   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_2_EXT
12549     Возвращает "VkSurfaceCapabilities2EXT"
12550   Ветка VK_STRUCTURE_TYPE_DISPLAY_POWER_INFO_EXT
12551     Возвращает "VkDisplayPowerInfoEXT"
12552   Ветка VK_STRUCTURE_TYPE_DEVICE_EVENT_INFO_EXT
12553     Возвращает "VkDeviceEventInfoEXT"
12554   Ветка VK_STRUCTURE_TYPE_DISPLAY_EVENT_INFO_EXT
12555     Возвращает "VkDisplayEventInfoEXT"
12556   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_COUNTER_CREATE_INFO_EXT
12557     Возвращает "VkSwapchainCounterCreateInfoEXT"
12558   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMES_INFO_GOOGLE
12559     Возвращает "VkPresentTimesInfoGOOGLE"
12560   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_ATTRIBUTES_PROPERTIES_NVX
12561     Возвращает "VkPhysicalDeviceMultiviewPerViewAttributesPropertiesNVX"
12562   Ветка VK_STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_ATTRIBUTES_INFO_NVX
12563     Возвращает "VkMultiviewPerViewAttributesInfoNVX"
12564   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_SWIZZLE_STATE_CREATE_INFO_NV
12565     Возвращает "VkPipelineViewportSwizzleStateCreateInfoNV"
12566   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISCARD_RECTANGLE_PROPERTIES_EXT
12567     Возвращает "VkPhysicalDeviceDiscardRectanglePropertiesEXT"
12568   Ветка VK_STRUCTURE_TYPE_PIPELINE_DISCARD_RECTANGLE_STATE_CREATE_INFO_EXT
12569     Возвращает "VkPipelineDiscardRectangleStateCreateInfoEXT"
12570   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CONSERVATIVE_RASTERIZATION_PROPERTIES_EXT
12571     Возвращает "VkPhysicalDeviceConservativeRasterizationPropertiesEXT"
12572   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_CONSERVATIVE_STATE_CREATE_INFO_EXT
12573     Возвращает "VkPipelineRasterizationConservativeStateCreateInfoEXT"
12574   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_ENABLE_FEATURES_EXT
12575     Возвращает "VkPhysicalDeviceDepthClipEnableFeaturesEXT"
12576   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_DEPTH_CLIP_STATE_CREATE_INFO_EXT
12577     Возвращает "VkPipelineRasterizationDepthClipStateCreateInfoEXT"
12578   Ветка VK_STRUCTURE_TYPE_HDR_METADATA_EXT
12579     Возвращает "VkHdrMetadataEXT"
12580   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RELAXED_LINE_RASTERIZATION_FEATURES_IMG
12581     Возвращает "VkPhysicalDeviceRelaxedLineRasterizationFeaturesIMG"
12582   Ветка препроцессора — #ifdef VK_USE_PLATFORM_IOS_MVK
12583     Ветка VK_STRUCTURE_TYPE_IOS_SURFACE_CREATE_INFO_MVK
12584       Возвращает "VkIOSSurfaceCreateInfoMVK"
12586   Ветка препроцессора — #ifdef VK_USE_PLATFORM_MACOS_MVK
12587     Ветка VK_STRUCTURE_TYPE_MACOS_SURFACE_CREATE_INFO_MVK
12588       Возвращает "VkMacOSSurfaceCreateInfoMVK"
12590   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_LABEL_EXT
12591     Возвращает "VkDebugUtilsLabelEXT"
12592   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_NAME_INFO_EXT
12593     Возвращает "VkDebugUtilsObjectNameInfoEXT"
12594   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CALLBACK_DATA_EXT
12595     Возвращает "VkDebugUtilsMessengerCallbackDataEXT"
12596   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_MESSENGER_CREATE_INFO_EXT
12597     Возвращает "VkDebugUtilsMessengerCreateInfoEXT"
12598   Ветка VK_STRUCTURE_TYPE_DEBUG_UTILS_OBJECT_TAG_INFO_EXT
12599     Возвращает "VkDebugUtilsObjectTagInfoEXT"
12600   Ветка препроцессора — #ifdef VK_USE_PLATFORM_ANDROID_KHR
12601     Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_USAGE_ANDROID
12602       Возвращает "VkAndroidHardwareBufferUsageANDROID"
12603     Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_PROPERTIES_ANDROID
12604       Возвращает "VkAndroidHardwareBufferPropertiesANDROID"
12605     Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_ANDROID
12606       Возвращает "VkAndroidHardwareBufferFormatPropertiesANDROID"
12607     Ветка VK_STRUCTURE_TYPE_IMPORT_ANDROID_HARDWARE_BUFFER_INFO_ANDROID
12608       Возвращает "VkImportAndroidHardwareBufferInfoANDROID"
12609     Ветка VK_STRUCTURE_TYPE_MEMORY_GET_ANDROID_HARDWARE_BUFFER_INFO_ANDROID
12610       Возвращает "VkMemoryGetAndroidHardwareBufferInfoANDROID"
12611     Ветка VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_ANDROID
12612       Возвращает "VkExternalFormatANDROID"
12613     Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_PROPERTIES_2_ANDROID
12614       Возвращает "VkAndroidHardwareBufferFormatProperties2ANDROID"
12616   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
12617     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_FEATURES_AMDX
12618       Возвращает "VkPhysicalDeviceShaderEnqueueFeaturesAMDX"
12619     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ENQUEUE_PROPERTIES_AMDX
12620       Возвращает "VkPhysicalDeviceShaderEnqueuePropertiesAMDX"
12621     Ветка VK_STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_SCRATCH_SIZE_AMDX
12622       Возвращает "VkExecutionGraphPipelineScratchSizeAMDX"
12623     Ветка VK_STRUCTURE_TYPE_EXECUTION_GRAPH_PIPELINE_CREATE_INFO_AMDX
12624       Возвращает "VkExecutionGraphPipelineCreateInfoAMDX"
12625     Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_NODE_CREATE_INFO_AMDX
12626       Возвращает "VkPipelineShaderStageNodeCreateInfoAMDX"
12628   Ветка VK_STRUCTURE_TYPE_TEXEL_BUFFER_DESCRIPTOR_INFO_EXT
12629     Возвращает "VkTexelBufferDescriptorInfoEXT"
12630   Ветка VK_STRUCTURE_TYPE_IMAGE_DESCRIPTOR_INFO_EXT
12631     Возвращает "VkImageDescriptorInfoEXT"
12632   Ветка VK_STRUCTURE_TYPE_TENSOR_VIEW_CREATE_INFO_ARM
12633     Возвращает "VkTensorViewCreateInfoARM"
12634   Ветка VK_STRUCTURE_TYPE_RESOURCE_DESCRIPTOR_INFO_EXT
12635     Возвращает "VkResourceDescriptorInfoEXT"
12636   Ветка VK_STRUCTURE_TYPE_BIND_HEAP_INFO_EXT
12637     Возвращает "VkBindHeapInfoEXT"
12638   Ветка VK_STRUCTURE_TYPE_PUSH_DATA_INFO_EXT
12639     Возвращает "VkPushDataInfoEXT"
12640   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_AND_BINDING_MAPPING_EXT
12641     Возвращает "VkDescriptorSetAndBindingMappingEXT"
12642   Ветка VK_STRUCTURE_TYPE_SHADER_DESCRIPTOR_SET_AND_BINDING_MAPPING_INFO_EXT
12643     Возвращает "VkShaderDescriptorSetAndBindingMappingInfoEXT"
12644   Ветка VK_STRUCTURE_TYPE_OPAQUE_CAPTURE_DATA_CREATE_INFO_EXT
12645     Возвращает "VkOpaqueCaptureDataCreateInfoEXT"
12646   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_FEATURES_EXT
12647     Возвращает "VkPhysicalDeviceDescriptorHeapFeaturesEXT"
12648   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_PROPERTIES_EXT
12649     Возвращает "VkPhysicalDeviceDescriptorHeapPropertiesEXT"
12650   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_DESCRIPTOR_HEAP_INFO_EXT
12651     Возвращает "VkCommandBufferInheritanceDescriptorHeapInfoEXT"
12652   Ветка VK_STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_INDEX_CREATE_INFO_EXT
12653     Возвращает "VkSamplerCustomBorderColorIndexCreateInfoEXT"
12654   Ветка VK_STRUCTURE_TYPE_SAMPLER_CUSTOM_BORDER_COLOR_CREATE_INFO_EXT
12655     Возвращает "VkSamplerCustomBorderColorCreateInfoEXT"
12656   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_PUSH_DATA_TOKEN_NV
12657     Возвращает "VkIndirectCommandsLayoutPushDataTokenNV"
12658   Ветка VK_STRUCTURE_TYPE_SUBSAMPLED_IMAGE_FORMAT_PROPERTIES_EXT
12659     Возвращает "VkSubsampledImageFormatPropertiesEXT"
12660   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_HEAP_TENSOR_PROPERTIES_ARM
12661     Возвращает "VkPhysicalDeviceDescriptorHeapTensorPropertiesARM"
12662   Ветка VK_STRUCTURE_TYPE_ATTACHMENT_SAMPLE_COUNT_INFO_AMD
12663     Возвращает "VkAttachmentSampleCountInfoAMD"
12664   Ветка VK_STRUCTURE_TYPE_SAMPLE_LOCATIONS_INFO_EXT
12665     Возвращает "VkSampleLocationsInfoEXT"
12666   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_SAMPLE_LOCATIONS_BEGIN_INFO_EXT
12667     Возвращает "VkRenderPassSampleLocationsBeginInfoEXT"
12668   Ветка VK_STRUCTURE_TYPE_PIPELINE_SAMPLE_LOCATIONS_STATE_CREATE_INFO_EXT
12669     Возвращает "VkPipelineSampleLocationsStateCreateInfoEXT"
12670   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SAMPLE_LOCATIONS_PROPERTIES_EXT
12671     Возвращает "VkPhysicalDeviceSampleLocationsPropertiesEXT"
12672   Ветка VK_STRUCTURE_TYPE_MULTISAMPLE_PROPERTIES_EXT
12673     Возвращает "VkMultisamplePropertiesEXT"
12674   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_FEATURES_EXT
12675     Возвращает "VkPhysicalDeviceBlendOperationAdvancedFeaturesEXT"
12676   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BLEND_OPERATION_ADVANCED_PROPERTIES_EXT
12677     Возвращает "VkPhysicalDeviceBlendOperationAdvancedPropertiesEXT"
12678   Ветка VK_STRUCTURE_TYPE_PIPELINE_COLOR_BLEND_ADVANCED_STATE_CREATE_INFO_EXT
12679     Возвращает "VkPipelineColorBlendAdvancedStateCreateInfoEXT"
12680   Ветка VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_TO_COLOR_STATE_CREATE_INFO_NV
12681     Возвращает "VkPipelineCoverageToColorStateCreateInfoNV"
12682   Ветка VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_MODULATION_STATE_CREATE_INFO_NV
12683     Возвращает "VkPipelineCoverageModulationStateCreateInfoNV"
12684   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_PROPERTIES_NV
12685     Возвращает "VkPhysicalDeviceShaderSMBuiltinsPropertiesNV"
12686   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SM_BUILTINS_FEATURES_NV
12687     Возвращает "VkPhysicalDeviceShaderSMBuiltinsFeaturesNV"
12688   Ветка VK_STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_EXT
12689     Возвращает "VkDrmFormatModifierPropertiesListEXT"
12690   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_DRM_FORMAT_MODIFIER_INFO_EXT
12691     Возвращает "VkPhysicalDeviceImageDrmFormatModifierInfoEXT"
12692   Ветка VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_LIST_CREATE_INFO_EXT
12693     Возвращает "VkImageDrmFormatModifierListCreateInfoEXT"
12694   Ветка VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_EXPLICIT_CREATE_INFO_EXT
12695     Возвращает "VkImageDrmFormatModifierExplicitCreateInfoEXT"
12696   Ветка VK_STRUCTURE_TYPE_IMAGE_DRM_FORMAT_MODIFIER_PROPERTIES_EXT
12697     Возвращает "VkImageDrmFormatModifierPropertiesEXT"
12698   Ветка VK_STRUCTURE_TYPE_DRM_FORMAT_MODIFIER_PROPERTIES_LIST_2_EXT
12699     Возвращает "VkDrmFormatModifierPropertiesList2EXT"
12700   Ветка VK_STRUCTURE_TYPE_VALIDATION_CACHE_CREATE_INFO_EXT
12701     Возвращает "VkValidationCacheCreateInfoEXT"
12702   Ветка VK_STRUCTURE_TYPE_SHADER_MODULE_VALIDATION_CACHE_CREATE_INFO_EXT
12703     Возвращает "VkShaderModuleValidationCacheCreateInfoEXT"
12704   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_SHADING_RATE_IMAGE_STATE_CREATE_INFO_NV
12705     Возвращает "VkPipelineViewportShadingRateImageStateCreateInfoNV"
12706   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_FEATURES_NV
12707     Возвращает "VkPhysicalDeviceShadingRateImageFeaturesNV"
12708   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADING_RATE_IMAGE_PROPERTIES_NV
12709     Возвращает "VkPhysicalDeviceShadingRateImagePropertiesNV"
12710   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_COARSE_SAMPLE_ORDER_STATE_CREATE_INFO_NV
12711     Возвращает "VkPipelineViewportCoarseSampleOrderStateCreateInfoNV"
12712   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_NV
12713     Возвращает "VkRayTracingShaderGroupCreateInfoNV"
12714   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_NV
12715     Возвращает "VkRayTracingPipelineCreateInfoNV"
12716   Ветка VK_STRUCTURE_TYPE_GEOMETRY_TRIANGLES_NV
12717     Возвращает "VkGeometryTrianglesNV"
12718   Ветка VK_STRUCTURE_TYPE_GEOMETRY_AABB_NV
12719     Возвращает "VkGeometryAABBNV"
12720   Ветка VK_STRUCTURE_TYPE_GEOMETRY_NV
12721     Возвращает "VkGeometryNV"
12722   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_INFO_NV
12723     Возвращает "VkAccelerationStructureInfoNV"
12724   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_NV
12725     Возвращает "VkAccelerationStructureCreateInfoNV"
12726   Ветка VK_STRUCTURE_TYPE_BIND_ACCELERATION_STRUCTURE_MEMORY_INFO_NV
12727     Возвращает "VkBindAccelerationStructureMemoryInfoNV"
12728   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_NV
12729     Возвращает "VkWriteDescriptorSetAccelerationStructureNV"
12730   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MEMORY_REQUIREMENTS_INFO_NV
12731     Возвращает "VkAccelerationStructureMemoryRequirementsInfoNV"
12732   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PROPERTIES_NV
12733     Возвращает "VkPhysicalDeviceRayTracingPropertiesNV"
12734   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_REPRESENTATIVE_FRAGMENT_TEST_FEATURES_NV
12735     Возвращает "VkPhysicalDeviceRepresentativeFragmentTestFeaturesNV"
12736   Ветка VK_STRUCTURE_TYPE_PIPELINE_REPRESENTATIVE_FRAGMENT_TEST_STATE_CREATE_INFO_NV
12737     Возвращает "VkPipelineRepresentativeFragmentTestStateCreateInfoNV"
12738   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_IMAGE_FORMAT_INFO_EXT
12739     Возвращает "VkPhysicalDeviceImageViewImageFormatInfoEXT"
12740   Ветка VK_STRUCTURE_TYPE_FILTER_CUBIC_IMAGE_VIEW_IMAGE_FORMAT_PROPERTIES_EXT
12741     Возвращает "VkFilterCubicImageViewImageFormatPropertiesEXT"
12742   Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_HOST_POINTER_INFO_EXT
12743     Возвращает "VkImportMemoryHostPointerInfoEXT"
12744   Ветка VK_STRUCTURE_TYPE_MEMORY_HOST_POINTER_PROPERTIES_EXT
12745     Возвращает "VkMemoryHostPointerPropertiesEXT"
12746   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_HOST_PROPERTIES_EXT
12747     Возвращает "VkPhysicalDeviceExternalMemoryHostPropertiesEXT"
12748   Ветка VK_STRUCTURE_TYPE_PIPELINE_COMPILER_CONTROL_CREATE_INFO_AMD
12749     Возвращает "VkPipelineCompilerControlCreateInfoAMD"
12750   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_AMD
12751     Возвращает "VkPhysicalDeviceShaderCorePropertiesAMD"
12752   Ветка VK_STRUCTURE_TYPE_DEVICE_MEMORY_OVERALLOCATION_CREATE_INFO_AMD
12753     Возвращает "VkDeviceMemoryOverallocationCreateInfoAMD"
12754   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_DIVISOR_PROPERTIES_EXT
12755     Возвращает "VkPhysicalDeviceVertexAttributeDivisorPropertiesEXT"
12756   Ветка препроцессора — #ifdef VK_USE_PLATFORM_GGP
12757     Ветка VK_STRUCTURE_TYPE_PRESENT_FRAME_TOKEN_GGP
12758       Возвращает "VkPresentFrameTokenGGP"
12760   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_NV
12761     Возвращает "VkPhysicalDeviceMeshShaderFeaturesNV"
12762   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_NV
12763     Возвращает "VkPhysicalDeviceMeshShaderPropertiesNV"
12764   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_FOOTPRINT_FEATURES_NV
12765     Возвращает "VkPhysicalDeviceShaderImageFootprintFeaturesNV"
12766   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_EXCLUSIVE_SCISSOR_STATE_CREATE_INFO_NV
12767     Возвращает "VkPipelineViewportExclusiveScissorStateCreateInfoNV"
12768   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXCLUSIVE_SCISSOR_FEATURES_NV
12769     Возвращает "VkPhysicalDeviceExclusiveScissorFeaturesNV"
12770   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_NV
12771     Возвращает "VkQueueFamilyCheckpointPropertiesNV"
12772   Ветка VK_STRUCTURE_TYPE_CHECKPOINT_DATA_NV
12773     Возвращает "VkCheckpointDataNV"
12774   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_CHECKPOINT_PROPERTIES_2_NV
12775     Возвращает "VkQueueFamilyCheckpointProperties2NV"
12776   Ветка VK_STRUCTURE_TYPE_CHECKPOINT_DATA_2_NV
12777     Возвращает "VkCheckpointData2NV"
12778   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_TIMING_FEATURES_EXT
12779     Возвращает "VkPhysicalDevicePresentTimingFeaturesEXT"
12780   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMING_SURFACE_CAPABILITIES_EXT
12781     Возвращает "VkPresentTimingSurfaceCapabilitiesEXT"
12782   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_CALIBRATED_TIMESTAMP_INFO_EXT
12783     Возвращает "VkSwapchainCalibratedTimestampInfoEXT"
12784   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_TIMING_PROPERTIES_EXT
12785     Возвращает "VkSwapchainTimingPropertiesEXT"
12786   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_TIME_DOMAIN_PROPERTIES_EXT
12787     Возвращает "VkSwapchainTimeDomainPropertiesEXT"
12788   Ветка VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_INFO_EXT
12789     Возвращает "VkPastPresentationTimingInfoEXT"
12790   Ветка VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_EXT
12791     Возвращает "VkPastPresentationTimingEXT"
12792   Ветка VK_STRUCTURE_TYPE_PAST_PRESENTATION_TIMING_PROPERTIES_EXT
12793     Возвращает "VkPastPresentationTimingPropertiesEXT"
12794   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMING_INFO_EXT
12795     Возвращает "VkPresentTimingInfoEXT"
12796   Ветка VK_STRUCTURE_TYPE_PRESENT_TIMINGS_INFO_EXT
12797     Возвращает "VkPresentTimingsInfoEXT"
12798   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_INTEGER_FUNCTIONS_2_FEATURES_INTEL
12799     Возвращает "VkPhysicalDeviceShaderIntegerFunctions2FeaturesINTEL"
12800   Ветка VK_STRUCTURE_TYPE_INITIALIZE_PERFORMANCE_API_INFO_INTEL
12801     Возвращает "VkInitializePerformanceApiInfoINTEL"
12802   Ветка VK_STRUCTURE_TYPE_QUERY_POOL_PERFORMANCE_QUERY_CREATE_INFO_INTEL
12803     Возвращает "VkQueryPoolPerformanceQueryCreateInfoINTEL"
12804   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_MARKER_INFO_INTEL
12805     Возвращает "VkPerformanceMarkerInfoINTEL"
12806   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_STREAM_MARKER_INFO_INTEL
12807     Возвращает "VkPerformanceStreamMarkerInfoINTEL"
12808   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_OVERRIDE_INFO_INTEL
12809     Возвращает "VkPerformanceOverrideInfoINTEL"
12810   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_CONFIGURATION_ACQUIRE_INFO_INTEL
12811     Возвращает "VkPerformanceConfigurationAcquireInfoINTEL"
12812   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PCI_BUS_INFO_PROPERTIES_EXT
12813     Возвращает "VkPhysicalDevicePCIBusInfoPropertiesEXT"
12814   Ветка VK_STRUCTURE_TYPE_DISPLAY_NATIVE_HDR_SURFACE_CAPABILITIES_AMD
12815     Возвращает "VkDisplayNativeHdrSurfaceCapabilitiesAMD"
12816   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_DISPLAY_NATIVE_HDR_CREATE_INFO_AMD
12817     Возвращает "VkSwapchainDisplayNativeHdrCreateInfoAMD"
12818   Ветка препроцессора — #ifdef VK_USE_PLATFORM_FUCHSIA
12819     Ветка VK_STRUCTURE_TYPE_IMAGEPIPE_SURFACE_CREATE_INFO_FUCHSIA
12820       Возвращает "VkImagePipeSurfaceCreateInfoFUCHSIA"
12822   Ветка препроцессора — #ifdef VK_USE_PLATFORM_METAL_EXT
12823     Ветка VK_STRUCTURE_TYPE_METAL_SURFACE_CREATE_INFO_EXT
12824       Возвращает "VkMetalSurfaceCreateInfoEXT"
12826   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_FEATURES_EXT
12827     Возвращает "VkPhysicalDeviceFragmentDensityMapFeaturesEXT"
12828   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_PROPERTIES_EXT
12829     Возвращает "VkPhysicalDeviceFragmentDensityMapPropertiesEXT"
12830   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_CREATE_INFO_EXT
12831     Возвращает "VkRenderPassFragmentDensityMapCreateInfoEXT"
12832   Ветка VK_STRUCTURE_TYPE_RENDERING_FRAGMENT_DENSITY_MAP_ATTACHMENT_INFO_EXT
12833     Возвращает "VkRenderingFragmentDensityMapAttachmentInfoEXT"
12834   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_2_AMD
12835     Возвращает "VkPhysicalDeviceShaderCoreProperties2AMD"
12836   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COHERENT_MEMORY_FEATURES_AMD
12837     Возвращает "VkPhysicalDeviceCoherentMemoryFeaturesAMD"
12838   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_IMAGE_ATOMIC_INT64_FEATURES_EXT
12839     Возвращает "VkPhysicalDeviceShaderImageAtomicInt64FeaturesEXT"
12840   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_BUDGET_PROPERTIES_EXT
12841     Возвращает "VkPhysicalDeviceMemoryBudgetPropertiesEXT"
12842   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_PRIORITY_FEATURES_EXT
12843     Возвращает "VkPhysicalDeviceMemoryPriorityFeaturesEXT"
12844   Ветка VK_STRUCTURE_TYPE_MEMORY_PRIORITY_ALLOCATE_INFO_EXT
12845     Возвращает "VkMemoryPriorityAllocateInfoEXT"
12846   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEDICATED_ALLOCATION_IMAGE_ALIASING_FEATURES_NV
12847     Возвращает "VkPhysicalDeviceDedicatedAllocationImageAliasingFeaturesNV"
12848   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BUFFER_DEVICE_ADDRESS_FEATURES_EXT
12849     Возвращает "VkPhysicalDeviceBufferDeviceAddressFeaturesEXT"
12850   Ветка VK_STRUCTURE_TYPE_BUFFER_DEVICE_ADDRESS_CREATE_INFO_EXT
12851     Возвращает "VkBufferDeviceAddressCreateInfoEXT"
12852   Ветка VK_STRUCTURE_TYPE_VALIDATION_FEATURES_EXT
12853     Возвращает "VkValidationFeaturesEXT"
12854   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_PROPERTIES_NV
12855     Возвращает "VkCooperativeMatrixPropertiesNV"
12856   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_FEATURES_NV
12857     Возвращает "VkPhysicalDeviceCooperativeMatrixFeaturesNV"
12858   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_PROPERTIES_NV
12859     Возвращает "VkPhysicalDeviceCooperativeMatrixPropertiesNV"
12860   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COVERAGE_REDUCTION_MODE_FEATURES_NV
12861     Возвращает "VkPhysicalDeviceCoverageReductionModeFeaturesNV"
12862   Ветка VK_STRUCTURE_TYPE_PIPELINE_COVERAGE_REDUCTION_STATE_CREATE_INFO_NV
12863     Возвращает "VkPipelineCoverageReductionStateCreateInfoNV"
12864   Ветка VK_STRUCTURE_TYPE_FRAMEBUFFER_MIXED_SAMPLES_COMBINATION_NV
12865     Возвращает "VkFramebufferMixedSamplesCombinationNV"
12866   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADER_INTERLOCK_FEATURES_EXT
12867     Возвращает "VkPhysicalDeviceFragmentShaderInterlockFeaturesEXT"
12868   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_IMAGE_ARRAYS_FEATURES_EXT
12869     Возвращает "VkPhysicalDeviceYcbcrImageArraysFeaturesEXT"
12870   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_FEATURES_EXT
12871     Возвращает "VkPhysicalDeviceProvokingVertexFeaturesEXT"
12872   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PROVOKING_VERTEX_PROPERTIES_EXT
12873     Возвращает "VkPhysicalDeviceProvokingVertexPropertiesEXT"
12874   Ветка VK_STRUCTURE_TYPE_PIPELINE_RASTERIZATION_PROVOKING_VERTEX_STATE_CREATE_INFO_EXT
12875     Возвращает "VkPipelineRasterizationProvokingVertexStateCreateInfoEXT"
12876   Ветка препроцессора — #ifdef VK_USE_PLATFORM_WIN32_KHR
12877     Ветка VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_INFO_EXT
12878       Возвращает "VkSurfaceFullScreenExclusiveInfoEXT"
12879     Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_FULL_SCREEN_EXCLUSIVE_EXT
12880       Возвращает "VkSurfaceCapabilitiesFullScreenExclusiveEXT"
12881     Ветка VK_STRUCTURE_TYPE_SURFACE_FULL_SCREEN_EXCLUSIVE_WIN32_INFO_EXT
12882       Возвращает "VkSurfaceFullScreenExclusiveWin32InfoEXT"
12884   Ветка VK_STRUCTURE_TYPE_HEADLESS_SURFACE_CREATE_INFO_EXT
12885     Возвращает "VkHeadlessSurfaceCreateInfoEXT"
12886   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_FEATURES_EXT
12887     Возвращает "VkPhysicalDeviceShaderAtomicFloatFeaturesEXT"
12888   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_FEATURES_EXT
12889     Возвращает "VkPhysicalDeviceExtendedDynamicStateFeaturesEXT"
12890   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_FEATURES_EXT
12891     Возвращает "VkPhysicalDeviceMapMemoryPlacedFeaturesEXT"
12892   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MAP_MEMORY_PLACED_PROPERTIES_EXT
12893     Возвращает "VkPhysicalDeviceMapMemoryPlacedPropertiesEXT"
12894   Ветка VK_STRUCTURE_TYPE_MEMORY_MAP_PLACED_INFO_EXT
12895     Возвращает "VkMemoryMapPlacedInfoEXT"
12896   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT_2_FEATURES_EXT
12897     Возвращает "VkPhysicalDeviceShaderAtomicFloat2FeaturesEXT"
12898   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_NV
12899     Возвращает "VkPhysicalDeviceDeviceGeneratedCommandsPropertiesNV"
12900   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_NV
12901     Возвращает "VkPhysicalDeviceDeviceGeneratedCommandsFeaturesNV"
12902   Ветка VK_STRUCTURE_TYPE_GRAPHICS_SHADER_GROUP_CREATE_INFO_NV
12903     Возвращает "VkGraphicsShaderGroupCreateInfoNV"
12904   Ветка VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_SHADER_GROUPS_CREATE_INFO_NV
12905     Возвращает "VkGraphicsPipelineShaderGroupsCreateInfoNV"
12906   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_NV
12907     Возвращает "VkIndirectCommandsLayoutTokenNV"
12908   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_NV
12909     Возвращает "VkIndirectCommandsLayoutCreateInfoNV"
12910   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_NV
12911     Возвращает "VkGeneratedCommandsInfoNV"
12912   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_NV
12913     Возвращает "VkGeneratedCommandsMemoryRequirementsInfoNV"
12914   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INHERITED_VIEWPORT_SCISSOR_FEATURES_NV
12915     Возвращает "VkPhysicalDeviceInheritedViewportScissorFeaturesNV"
12916   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_VIEWPORT_SCISSOR_INFO_NV
12917     Возвращает "VkCommandBufferInheritanceViewportScissorInfoNV"
12918   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXEL_BUFFER_ALIGNMENT_FEATURES_EXT
12919     Возвращает "VkPhysicalDeviceTexelBufferAlignmentFeaturesEXT"
12920   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_TRANSFORM_BEGIN_INFO_QCOM
12921     Возвращает "VkRenderPassTransformBeginInfoQCOM"
12922   Ветка VK_STRUCTURE_TYPE_COMMAND_BUFFER_INHERITANCE_RENDER_PASS_TRANSFORM_INFO_QCOM
12923     Возвращает "VkCommandBufferInheritanceRenderPassTransformInfoQCOM"
12924   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_BIAS_CONTROL_FEATURES_EXT
12925     Возвращает "VkPhysicalDeviceDepthBiasControlFeaturesEXT"
12926   Ветка VK_STRUCTURE_TYPE_DEPTH_BIAS_INFO_EXT
12927     Возвращает "VkDepthBiasInfoEXT"
12928   Ветка VK_STRUCTURE_TYPE_DEPTH_BIAS_REPRESENTATION_INFO_EXT
12929     Возвращает "VkDepthBiasRepresentationInfoEXT"
12930   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_MEMORY_REPORT_FEATURES_EXT
12931     Возвращает "VkPhysicalDeviceDeviceMemoryReportFeaturesEXT"
12932   Ветка VK_STRUCTURE_TYPE_DEVICE_MEMORY_REPORT_CALLBACK_DATA_EXT
12933     Возвращает "VkDeviceMemoryReportCallbackDataEXT"
12934   Ветка VK_STRUCTURE_TYPE_DEVICE_DEVICE_MEMORY_REPORT_CREATE_INFO_EXT
12935     Возвращает "VkDeviceDeviceMemoryReportCreateInfoEXT"
12936   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_PROPERTIES_EXT
12937     Возвращает "VkPhysicalDeviceCustomBorderColorPropertiesEXT"
12938   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_BORDER_COLOR_FEATURES_EXT
12939     Возвращает "VkPhysicalDeviceCustomBorderColorFeaturesEXT"
12940   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TEXTURE_COMPRESSION_ASTC_3D_FEATURES_EXT
12941     Возвращает "VkPhysicalDeviceTextureCompressionASTC3DFeaturesEXT"
12942   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_BARRIER_FEATURES_NV
12943     Возвращает "VkPhysicalDevicePresentBarrierFeaturesNV"
12944   Ветка VK_STRUCTURE_TYPE_SURFACE_CAPABILITIES_PRESENT_BARRIER_NV
12945     Возвращает "VkSurfaceCapabilitiesPresentBarrierNV"
12946   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_PRESENT_BARRIER_CREATE_INFO_NV
12947     Возвращает "VkSwapchainPresentBarrierCreateInfoNV"
12948   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DIAGNOSTICS_CONFIG_FEATURES_NV
12949     Возвращает "VkPhysicalDeviceDiagnosticsConfigFeaturesNV"
12950   Ветка VK_STRUCTURE_TYPE_DEVICE_DIAGNOSTICS_CONFIG_CREATE_INFO_NV
12951     Возвращает "VkDeviceDiagnosticsConfigCreateInfoNV"
12952   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
12953     Ветка VK_STRUCTURE_TYPE_CUDA_MODULE_CREATE_INFO_NV
12954       Возвращает "VkCudaModuleCreateInfoNV"
12955     Ветка VK_STRUCTURE_TYPE_CUDA_FUNCTION_CREATE_INFO_NV
12956       Возвращает "VkCudaFunctionCreateInfoNV"
12957     Ветка VK_STRUCTURE_TYPE_CUDA_LAUNCH_INFO_NV
12958       Возвращает "VkCudaLaunchInfoNV"
12959     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_FEATURES_NV
12960       Возвращает "VkPhysicalDeviceCudaKernelLaunchFeaturesNV"
12961     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUDA_KERNEL_LAUNCH_PROPERTIES_NV
12962       Возвращает "VkPhysicalDeviceCudaKernelLaunchPropertiesNV"
12964   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_FEATURES_QCOM
12965     Возвращает "VkPhysicalDeviceTileShadingFeaturesQCOM"
12966   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_SHADING_PROPERTIES_QCOM
12967     Возвращает "VkPhysicalDeviceTileShadingPropertiesQCOM"
12968   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_TILE_SHADING_CREATE_INFO_QCOM
12969     Возвращает "VkRenderPassTileShadingCreateInfoQCOM"
12970   Ветка VK_STRUCTURE_TYPE_PER_TILE_BEGIN_INFO_QCOM
12971     Возвращает "VkPerTileBeginInfoQCOM"
12972   Ветка VK_STRUCTURE_TYPE_PER_TILE_END_INFO_QCOM
12973     Возвращает "VkPerTileEndInfoQCOM"
12974   Ветка VK_STRUCTURE_TYPE_DISPATCH_TILE_INFO_QCOM
12975     Возвращает "VkDispatchTileInfoQCOM"
12976   Ветка VK_STRUCTURE_TYPE_QUERY_LOW_LATENCY_SUPPORT_NV
12977     Возвращает "VkQueryLowLatencySupportNV"
12978   Ветка препроцессора — #ifdef VK_USE_PLATFORM_METAL_EXT
12979     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_OBJECT_CREATE_INFO_EXT
12980       Возвращает "VkExportMetalObjectCreateInfoEXT"
12981     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_OBJECTS_INFO_EXT
12982       Возвращает "VkExportMetalObjectsInfoEXT"
12983     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_DEVICE_INFO_EXT
12984       Возвращает "VkExportMetalDeviceInfoEXT"
12985     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_COMMAND_QUEUE_INFO_EXT
12986       Возвращает "VkExportMetalCommandQueueInfoEXT"
12987     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_BUFFER_INFO_EXT
12988       Возвращает "VkExportMetalBufferInfoEXT"
12989     Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_BUFFER_INFO_EXT
12990       Возвращает "VkImportMetalBufferInfoEXT"
12991     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_TEXTURE_INFO_EXT
12992       Возвращает "VkExportMetalTextureInfoEXT"
12993     Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_TEXTURE_INFO_EXT
12994       Возвращает "VkImportMetalTextureInfoEXT"
12995     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_IO_SURFACE_INFO_EXT
12996       Возвращает "VkExportMetalIOSurfaceInfoEXT"
12997     Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_IO_SURFACE_INFO_EXT
12998       Возвращает "VkImportMetalIOSurfaceInfoEXT"
12999     Ветка VK_STRUCTURE_TYPE_EXPORT_METAL_SHARED_EVENT_INFO_EXT
13000       Возвращает "VkExportMetalSharedEventInfoEXT"
13001     Ветка VK_STRUCTURE_TYPE_IMPORT_METAL_SHARED_EVENT_INFO_EXT
13002       Возвращает "VkImportMetalSharedEventInfoEXT"
13004   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_PROPERTIES_EXT
13005     Возвращает "VkPhysicalDeviceDescriptorBufferPropertiesEXT"
13006   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_DENSITY_MAP_PROPERTIES_EXT
13007     Возвращает "VkPhysicalDeviceDescriptorBufferDensityMapPropertiesEXT"
13008   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_FEATURES_EXT
13009     Возвращает "VkPhysicalDeviceDescriptorBufferFeaturesEXT"
13010   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_ADDRESS_INFO_EXT
13011     Возвращает "VkDescriptorAddressInfoEXT"
13012   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_INFO_EXT
13013     Возвращает "VkDescriptorBufferBindingInfoEXT"
13014   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_BUFFER_BINDING_PUSH_DESCRIPTOR_BUFFER_HANDLE_EXT
13015     Возвращает "VkDescriptorBufferBindingPushDescriptorBufferHandleEXT"
13016   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_GET_INFO_EXT
13017     Возвращает "VkDescriptorGetInfoEXT"
13018   Ветка VK_STRUCTURE_TYPE_BUFFER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
13019     Возвращает "VkBufferCaptureDescriptorDataInfoEXT"
13020   Ветка VK_STRUCTURE_TYPE_IMAGE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
13021     Возвращает "VkImageCaptureDescriptorDataInfoEXT"
13022   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
13023     Возвращает "VkImageViewCaptureDescriptorDataInfoEXT"
13024   Ветка VK_STRUCTURE_TYPE_SAMPLER_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
13025     Возвращает "VkSamplerCaptureDescriptorDataInfoEXT"
13026   Ветка VK_STRUCTURE_TYPE_OPAQUE_CAPTURE_DESCRIPTOR_DATA_CREATE_INFO_EXT
13027     Возвращает "VkOpaqueCaptureDescriptorDataCreateInfoEXT"
13028   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CAPTURE_DESCRIPTOR_DATA_INFO_EXT
13029     Возвращает "VkAccelerationStructureCaptureDescriptorDataInfoEXT"
13030   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_FEATURES_EXT
13031     Возвращает "VkPhysicalDeviceGraphicsPipelineLibraryFeaturesEXT"
13032   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_GRAPHICS_PIPELINE_LIBRARY_PROPERTIES_EXT
13033     Возвращает "VkPhysicalDeviceGraphicsPipelineLibraryPropertiesEXT"
13034   Ветка VK_STRUCTURE_TYPE_GRAPHICS_PIPELINE_LIBRARY_CREATE_INFO_EXT
13035     Возвращает "VkGraphicsPipelineLibraryCreateInfoEXT"
13036   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_EARLY_AND_LATE_FRAGMENT_TESTS_FEATURES_AMD
13037     Возвращает "VkPhysicalDeviceShaderEarlyAndLateFragmentTestsFeaturesAMD"
13038   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_FEATURES_NV
13039     Возвращает "VkPhysicalDeviceFragmentShadingRateEnumsFeaturesNV"
13040   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_SHADING_RATE_ENUMS_PROPERTIES_NV
13041     Возвращает "VkPhysicalDeviceFragmentShadingRateEnumsPropertiesNV"
13042   Ветка VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_SHADING_RATE_ENUM_STATE_CREATE_INFO_NV
13043     Возвращает "VkPipelineFragmentShadingRateEnumStateCreateInfoNV"
13044   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_MOTION_TRIANGLES_DATA_NV
13045     Возвращает "VkAccelerationStructureGeometryMotionTrianglesDataNV"
13046   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_MOTION_INFO_NV
13047     Возвращает "VkAccelerationStructureMotionInfoNV"
13048   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_MOTION_BLUR_FEATURES_NV
13049     Возвращает "VkPhysicalDeviceRayTracingMotionBlurFeaturesNV"
13050   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_2_PLANE_444_FORMATS_FEATURES_EXT
13051     Возвращает "VkPhysicalDeviceYcbcr2Plane444FormatsFeaturesEXT"
13052   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_FEATURES_EXT
13053     Возвращает "VkPhysicalDeviceFragmentDensityMap2FeaturesEXT"
13054   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_2_PROPERTIES_EXT
13055     Возвращает "VkPhysicalDeviceFragmentDensityMap2PropertiesEXT"
13056   Ветка VK_STRUCTURE_TYPE_COPY_COMMAND_TRANSFORM_INFO_QCOM
13057     Возвращает "VkCopyCommandTransformInfoQCOM"
13058   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_FEATURES_EXT
13059     Возвращает "VkPhysicalDeviceImageCompressionControlFeaturesEXT"
13060   Ветка VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_CONTROL_EXT
13061     Возвращает "VkImageCompressionControlEXT"
13062   Ветка VK_STRUCTURE_TYPE_IMAGE_COMPRESSION_PROPERTIES_EXT
13063     Возвращает "VkImageCompressionPropertiesEXT"
13064   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_LAYOUT_FEATURES_EXT
13065     Возвращает "VkPhysicalDeviceAttachmentFeedbackLoopLayoutFeaturesEXT"
13066   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_4444_FORMATS_FEATURES_EXT
13067     Возвращает "VkPhysicalDevice4444FormatsFeaturesEXT"
13068   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FAULT_FEATURES_EXT
13069     Возвращает "VkPhysicalDeviceFaultFeaturesEXT"
13070   Ветка VK_STRUCTURE_TYPE_DEVICE_FAULT_COUNTS_EXT
13071     Возвращает "VkDeviceFaultCountsEXT"
13072   Ветка VK_STRUCTURE_TYPE_DEVICE_FAULT_INFO_EXT
13073     Возвращает "VkDeviceFaultInfoEXT"
13074   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RASTERIZATION_ORDER_ATTACHMENT_ACCESS_FEATURES_EXT
13075     Возвращает "VkPhysicalDeviceRasterizationOrderAttachmentAccessFeaturesEXT"
13076   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RGBA10X6_FORMATS_FEATURES_EXT
13077     Возвращает "VkPhysicalDeviceRGBA10X6FormatsFeaturesEXT"
13078   Ветка препроцессора — #ifdef VK_USE_PLATFORM_DIRECTFB_EXT
13079     Ветка VK_STRUCTURE_TYPE_DIRECTFB_SURFACE_CREATE_INFO_EXT
13080       Возвращает "VkDirectFBSurfaceCreateInfoEXT"
13082   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MUTABLE_DESCRIPTOR_TYPE_FEATURES_EXT
13083     Возвращает "VkPhysicalDeviceMutableDescriptorTypeFeaturesEXT"
13084   Ветка VK_STRUCTURE_TYPE_MUTABLE_DESCRIPTOR_TYPE_CREATE_INFO_EXT
13085     Возвращает "VkMutableDescriptorTypeCreateInfoEXT"
13086   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_INPUT_DYNAMIC_STATE_FEATURES_EXT
13087     Возвращает "VkPhysicalDeviceVertexInputDynamicStateFeaturesEXT"
13088   Ветка VK_STRUCTURE_TYPE_VERTEX_INPUT_BINDING_DESCRIPTION_2_EXT
13089     Возвращает "VkVertexInputBindingDescription2EXT"
13090   Ветка VK_STRUCTURE_TYPE_VERTEX_INPUT_ATTRIBUTE_DESCRIPTION_2_EXT
13091     Возвращает "VkVertexInputAttributeDescription2EXT"
13092   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DRM_PROPERTIES_EXT
13093     Возвращает "VkPhysicalDeviceDrmPropertiesEXT"
13094   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ADDRESS_BINDING_REPORT_FEATURES_EXT
13095     Возвращает "VkPhysicalDeviceAddressBindingReportFeaturesEXT"
13096   Ветка VK_STRUCTURE_TYPE_DEVICE_ADDRESS_BINDING_CALLBACK_DATA_EXT
13097     Возвращает "VkDeviceAddressBindingCallbackDataEXT"
13098   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLIP_CONTROL_FEATURES_EXT
13099     Возвращает "VkPhysicalDeviceDepthClipControlFeaturesEXT"
13100   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLIP_CONTROL_CREATE_INFO_EXT
13101     Возвращает "VkPipelineViewportDepthClipControlCreateInfoEXT"
13102   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVE_TOPOLOGY_LIST_RESTART_FEATURES_EXT
13103     Возвращает "VkPhysicalDevicePrimitiveTopologyListRestartFeaturesEXT"
13104   Ветка препроцессора — #ifdef VK_USE_PLATFORM_FUCHSIA
13105     Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_ZIRCON_HANDLE_INFO_FUCHSIA
13106       Возвращает "VkImportMemoryZirconHandleInfoFUCHSIA"
13107     Ветка VK_STRUCTURE_TYPE_MEMORY_ZIRCON_HANDLE_PROPERTIES_FUCHSIA
13108       Возвращает "VkMemoryZirconHandlePropertiesFUCHSIA"
13109     Ветка VK_STRUCTURE_TYPE_MEMORY_GET_ZIRCON_HANDLE_INFO_FUCHSIA
13110       Возвращает "VkMemoryGetZirconHandleInfoFUCHSIA"
13111     Ветка VK_STRUCTURE_TYPE_IMPORT_SEMAPHORE_ZIRCON_HANDLE_INFO_FUCHSIA
13112       Возвращает "VkImportSemaphoreZirconHandleInfoFUCHSIA"
13113     Ветка VK_STRUCTURE_TYPE_SEMAPHORE_GET_ZIRCON_HANDLE_INFO_FUCHSIA
13114       Возвращает "VkSemaphoreGetZirconHandleInfoFUCHSIA"
13115     Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_CREATE_INFO_FUCHSIA
13116       Возвращает "VkBufferCollectionCreateInfoFUCHSIA"
13117     Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_BUFFER_COLLECTION_FUCHSIA
13118       Возвращает "VkImportMemoryBufferCollectionFUCHSIA"
13119     Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_IMAGE_CREATE_INFO_FUCHSIA
13120       Возвращает "VkBufferCollectionImageCreateInfoFUCHSIA"
13121     Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_CONSTRAINTS_INFO_FUCHSIA
13122       Возвращает "VkBufferCollectionConstraintsInfoFUCHSIA"
13123     Ветка VK_STRUCTURE_TYPE_BUFFER_CONSTRAINTS_INFO_FUCHSIA
13124       Возвращает "VkBufferConstraintsInfoFUCHSIA"
13125     Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_BUFFER_CREATE_INFO_FUCHSIA
13126       Возвращает "VkBufferCollectionBufferCreateInfoFUCHSIA"
13127     Ветка VK_STRUCTURE_TYPE_SYSMEM_COLOR_SPACE_FUCHSIA
13128       Возвращает "VkSysmemColorSpaceFUCHSIA"
13129     Ветка VK_STRUCTURE_TYPE_BUFFER_COLLECTION_PROPERTIES_FUCHSIA
13130       Возвращает "VkBufferCollectionPropertiesFUCHSIA"
13131     Ветка VK_STRUCTURE_TYPE_IMAGE_FORMAT_CONSTRAINTS_INFO_FUCHSIA
13132       Возвращает "VkImageFormatConstraintsInfoFUCHSIA"
13133     Ветка VK_STRUCTURE_TYPE_IMAGE_CONSTRAINTS_INFO_FUCHSIA
13134       Возвращает "VkImageConstraintsInfoFUCHSIA"
13136   Ветка VK_STRUCTURE_TYPE_SUBPASS_SHADING_PIPELINE_CREATE_INFO_HUAWEI
13137     Возвращает "VkSubpassShadingPipelineCreateInfoHUAWEI"
13138   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_FEATURES_HUAWEI
13139     Возвращает "VkPhysicalDeviceSubpassShadingFeaturesHUAWEI"
13140   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_SHADING_PROPERTIES_HUAWEI
13141     Возвращает "VkPhysicalDeviceSubpassShadingPropertiesHUAWEI"
13142   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_INVOCATION_MASK_FEATURES_HUAWEI
13143     Возвращает "VkPhysicalDeviceInvocationMaskFeaturesHUAWEI"
13144   Ветка VK_STRUCTURE_TYPE_MEMORY_GET_REMOTE_ADDRESS_INFO_NV
13145     Возвращает "VkMemoryGetRemoteAddressInfoNV"
13146   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_RDMA_FEATURES_NV
13147     Возвращает "VkPhysicalDeviceExternalMemoryRDMAFeaturesNV"
13148   Ветка VK_STRUCTURE_TYPE_PIPELINE_PROPERTIES_IDENTIFIER_EXT
13149     Возвращает "VkPipelinePropertiesIdentifierEXT"
13150   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_PROPERTIES_FEATURES_EXT
13151     Возвращает "VkPhysicalDevicePipelinePropertiesFeaturesEXT"
13152   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAME_BOUNDARY_FEATURES_EXT
13153     Возвращает "VkPhysicalDeviceFrameBoundaryFeaturesEXT"
13154   Ветка VK_STRUCTURE_TYPE_FRAME_BOUNDARY_EXT
13155     Возвращает "VkFrameBoundaryEXT"
13156   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_FEATURES_EXT
13157     Возвращает "VkPhysicalDeviceMultisampledRenderToSingleSampledFeaturesEXT"
13158   Ветка VK_STRUCTURE_TYPE_SUBPASS_RESOLVE_PERFORMANCE_QUERY_EXT
13159     Возвращает "VkSubpassResolvePerformanceQueryEXT"
13160   Ветка VK_STRUCTURE_TYPE_MULTISAMPLED_RENDER_TO_SINGLE_SAMPLED_INFO_EXT
13161     Возвращает "VkMultisampledRenderToSingleSampledInfoEXT"
13162   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_2_FEATURES_EXT
13163     Возвращает "VkPhysicalDeviceExtendedDynamicState2FeaturesEXT"
13164   Ветка препроцессора — #ifdef VK_USE_PLATFORM_SCREEN_QNX
13165     Ветка VK_STRUCTURE_TYPE_SCREEN_SURFACE_CREATE_INFO_QNX
13166       Возвращает "VkScreenSurfaceCreateInfoQNX"
13168   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COLOR_WRITE_ENABLE_FEATURES_EXT
13169     Возвращает "VkPhysicalDeviceColorWriteEnableFeaturesEXT"
13170   Ветка VK_STRUCTURE_TYPE_PIPELINE_COLOR_WRITE_CREATE_INFO_EXT
13171     Возвращает "VkPipelineColorWriteCreateInfoEXT"
13172   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRIMITIVES_GENERATED_QUERY_FEATURES_EXT
13173     Возвращает "VkPhysicalDevicePrimitivesGeneratedQueryFeaturesEXT"
13174   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VIDEO_ENCODE_RGB_CONVERSION_FEATURES_VALVE
13175     Возвращает "VkPhysicalDeviceVideoEncodeRgbConversionFeaturesVALVE"
13176   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_RGB_CONVERSION_CAPABILITIES_VALVE
13177     Возвращает "VkVideoEncodeRgbConversionCapabilitiesVALVE"
13178   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_PROFILE_RGB_CONVERSION_INFO_VALVE
13179     Возвращает "VkVideoEncodeProfileRgbConversionInfoVALVE"
13180   Ветка VK_STRUCTURE_TYPE_VIDEO_ENCODE_SESSION_RGB_CONVERSION_CREATE_INFO_VALVE
13181     Возвращает "VkVideoEncodeSessionRgbConversionCreateInfoVALVE"
13182   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_VIEW_MIN_LOD_FEATURES_EXT
13183     Возвращает "VkPhysicalDeviceImageViewMinLodFeaturesEXT"
13184   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_MIN_LOD_CREATE_INFO_EXT
13185     Возвращает "VkImageViewMinLodCreateInfoEXT"
13186   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_FEATURES_EXT
13187     Возвращает "VkPhysicalDeviceMultiDrawFeaturesEXT"
13188   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTI_DRAW_PROPERTIES_EXT
13189     Возвращает "VkPhysicalDeviceMultiDrawPropertiesEXT"
13190   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_2D_VIEW_OF_3D_FEATURES_EXT
13191     Возвращает "VkPhysicalDeviceImage2DViewOf3DFeaturesEXT"
13192   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_FEATURES_EXT
13193     Возвращает "VkPhysicalDeviceShaderTileImageFeaturesEXT"
13194   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_TILE_IMAGE_PROPERTIES_EXT
13195     Возвращает "VkPhysicalDeviceShaderTileImagePropertiesEXT"
13196   Ветка VK_STRUCTURE_TYPE_MICROMAP_BUILD_INFO_EXT
13197     Возвращает "VkMicromapBuildInfoEXT"
13198   Ветка VK_STRUCTURE_TYPE_MICROMAP_CREATE_INFO_EXT
13199     Возвращает "VkMicromapCreateInfoEXT"
13200   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_FEATURES_EXT
13201     Возвращает "VkPhysicalDeviceOpacityMicromapFeaturesEXT"
13202   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPACITY_MICROMAP_PROPERTIES_EXT
13203     Возвращает "VkPhysicalDeviceOpacityMicromapPropertiesEXT"
13204   Ветка VK_STRUCTURE_TYPE_MICROMAP_VERSION_INFO_EXT
13205     Возвращает "VkMicromapVersionInfoEXT"
13206   Ветка VK_STRUCTURE_TYPE_COPY_MICROMAP_TO_MEMORY_INFO_EXT
13207     Возвращает "VkCopyMicromapToMemoryInfoEXT"
13208   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_MICROMAP_INFO_EXT
13209     Возвращает "VkCopyMemoryToMicromapInfoEXT"
13210   Ветка VK_STRUCTURE_TYPE_COPY_MICROMAP_INFO_EXT
13211     Возвращает "VkCopyMicromapInfoEXT"
13212   Ветка VK_STRUCTURE_TYPE_MICROMAP_BUILD_SIZES_INFO_EXT
13213     Возвращает "VkMicromapBuildSizesInfoEXT"
13214   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_OPACITY_MICROMAP_EXT
13215     Возвращает "VkAccelerationStructureTrianglesOpacityMicromapEXT"
13216   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
13217     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_FEATURES_NV
13218       Возвращает "VkPhysicalDeviceDisplacementMicromapFeaturesNV"
13219     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DISPLACEMENT_MICROMAP_PROPERTIES_NV
13220       Возвращает "VkPhysicalDeviceDisplacementMicromapPropertiesNV"
13221     Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_TRIANGLES_DISPLACEMENT_MICROMAP_NV
13222       Возвращает "VkAccelerationStructureTrianglesDisplacementMicromapNV"
13224   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_FEATURES_HUAWEI
13225     Возвращает "VkPhysicalDeviceClusterCullingShaderFeaturesHUAWEI"
13226   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_PROPERTIES_HUAWEI
13227     Возвращает "VkPhysicalDeviceClusterCullingShaderPropertiesHUAWEI"
13228   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_CULLING_SHADER_VRS_FEATURES_HUAWEI
13229     Возвращает "VkPhysicalDeviceClusterCullingShaderVrsFeaturesHUAWEI"
13230   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_BORDER_COLOR_SWIZZLE_FEATURES_EXT
13231     Возвращает "VkPhysicalDeviceBorderColorSwizzleFeaturesEXT"
13232   Ветка VK_STRUCTURE_TYPE_SAMPLER_BORDER_COLOR_COMPONENT_MAPPING_CREATE_INFO_EXT
13233     Возвращает "VkSamplerBorderColorComponentMappingCreateInfoEXT"
13234   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PAGEABLE_DEVICE_LOCAL_MEMORY_FEATURES_EXT
13235     Возвращает "VkPhysicalDevicePageableDeviceLocalMemoryFeaturesEXT"
13236   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_PROPERTIES_ARM
13237     Возвращает "VkPhysicalDeviceShaderCorePropertiesARM"
13238   Ветка VK_STRUCTURE_TYPE_DEVICE_QUEUE_SHADER_CORE_CONTROL_CREATE_INFO_ARM
13239     Возвращает "VkDeviceQueueShaderCoreControlCreateInfoARM"
13240   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_FEATURES_ARM
13241     Возвращает "VkPhysicalDeviceSchedulingControlsFeaturesARM"
13242   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SCHEDULING_CONTROLS_PROPERTIES_ARM
13243     Возвращает "VkPhysicalDeviceSchedulingControlsPropertiesARM"
13244   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_SLICED_VIEW_OF_3D_FEATURES_EXT
13245     Возвращает "VkPhysicalDeviceImageSlicedViewOf3DFeaturesEXT"
13246   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_SLICED_CREATE_INFO_EXT
13247     Возвращает "VkImageViewSlicedCreateInfoEXT"
13248   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_SET_HOST_MAPPING_FEATURES_VALVE
13249     Возвращает "VkPhysicalDeviceDescriptorSetHostMappingFeaturesVALVE"
13250   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_BINDING_REFERENCE_VALVE
13251     Возвращает "VkDescriptorSetBindingReferenceVALVE"
13252   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_SET_LAYOUT_HOST_MAPPING_INFO_VALVE
13253     Возвращает "VkDescriptorSetLayoutHostMappingInfoVALVE"
13254   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NON_SEAMLESS_CUBE_MAP_FEATURES_EXT
13255     Возвращает "VkPhysicalDeviceNonSeamlessCubeMapFeaturesEXT"
13256   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_FEATURES_ARM
13257     Возвращает "VkPhysicalDeviceRenderPassStripedFeaturesARM"
13258   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RENDER_PASS_STRIPED_PROPERTIES_ARM
13259     Возвращает "VkPhysicalDeviceRenderPassStripedPropertiesARM"
13260   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_INFO_ARM
13261     Возвращает "VkRenderPassStripeInfoARM"
13262   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_BEGIN_INFO_ARM
13263     Возвращает "VkRenderPassStripeBeginInfoARM"
13264   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_STRIPE_SUBMIT_INFO_ARM
13265     Возвращает "VkRenderPassStripeSubmitInfoARM"
13266   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_FEATURES_EXT
13267     Возвращает "VkPhysicalDeviceFragmentDensityMapOffsetFeaturesEXT"
13268   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_OFFSET_PROPERTIES_EXT
13269     Возвращает "VkPhysicalDeviceFragmentDensityMapOffsetPropertiesEXT"
13270   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_FRAGMENT_DENSITY_MAP_OFFSET_END_INFO_EXT
13271     Возвращает "VkRenderPassFragmentDensityMapOffsetEndInfoEXT"
13272   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COPY_MEMORY_INDIRECT_FEATURES_NV
13273     Возвращает "VkPhysicalDeviceCopyMemoryIndirectFeaturesNV"
13274   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_FEATURES_EXT
13275     Возвращает "VkPhysicalDeviceMemoryDecompressionFeaturesEXT"
13276   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MEMORY_DECOMPRESSION_PROPERTIES_EXT
13277     Возвращает "VkPhysicalDeviceMemoryDecompressionPropertiesEXT"
13278   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_COMPUTE_FEATURES_NV
13279     Возвращает "VkPhysicalDeviceDeviceGeneratedCommandsComputeFeaturesNV"
13280   Ветка VK_STRUCTURE_TYPE_COMPUTE_PIPELINE_INDIRECT_BUFFER_INFO_NV
13281     Возвращает "VkComputePipelineIndirectBufferInfoNV"
13282   Ветка VK_STRUCTURE_TYPE_PIPELINE_INDIRECT_DEVICE_ADDRESS_INFO_NV
13283     Возвращает "VkPipelineIndirectDeviceAddressInfoNV"
13284   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_LINEAR_SWEPT_SPHERES_FEATURES_NV
13285     Возвращает "VkPhysicalDeviceRayTracingLinearSweptSpheresFeaturesNV"
13286   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_LINEAR_SWEPT_SPHERES_DATA_NV
13287     Возвращает "VkAccelerationStructureGeometryLinearSweptSpheresDataNV"
13288   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_SPHERES_DATA_NV
13289     Возвращает "VkAccelerationStructureGeometrySpheresDataNV"
13290   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LINEAR_COLOR_ATTACHMENT_FEATURES_NV
13291     Возвращает "VkPhysicalDeviceLinearColorAttachmentFeaturesNV"
13292   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_COMPRESSION_CONTROL_SWAPCHAIN_FEATURES_EXT
13293     Возвращает "VkPhysicalDeviceImageCompressionControlSwapchainFeaturesEXT"
13294   Ветка VK_STRUCTURE_TYPE_IMAGE_VIEW_SAMPLE_WEIGHT_CREATE_INFO_QCOM
13295     Возвращает "VkImageViewSampleWeightCreateInfoQCOM"
13296   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_FEATURES_QCOM
13297     Возвращает "VkPhysicalDeviceImageProcessingFeaturesQCOM"
13298   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_PROPERTIES_QCOM
13299     Возвращает "VkPhysicalDeviceImageProcessingPropertiesQCOM"
13300   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_FEATURES_EXT
13301     Возвращает "VkPhysicalDeviceNestedCommandBufferFeaturesEXT"
13302   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_NESTED_COMMAND_BUFFER_PROPERTIES_EXT
13303     Возвращает "VkPhysicalDeviceNestedCommandBufferPropertiesEXT"
13304   Ветка препроцессора — #ifdef VK_USE_PLATFORM_OHOS
13305     Ветка VK_STRUCTURE_TYPE_NATIVE_BUFFER_USAGE_OHOS
13306       Возвращает "VkNativeBufferUsageOHOS"
13307     Ветка VK_STRUCTURE_TYPE_NATIVE_BUFFER_PROPERTIES_OHOS
13308       Возвращает "VkNativeBufferPropertiesOHOS"
13309     Ветка VK_STRUCTURE_TYPE_NATIVE_BUFFER_FORMAT_PROPERTIES_OHOS
13310       Возвращает "VkNativeBufferFormatPropertiesOHOS"
13311     Ветка VK_STRUCTURE_TYPE_IMPORT_NATIVE_BUFFER_INFO_OHOS
13312       Возвращает "VkImportNativeBufferInfoOHOS"
13313     Ветка VK_STRUCTURE_TYPE_MEMORY_GET_NATIVE_BUFFER_INFO_OHOS
13314       Возвращает "VkMemoryGetNativeBufferInfoOHOS"
13315     Ветка VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_OHOS
13316       Возвращает "VkExternalFormatOHOS"
13318   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_ACQUIRE_UNMODIFIED_EXT
13319     Возвращает "VkExternalMemoryAcquireUnmodifiedEXT"
13320   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_FEATURES_EXT
13321     Возвращает "VkPhysicalDeviceExtendedDynamicState3FeaturesEXT"
13322   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_DYNAMIC_STATE_3_PROPERTIES_EXT
13323     Возвращает "VkPhysicalDeviceExtendedDynamicState3PropertiesEXT"
13324   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SUBPASS_MERGE_FEEDBACK_FEATURES_EXT
13325     Возвращает "VkPhysicalDeviceSubpassMergeFeedbackFeaturesEXT"
13326   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATION_CONTROL_EXT
13327     Возвращает "VkRenderPassCreationControlEXT"
13328   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_CREATION_FEEDBACK_CREATE_INFO_EXT
13329     Возвращает "VkRenderPassCreationFeedbackCreateInfoEXT"
13330   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_SUBPASS_FEEDBACK_CREATE_INFO_EXT
13331     Возвращает "VkRenderPassSubpassFeedbackCreateInfoEXT"
13332   Ветка VK_STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_INFO_LUNARG
13333     Возвращает "VkDirectDriverLoadingInfoLUNARG"
13334   Ветка VK_STRUCTURE_TYPE_DIRECT_DRIVER_LOADING_LIST_LUNARG
13335     Возвращает "VkDirectDriverLoadingListLUNARG"
13336   Ветка VK_STRUCTURE_TYPE_TENSOR_DESCRIPTION_ARM
13337     Возвращает "VkTensorDescriptionARM"
13338   Ветка VK_STRUCTURE_TYPE_TENSOR_CREATE_INFO_ARM
13339     Возвращает "VkTensorCreateInfoARM"
13340   Ветка VK_STRUCTURE_TYPE_TENSOR_MEMORY_REQUIREMENTS_INFO_ARM
13341     Возвращает "VkTensorMemoryRequirementsInfoARM"
13342   Ветка VK_STRUCTURE_TYPE_BIND_TENSOR_MEMORY_INFO_ARM
13343     Возвращает "VkBindTensorMemoryInfoARM"
13344   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_TENSOR_ARM
13345     Возвращает "VkWriteDescriptorSetTensorARM"
13346   Ветка VK_STRUCTURE_TYPE_TENSOR_FORMAT_PROPERTIES_ARM
13347     Возвращает "VkTensorFormatPropertiesARM"
13348   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_PROPERTIES_ARM
13349     Возвращает "VkPhysicalDeviceTensorPropertiesARM"
13350   Ветка VK_STRUCTURE_TYPE_TENSOR_MEMORY_BARRIER_ARM
13351     Возвращает "VkTensorMemoryBarrierARM"
13352   Ветка VK_STRUCTURE_TYPE_TENSOR_DEPENDENCY_INFO_ARM
13353     Возвращает "VkTensorDependencyInfoARM"
13354   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TENSOR_FEATURES_ARM
13355     Возвращает "VkPhysicalDeviceTensorFeaturesARM"
13356   Ветка VK_STRUCTURE_TYPE_DEVICE_TENSOR_MEMORY_REQUIREMENTS_ARM
13357     Возвращает "VkDeviceTensorMemoryRequirementsARM"
13358   Ветка VK_STRUCTURE_TYPE_TENSOR_COPY_ARM
13359     Возвращает "VkTensorCopyARM"
13360   Ветка VK_STRUCTURE_TYPE_COPY_TENSOR_INFO_ARM
13361     Возвращает "VkCopyTensorInfoARM"
13362   Ветка VK_STRUCTURE_TYPE_MEMORY_DEDICATED_ALLOCATE_INFO_TENSOR_ARM
13363     Возвращает "VkMemoryDedicatedAllocateInfoTensorARM"
13364   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_TENSOR_INFO_ARM
13365     Возвращает "VkPhysicalDeviceExternalTensorInfoARM"
13366   Ветка VK_STRUCTURE_TYPE_EXTERNAL_TENSOR_PROPERTIES_ARM
13367     Возвращает "VkExternalTensorPropertiesARM"
13368   Ветка VK_STRUCTURE_TYPE_EXTERNAL_MEMORY_TENSOR_CREATE_INFO_ARM
13369     Возвращает "VkExternalMemoryTensorCreateInfoARM"
13370   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_FEATURES_ARM
13371     Возвращает "VkPhysicalDeviceDescriptorBufferTensorFeaturesARM"
13372   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_BUFFER_TENSOR_PROPERTIES_ARM
13373     Возвращает "VkPhysicalDeviceDescriptorBufferTensorPropertiesARM"
13374   Ветка VK_STRUCTURE_TYPE_DESCRIPTOR_GET_TENSOR_INFO_ARM
13375     Возвращает "VkDescriptorGetTensorInfoARM"
13376   Ветка VK_STRUCTURE_TYPE_TENSOR_CAPTURE_DESCRIPTOR_DATA_INFO_ARM
13377     Возвращает "VkTensorCaptureDescriptorDataInfoARM"
13378   Ветка VK_STRUCTURE_TYPE_TENSOR_VIEW_CAPTURE_DESCRIPTOR_DATA_INFO_ARM
13379     Возвращает "VkTensorViewCaptureDescriptorDataInfoARM"
13380   Ветка VK_STRUCTURE_TYPE_FRAME_BOUNDARY_TENSORS_ARM
13381     Возвращает "VkFrameBoundaryTensorsARM"
13382   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_FEATURES_EXT
13383     Возвращает "VkPhysicalDeviceShaderModuleIdentifierFeaturesEXT"
13384   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_MODULE_IDENTIFIER_PROPERTIES_EXT
13385     Возвращает "VkPhysicalDeviceShaderModuleIdentifierPropertiesEXT"
13386   Ветка VK_STRUCTURE_TYPE_PIPELINE_SHADER_STAGE_MODULE_IDENTIFIER_CREATE_INFO_EXT
13387     Возвращает "VkPipelineShaderStageModuleIdentifierCreateInfoEXT"
13388   Ветка VK_STRUCTURE_TYPE_SHADER_MODULE_IDENTIFIER_EXT
13389     Возвращает "VkShaderModuleIdentifierEXT"
13390   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_FEATURES_NV
13391     Возвращает "VkPhysicalDeviceOpticalFlowFeaturesNV"
13392   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_OPTICAL_FLOW_PROPERTIES_NV
13393     Возвращает "VkPhysicalDeviceOpticalFlowPropertiesNV"
13394   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_INFO_NV
13395     Возвращает "VkOpticalFlowImageFormatInfoNV"
13396   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_IMAGE_FORMAT_PROPERTIES_NV
13397     Возвращает "VkOpticalFlowImageFormatPropertiesNV"
13398   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_INFO_NV
13399     Возвращает "VkOpticalFlowSessionCreateInfoNV"
13400   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_SESSION_CREATE_PRIVATE_DATA_INFO_NV
13401     Возвращает "VkOpticalFlowSessionCreatePrivateDataInfoNV"
13402   Ветка VK_STRUCTURE_TYPE_OPTICAL_FLOW_EXECUTE_INFO_NV
13403     Возвращает "VkOpticalFlowExecuteInfoNV"
13404   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_DITHERING_FEATURES_EXT
13405     Возвращает "VkPhysicalDeviceLegacyDitheringFeaturesEXT"
13406   Ветка препроцессора — #ifdef VK_USE_PLATFORM_ANDROID_KHR
13407     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_FEATURES_ANDROID
13408       Возвращает "VkPhysicalDeviceExternalFormatResolveFeaturesANDROID"
13409     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_FORMAT_RESOLVE_PROPERTIES_ANDROID
13410       Возвращает "VkPhysicalDeviceExternalFormatResolvePropertiesANDROID"
13411     Ветка VK_STRUCTURE_TYPE_ANDROID_HARDWARE_BUFFER_FORMAT_RESOLVE_PROPERTIES_ANDROID
13412       Возвращает "VkAndroidHardwareBufferFormatResolvePropertiesANDROID"
13414   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ANTI_LAG_FEATURES_AMD
13415     Возвращает "VkPhysicalDeviceAntiLagFeaturesAMD"
13416   Ветка VK_STRUCTURE_TYPE_ANTI_LAG_PRESENTATION_INFO_AMD
13417     Возвращает "VkAntiLagPresentationInfoAMD"
13418   Ветка VK_STRUCTURE_TYPE_ANTI_LAG_DATA_AMD
13419     Возвращает "VkAntiLagDataAMD"
13420   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
13421     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DENSE_GEOMETRY_FORMAT_FEATURES_AMDX
13422       Возвращает "VkPhysicalDeviceDenseGeometryFormatFeaturesAMDX"
13423     Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DENSE_GEOMETRY_FORMAT_TRIANGLES_DATA_AMDX
13424       Возвращает "VkAccelerationStructureDenseGeometryFormatTrianglesDataAMDX"
13426   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_FEATURES_EXT
13427     Возвращает "VkPhysicalDeviceShaderObjectFeaturesEXT"
13428   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_OBJECT_PROPERTIES_EXT
13429     Возвращает "VkPhysicalDeviceShaderObjectPropertiesEXT"
13430   Ветка VK_STRUCTURE_TYPE_SHADER_CREATE_INFO_EXT
13431     Возвращает "VkShaderCreateInfoEXT"
13432   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_PROPERTIES_FEATURES_QCOM
13433     Возвращает "VkPhysicalDeviceTilePropertiesFeaturesQCOM"
13434   Ветка VK_STRUCTURE_TYPE_TILE_PROPERTIES_QCOM
13435     Возвращает "VkTilePropertiesQCOM"
13436   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_AMIGO_PROFILING_FEATURES_SEC
13437     Возвращает "VkPhysicalDeviceAmigoProfilingFeaturesSEC"
13438   Ветка VK_STRUCTURE_TYPE_AMIGO_PROFILING_SUBMIT_INFO_SEC
13439     Возвращает "VkAmigoProfilingSubmitInfoSEC"
13440   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_VIEWPORTS_FEATURES_QCOM
13441     Возвращает "VkPhysicalDeviceMultiviewPerViewViewportsFeaturesQCOM"
13442   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_NV
13443     Возвращает "VkPhysicalDeviceRayTracingInvocationReorderPropertiesNV"
13444   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_NV
13445     Возвращает "VkPhysicalDeviceRayTracingInvocationReorderFeaturesNV"
13446   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_PROPERTIES_NV
13447     Возвращает "VkPhysicalDeviceCooperativeVectorPropertiesNV"
13448   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_VECTOR_FEATURES_NV
13449     Возвращает "VkPhysicalDeviceCooperativeVectorFeaturesNV"
13450   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_VECTOR_PROPERTIES_NV
13451     Возвращает "VkCooperativeVectorPropertiesNV"
13452   Ветка VK_STRUCTURE_TYPE_CONVERT_COOPERATIVE_VECTOR_MATRIX_INFO_NV
13453     Возвращает "VkConvertCooperativeVectorMatrixInfoNV"
13454   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_FEATURES_NV
13455     Возвращает "VkPhysicalDeviceExtendedSparseAddressSpaceFeaturesNV"
13456   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTENDED_SPARSE_ADDRESS_SPACE_PROPERTIES_NV
13457     Возвращает "VkPhysicalDeviceExtendedSparseAddressSpacePropertiesNV"
13458   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_FEATURES_EXT
13459     Возвращает "VkPhysicalDeviceLegacyVertexAttributesFeaturesEXT"
13460   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LEGACY_VERTEX_ATTRIBUTES_PROPERTIES_EXT
13461     Возвращает "VkPhysicalDeviceLegacyVertexAttributesPropertiesEXT"
13462   Ветка VK_STRUCTURE_TYPE_LAYER_SETTINGS_CREATE_INFO_EXT
13463     Возвращает "VkLayerSettingsCreateInfoEXT"
13464   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_FEATURES_ARM
13465     Возвращает "VkPhysicalDeviceShaderCoreBuiltinsFeaturesARM"
13466   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_CORE_BUILTINS_PROPERTIES_ARM
13467     Возвращает "VkPhysicalDeviceShaderCoreBuiltinsPropertiesARM"
13468   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_LIBRARY_GROUP_HANDLES_FEATURES_EXT
13469     Возвращает "VkPhysicalDevicePipelineLibraryGroupHandlesFeaturesEXT"
13470   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DYNAMIC_RENDERING_UNUSED_ATTACHMENTS_FEATURES_EXT
13471     Возвращает "VkPhysicalDeviceDynamicRenderingUnusedAttachmentsFeaturesEXT"
13472   Ветка VK_STRUCTURE_TYPE_LATENCY_SLEEP_MODE_INFO_NV
13473     Возвращает "VkLatencySleepModeInfoNV"
13474   Ветка VK_STRUCTURE_TYPE_LATENCY_SLEEP_INFO_NV
13475     Возвращает "VkLatencySleepInfoNV"
13476   Ветка VK_STRUCTURE_TYPE_SET_LATENCY_MARKER_INFO_NV
13477     Возвращает "VkSetLatencyMarkerInfoNV"
13478   Ветка VK_STRUCTURE_TYPE_LATENCY_TIMINGS_FRAME_REPORT_NV
13479     Возвращает "VkLatencyTimingsFrameReportNV"
13480   Ветка VK_STRUCTURE_TYPE_GET_LATENCY_MARKER_INFO_NV
13481     Возвращает "VkGetLatencyMarkerInfoNV"
13482   Ветка VK_STRUCTURE_TYPE_LATENCY_SUBMISSION_PRESENT_ID_NV
13483     Возвращает "VkLatencySubmissionPresentIdNV"
13484   Ветка VK_STRUCTURE_TYPE_SWAPCHAIN_LATENCY_CREATE_INFO_NV
13485     Возвращает "VkSwapchainLatencyCreateInfoNV"
13486   Ветка VK_STRUCTURE_TYPE_OUT_OF_BAND_QUEUE_TYPE_INFO_NV
13487     Возвращает "VkOutOfBandQueueTypeInfoNV"
13488   Ветка VK_STRUCTURE_TYPE_LATENCY_SURFACE_CAPABILITIES_NV
13489     Возвращает "VkLatencySurfaceCapabilitiesNV"
13490   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_FEATURES_ARM
13491     Возвращает "VkPhysicalDeviceDataGraphFeaturesARM"
13492   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_ARM
13493     Возвращает "VkDataGraphPipelineConstantARM"
13494   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_RESOURCE_INFO_ARM
13495     Возвращает "VkDataGraphPipelineResourceInfoARM"
13496   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_COMPILER_CONTROL_CREATE_INFO_ARM
13497     Возвращает "VkDataGraphPipelineCompilerControlCreateInfoARM"
13498   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CREATE_INFO_ARM
13499     Возвращает "VkDataGraphPipelineCreateInfoARM"
13500   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SHADER_MODULE_CREATE_INFO_ARM
13501     Возвращает "VkDataGraphPipelineShaderModuleCreateInfoARM"
13502   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_CREATE_INFO_ARM
13503     Возвращает "VkDataGraphPipelineSessionCreateInfoARM"
13504   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENTS_INFO_ARM
13505     Возвращает "VkDataGraphPipelineSessionBindPointRequirementsInfoARM"
13506   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_BIND_POINT_REQUIREMENT_ARM
13507     Возвращает "VkDataGraphPipelineSessionBindPointRequirementARM"
13508   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_SESSION_MEMORY_REQUIREMENTS_INFO_ARM
13509     Возвращает "VkDataGraphPipelineSessionMemoryRequirementsInfoARM"
13510   Ветка VK_STRUCTURE_TYPE_BIND_DATA_GRAPH_PIPELINE_SESSION_MEMORY_INFO_ARM
13511     Возвращает "VkBindDataGraphPipelineSessionMemoryInfoARM"
13512   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_INFO_ARM
13513     Возвращает "VkDataGraphPipelineInfoARM"
13514   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_PROPERTY_QUERY_RESULT_ARM
13515     Возвращает "VkDataGraphPipelinePropertyQueryResultARM"
13516   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_IDENTIFIER_CREATE_INFO_ARM
13517     Возвращает "VkDataGraphPipelineIdentifierCreateInfoARM"
13518   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_DISPATCH_INFO_ARM
13519     Возвращает "VkDataGraphPipelineDispatchInfoARM"
13520   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROPERTIES_ARM
13521     Возвращает "VkQueueFamilyDataGraphPropertiesARM"
13522   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PROCESSING_ENGINE_CREATE_INFO_ARM
13523     Возвращает "VkDataGraphProcessingEngineCreateInfoARM"
13524   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_INFO_ARM
13525     Возвращает "VkPhysicalDeviceQueueFamilyDataGraphProcessingEngineInfoARM"
13526   Ветка VK_STRUCTURE_TYPE_QUEUE_FAMILY_DATA_GRAPH_PROCESSING_ENGINE_PROPERTIES_ARM
13527     Возвращает "VkQueueFamilyDataGraphProcessingEnginePropertiesARM"
13528   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_CONSTANT_TENSOR_SEMI_STRUCTURED_SPARSITY_INFO_ARM
13529     Возвращает "VkDataGraphPipelineConstantTensorSemiStructuredSparsityInfoARM"
13530   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MULTIVIEW_PER_VIEW_RENDER_AREAS_FEATURES_QCOM
13531     Возвращает "VkPhysicalDeviceMultiviewPerViewRenderAreasFeaturesQCOM"
13532   Ветка VK_STRUCTURE_TYPE_MULTIVIEW_PER_VIEW_RENDER_AREAS_RENDER_PASS_BEGIN_INFO_QCOM
13533     Возвращает "VkMultiviewPerViewRenderAreasRenderPassBeginInfoQCOM"
13534   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PER_STAGE_DESCRIPTOR_SET_FEATURES_NV
13535     Возвращает "VkPhysicalDevicePerStageDescriptorSetFeaturesNV"
13536   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_FEATURES_QCOM
13537     Возвращает "VkPhysicalDeviceImageProcessing2FeaturesQCOM"
13538   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_PROCESSING_2_PROPERTIES_QCOM
13539     Возвращает "VkPhysicalDeviceImageProcessing2PropertiesQCOM"
13540   Ветка VK_STRUCTURE_TYPE_SAMPLER_BLOCK_MATCH_WINDOW_CREATE_INFO_QCOM
13541     Возвращает "VkSamplerBlockMatchWindowCreateInfoQCOM"
13542   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_WEIGHTS_FEATURES_QCOM
13543     Возвращает "VkPhysicalDeviceCubicWeightsFeaturesQCOM"
13544   Ветка VK_STRUCTURE_TYPE_SAMPLER_CUBIC_WEIGHTS_CREATE_INFO_QCOM
13545     Возвращает "VkSamplerCubicWeightsCreateInfoQCOM"
13546   Ветка VK_STRUCTURE_TYPE_BLIT_IMAGE_CUBIC_WEIGHTS_INFO_QCOM
13547     Возвращает "VkBlitImageCubicWeightsInfoQCOM"
13548   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_YCBCR_DEGAMMA_FEATURES_QCOM
13549     Возвращает "VkPhysicalDeviceYcbcrDegammaFeaturesQCOM"
13550   Ветка VK_STRUCTURE_TYPE_SAMPLER_YCBCR_CONVERSION_YCBCR_DEGAMMA_CREATE_INFO_QCOM
13551     Возвращает "VkSamplerYcbcrConversionYcbcrDegammaCreateInfoQCOM"
13552   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUBIC_CLAMP_FEATURES_QCOM
13553     Возвращает "VkPhysicalDeviceCubicClampFeaturesQCOM"
13554   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ATTACHMENT_FEEDBACK_LOOP_DYNAMIC_STATE_FEATURES_EXT
13555     Возвращает "VkPhysicalDeviceAttachmentFeedbackLoopDynamicStateFeaturesEXT"
13556   Ветка препроцессора — #ifdef VK_USE_PLATFORM_SCREEN_QNX
13557     Ветка VK_STRUCTURE_TYPE_SCREEN_BUFFER_PROPERTIES_QNX
13558       Возвращает "VkScreenBufferPropertiesQNX"
13559     Ветка VK_STRUCTURE_TYPE_SCREEN_BUFFER_FORMAT_PROPERTIES_QNX
13560       Возвращает "VkScreenBufferFormatPropertiesQNX"
13561     Ветка VK_STRUCTURE_TYPE_IMPORT_SCREEN_BUFFER_INFO_QNX
13562       Возвращает "VkImportScreenBufferInfoQNX"
13563     Ветка VK_STRUCTURE_TYPE_EXTERNAL_FORMAT_QNX
13564       Возвращает "VkExternalFormatQNX"
13565     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_MEMORY_SCREEN_BUFFER_FEATURES_QNX
13566       Возвращает "VkPhysicalDeviceExternalMemoryScreenBufferFeaturesQNX"
13568   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_LAYERED_DRIVER_PROPERTIES_MSFT
13569     Возвращает "VkPhysicalDeviceLayeredDriverPropertiesMSFT"
13570   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DESCRIPTOR_POOL_OVERALLOCATION_FEATURES_NV
13571     Возвращает "VkPhysicalDeviceDescriptorPoolOverallocationFeaturesNV"
13572   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_FEATURES_QCOM
13573     Возвращает "VkPhysicalDeviceTileMemoryHeapFeaturesQCOM"
13574   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_TILE_MEMORY_HEAP_PROPERTIES_QCOM
13575     Возвращает "VkPhysicalDeviceTileMemoryHeapPropertiesQCOM"
13576   Ветка VK_STRUCTURE_TYPE_TILE_MEMORY_REQUIREMENTS_QCOM
13577     Возвращает "VkTileMemoryRequirementsQCOM"
13578   Ветка VK_STRUCTURE_TYPE_TILE_MEMORY_BIND_INFO_QCOM
13579     Возвращает "VkTileMemoryBindInfoQCOM"
13580   Ветка VK_STRUCTURE_TYPE_TILE_MEMORY_SIZE_INFO_QCOM
13581     Возвращает "VkTileMemorySizeInfoQCOM"
13582   Ветка VK_STRUCTURE_TYPE_DECOMPRESS_MEMORY_INFO_EXT
13583     Возвращает "VkDecompressMemoryInfoEXT"
13584   Ветка VK_STRUCTURE_TYPE_DISPLAY_SURFACE_STEREO_CREATE_INFO_NV
13585     Возвращает "VkDisplaySurfaceStereoCreateInfoNV"
13586   Ветка VK_STRUCTURE_TYPE_DISPLAY_MODE_STEREO_PROPERTIES_NV
13587     Возвращает "VkDisplayModeStereoPropertiesNV"
13588   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAW_ACCESS_CHAINS_FEATURES_NV
13589     Возвращает "VkPhysicalDeviceRawAccessChainsFeaturesNV"
13590   Ветка VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DEVICE_CREATE_INFO_NV
13591     Возвращает "VkExternalComputeQueueDeviceCreateInfoNV"
13592   Ветка VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_CREATE_INFO_NV
13593     Возвращает "VkExternalComputeQueueCreateInfoNV"
13594   Ветка VK_STRUCTURE_TYPE_EXTERNAL_COMPUTE_QUEUE_DATA_PARAMS_NV
13595     Возвращает "VkExternalComputeQueueDataParamsNV"
13596   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_EXTERNAL_COMPUTE_QUEUE_PROPERTIES_NV
13597     Возвращает "VkPhysicalDeviceExternalComputeQueuePropertiesNV"
13598   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMMAND_BUFFER_INHERITANCE_FEATURES_NV
13599     Возвращает "VkPhysicalDeviceCommandBufferInheritanceFeaturesNV"
13600   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_ATOMIC_FLOAT16_VECTOR_FEATURES_NV
13601     Возвращает "VkPhysicalDeviceShaderAtomicFloat16VectorFeaturesNV"
13602   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_REPLICATED_COMPOSITES_FEATURES_EXT
13603     Возвращает "VkPhysicalDeviceShaderReplicatedCompositesFeaturesEXT"
13604   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_FLOAT8_FEATURES_EXT
13605     Возвращает "VkPhysicalDeviceShaderFloat8FeaturesEXT"
13606   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_VALIDATION_FEATURES_NV
13607     Возвращает "VkPhysicalDeviceRayTracingValidationFeaturesNV"
13608   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_FEATURES_NV
13609     Возвращает "VkPhysicalDeviceClusterAccelerationStructureFeaturesNV"
13610   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CLUSTER_ACCELERATION_STRUCTURE_PROPERTIES_NV
13611     Возвращает "VkPhysicalDeviceClusterAccelerationStructurePropertiesNV"
13612   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_CLUSTERS_BOTTOM_LEVEL_INPUT_NV
13613     Возвращает "VkClusterAccelerationStructureClustersBottomLevelInputNV"
13614   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_TRIANGLE_CLUSTER_INPUT_NV
13615     Возвращает "VkClusterAccelerationStructureTriangleClusterInputNV"
13616   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_MOVE_OBJECTS_INPUT_NV
13617     Возвращает "VkClusterAccelerationStructureMoveObjectsInputNV"
13618   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_INPUT_INFO_NV
13619     Возвращает "VkClusterAccelerationStructureInputInfoNV"
13620   Ветка VK_STRUCTURE_TYPE_CLUSTER_ACCELERATION_STRUCTURE_COMMANDS_INFO_NV
13621     Возвращает "VkClusterAccelerationStructureCommandsInfoNV"
13622   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_SIZES_INFO_KHR
13623     Возвращает "VkAccelerationStructureBuildSizesInfoKHR"
13624   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CLUSTER_ACCELERATION_STRUCTURE_CREATE_INFO_NV
13625     Возвращает "VkRayTracingPipelineClusterAccelerationStructureCreateInfoNV"
13626   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_FEATURES_NV
13627     Возвращает "VkPhysicalDevicePartitionedAccelerationStructureFeaturesNV"
13628   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PARTITIONED_ACCELERATION_STRUCTURE_PROPERTIES_NV
13629     Возвращает "VkPhysicalDevicePartitionedAccelerationStructurePropertiesNV"
13630   Ветка VK_STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_FLAGS_NV
13631     Возвращает "VkPartitionedAccelerationStructureFlagsNV"
13632   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_PARTITIONED_ACCELERATION_STRUCTURE_NV
13633     Возвращает "VkWriteDescriptorSetPartitionedAccelerationStructureNV"
13634   Ветка VK_STRUCTURE_TYPE_PARTITIONED_ACCELERATION_STRUCTURE_INSTANCES_INPUT_NV
13635     Возвращает "VkPartitionedAccelerationStructureInstancesInputNV"
13636   Ветка VK_STRUCTURE_TYPE_BUILD_PARTITIONED_ACCELERATION_STRUCTURE_INFO_NV
13637     Возвращает "VkBuildPartitionedAccelerationStructureInfoNV"
13638   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_FEATURES_EXT
13639     Возвращает "VkPhysicalDeviceDeviceGeneratedCommandsFeaturesEXT"
13640   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEVICE_GENERATED_COMMANDS_PROPERTIES_EXT
13641     Возвращает "VkPhysicalDeviceDeviceGeneratedCommandsPropertiesEXT"
13642   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_MEMORY_REQUIREMENTS_INFO_EXT
13643     Возвращает "VkGeneratedCommandsMemoryRequirementsInfoEXT"
13644   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_PIPELINE_INFO_EXT
13645     Возвращает "VkIndirectExecutionSetPipelineInfoEXT"
13646   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_LAYOUT_INFO_EXT
13647     Возвращает "VkIndirectExecutionSetShaderLayoutInfoEXT"
13648   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_SHADER_INFO_EXT
13649     Возвращает "VkIndirectExecutionSetShaderInfoEXT"
13650   Ветка VK_STRUCTURE_TYPE_INDIRECT_EXECUTION_SET_CREATE_INFO_EXT
13651     Возвращает "VkIndirectExecutionSetCreateInfoEXT"
13652   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_INFO_EXT
13653     Возвращает "VkGeneratedCommandsInfoEXT"
13654   Ветка VK_STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_PIPELINE_EXT
13655     Возвращает "VkWriteIndirectExecutionSetPipelineEXT"
13656   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_TOKEN_EXT
13657     Возвращает "VkIndirectCommandsLayoutTokenEXT"
13658   Ветка VK_STRUCTURE_TYPE_INDIRECT_COMMANDS_LAYOUT_CREATE_INFO_EXT
13659     Возвращает "VkIndirectCommandsLayoutCreateInfoEXT"
13660   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_PIPELINE_INFO_EXT
13661     Возвращает "VkGeneratedCommandsPipelineInfoEXT"
13662   Ветка VK_STRUCTURE_TYPE_GENERATED_COMMANDS_SHADER_INFO_EXT
13663     Возвращает "VkGeneratedCommandsShaderInfoEXT"
13664   Ветка VK_STRUCTURE_TYPE_WRITE_INDIRECT_EXECUTION_SET_SHADER_EXT
13665     Возвращает "VkWriteIndirectExecutionSetShaderEXT"
13666   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_FEATURES_MESA
13667     Возвращает "VkPhysicalDeviceImageAlignmentControlFeaturesMESA"
13668   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_IMAGE_ALIGNMENT_CONTROL_PROPERTIES_MESA
13669     Возвращает "VkPhysicalDeviceImageAlignmentControlPropertiesMESA"
13670   Ветка VK_STRUCTURE_TYPE_IMAGE_ALIGNMENT_CONTROL_CREATE_INFO_MESA
13671     Возвращает "VkImageAlignmentControlCreateInfoMESA"
13672   Ветка VK_STRUCTURE_TYPE_PUSH_CONSTANT_BANK_INFO_NV
13673     Возвращает "VkPushConstantBankInfoNV"
13674   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_FEATURES_NV
13675     Возвращает "VkPhysicalDevicePushConstantBankFeaturesNV"
13676   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PUSH_CONSTANT_BANK_PROPERTIES_NV
13677     Возвращает "VkPhysicalDevicePushConstantBankPropertiesNV"
13678   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_PROPERTIES_EXT
13679     Возвращает "VkPhysicalDeviceRayTracingInvocationReorderPropertiesEXT"
13680   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_INVOCATION_REORDER_FEATURES_EXT
13681     Возвращает "VkPhysicalDeviceRayTracingInvocationReorderFeaturesEXT"
13682   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DEPTH_CLAMP_CONTROL_FEATURES_EXT
13683     Возвращает "VkPhysicalDeviceDepthClampControlFeaturesEXT"
13684   Ветка VK_STRUCTURE_TYPE_PIPELINE_VIEWPORT_DEPTH_CLAMP_CONTROL_CREATE_INFO_EXT
13685     Возвращает "VkPipelineViewportDepthClampControlCreateInfoEXT"
13686   Ветка препроцессора — #ifdef VK_USE_PLATFORM_OHOS
13687     Ветка VK_STRUCTURE_TYPE_SURFACE_CREATE_INFO_OHOS
13688       Возвращает "VkSurfaceCreateInfoOHOS"
13690   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_HDR_VIVID_FEATURES_HUAWEI
13691     Возвращает "VkPhysicalDeviceHdrVividFeaturesHUAWEI"
13692   Ветка VK_STRUCTURE_TYPE_HDR_VIVID_DYNAMIC_METADATA_HUAWEI
13693     Возвращает "VkHdrVividDynamicMetadataHUAWEI"
13694   Ветка VK_STRUCTURE_TYPE_COOPERATIVE_MATRIX_FLEXIBLE_DIMENSIONS_PROPERTIES_NV
13695     Возвращает "VkCooperativeMatrixFlexibleDimensionsPropertiesNV"
13696   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_FEATURES_NV
13697     Возвращает "VkPhysicalDeviceCooperativeMatrix2FeaturesNV"
13698   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COOPERATIVE_MATRIX_2_PROPERTIES_NV
13699     Возвращает "VkPhysicalDeviceCooperativeMatrix2PropertiesNV"
13700   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_OPACITY_MICROMAP_FEATURES_ARM
13701     Возвращает "VkPhysicalDevicePipelineOpacityMicromapFeaturesARM"
13702   Ветка препроцессора — #ifdef VK_USE_PLATFORM_METAL_EXT
13703     Ветка VK_STRUCTURE_TYPE_IMPORT_MEMORY_METAL_HANDLE_INFO_EXT
13704       Возвращает "VkImportMemoryMetalHandleInfoEXT"
13705     Ветка VK_STRUCTURE_TYPE_MEMORY_METAL_HANDLE_PROPERTIES_EXT
13706       Возвращает "VkMemoryMetalHandlePropertiesEXT"
13707     Ветка VK_STRUCTURE_TYPE_MEMORY_GET_METAL_HANDLE_INFO_EXT
13708       Возвращает "VkMemoryGetMetalHandleInfoEXT"
13710   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_FEATURES_ARM
13711     Возвращает "VkPhysicalDevicePerformanceCountersByRegionFeaturesARM"
13712   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PERFORMANCE_COUNTERS_BY_REGION_PROPERTIES_ARM
13713     Возвращает "VkPhysicalDevicePerformanceCountersByRegionPropertiesARM"
13714   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_ARM
13715     Возвращает "VkPerformanceCounterARM"
13716   Ветка VK_STRUCTURE_TYPE_PERFORMANCE_COUNTER_DESCRIPTION_ARM
13717     Возвращает "VkPerformanceCounterDescriptionARM"
13718   Ветка VK_STRUCTURE_TYPE_RENDER_PASS_PERFORMANCE_COUNTERS_BY_REGION_BEGIN_INFO_ARM
13719     Возвращает "VkRenderPassPerformanceCountersByRegionBeginInfoARM"
13720   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_VERTEX_ATTRIBUTE_ROBUSTNESS_FEATURES_EXT
13721     Возвращает "VkPhysicalDeviceVertexAttributeRobustnessFeaturesEXT"
13722   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FORMAT_PACK_FEATURES_ARM
13723     Возвращает "VkPhysicalDeviceFormatPackFeaturesARM"
13724   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_FEATURES_VALVE
13725     Возвращает "VkPhysicalDeviceFragmentDensityMapLayeredFeaturesVALVE"
13726   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_FRAGMENT_DENSITY_MAP_LAYERED_PROPERTIES_VALVE
13727     Возвращает "VkPhysicalDeviceFragmentDensityMapLayeredPropertiesVALVE"
13728   Ветка VK_STRUCTURE_TYPE_PIPELINE_FRAGMENT_DENSITY_MAP_LAYERED_CREATE_INFO_VALVE
13729     Возвращает "VkPipelineFragmentDensityMapLayeredCreateInfoVALVE"
13730   Ветка препроцессора — #ifdef VK_ENABLE_BETA_EXTENSIONS
13731     Ветка VK_STRUCTURE_TYPE_SET_PRESENT_CONFIG_NV
13732       Возвращает "VkSetPresentConfigNV"
13733     Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PRESENT_METERING_FEATURES_NV
13734       Возвращает "VkPhysicalDevicePresentMeteringFeaturesNV"
13736   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ZERO_INITIALIZE_DEVICE_MEMORY_FEATURES_EXT
13737     Возвращает "VkPhysicalDeviceZeroInitializeDeviceMemoryFeaturesEXT"
13738   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_64_BIT_INDEXING_FEATURES_EXT
13739     Возвращает "VkPhysicalDeviceShader64BitIndexingFeaturesEXT"
13740   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_CUSTOM_RESOLVE_FEATURES_EXT
13741     Возвращает "VkPhysicalDeviceCustomResolveFeaturesEXT"
13742   Ветка VK_STRUCTURE_TYPE_BEGIN_CUSTOM_RESOLVE_INFO_EXT
13743     Возвращает "VkBeginCustomResolveInfoEXT"
13744   Ветка VK_STRUCTURE_TYPE_CUSTOM_RESOLVE_CREATE_INFO_EXT
13745     Возвращает "VkCustomResolveCreateInfoEXT"
13746   Ветка VK_STRUCTURE_TYPE_DATA_GRAPH_PIPELINE_BUILTIN_MODEL_CREATE_INFO_QCOM
13747     Возвращает "VkDataGraphPipelineBuiltinModelCreateInfoQCOM"
13748   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_DATA_GRAPH_MODEL_FEATURES_QCOM
13749     Возвращает "VkPhysicalDeviceDataGraphModelFeaturesQCOM"
13750   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_FEATURES_EXT
13751     Возвращает "VkPhysicalDeviceShaderLongVectorFeaturesEXT"
13752   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_LONG_VECTOR_PROPERTIES_EXT
13753     Возвращает "VkPhysicalDeviceShaderLongVectorPropertiesEXT"
13754   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_PIPELINE_CACHE_INCREMENTAL_MODE_FEATURES_SEC
13755     Возвращает "VkPhysicalDevicePipelineCacheIncrementalModeFeaturesSEC"
13756   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_UNIFORM_BUFFER_UNSIZED_ARRAY_FEATURES_EXT
13757     Возвращает "VkPhysicalDeviceShaderUniformBufferUnsizedArrayFeaturesEXT"
13758   Ветка VK_STRUCTURE_TYPE_COMPUTE_OCCUPANCY_PRIORITY_PARAMETERS_NV
13759     Возвращает "VkComputeOccupancyPriorityParametersNV"
13760   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_COMPUTE_OCCUPANCY_PRIORITY_FEATURES_NV
13761     Возвращает "VkPhysicalDeviceComputeOccupancyPriorityFeaturesNV"
13762   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_SHADER_SUBGROUP_PARTITIONED_FEATURES_EXT
13763     Возвращает "VkPhysicalDeviceShaderSubgroupPartitionedFeaturesEXT"
13764   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_TRIANGLES_DATA_KHR
13765     Возвращает "VkAccelerationStructureGeometryTrianglesDataKHR"
13766   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_AABBS_DATA_KHR
13767     Возвращает "VkAccelerationStructureGeometryAabbsDataKHR"
13768   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_INSTANCES_DATA_KHR
13769     Возвращает "VkAccelerationStructureGeometryInstancesDataKHR"
13770   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_GEOMETRY_KHR
13771     Возвращает "VkAccelerationStructureGeometryKHR"
13772   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_BUILD_GEOMETRY_INFO_KHR
13773     Возвращает "VkAccelerationStructureBuildGeometryInfoKHR"
13774   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_CREATE_INFO_KHR
13775     Возвращает "VkAccelerationStructureCreateInfoKHR"
13776   Ветка VK_STRUCTURE_TYPE_WRITE_DESCRIPTOR_SET_ACCELERATION_STRUCTURE_KHR
13777     Возвращает "VkWriteDescriptorSetAccelerationStructureKHR"
13778   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_FEATURES_KHR
13779     Возвращает "VkPhysicalDeviceAccelerationStructureFeaturesKHR"
13780   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_ACCELERATION_STRUCTURE_PROPERTIES_KHR
13781     Возвращает "VkPhysicalDeviceAccelerationStructurePropertiesKHR"
13782   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_DEVICE_ADDRESS_INFO_KHR
13783     Возвращает "VkAccelerationStructureDeviceAddressInfoKHR"
13784   Ветка VK_STRUCTURE_TYPE_ACCELERATION_STRUCTURE_VERSION_INFO_KHR
13785     Возвращает "VkAccelerationStructureVersionInfoKHR"
13786   Ветка VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_TO_MEMORY_INFO_KHR
13787     Возвращает "VkCopyAccelerationStructureToMemoryInfoKHR"
13788   Ветка VK_STRUCTURE_TYPE_COPY_MEMORY_TO_ACCELERATION_STRUCTURE_INFO_KHR
13789     Возвращает "VkCopyMemoryToAccelerationStructureInfoKHR"
13790   Ветка VK_STRUCTURE_TYPE_COPY_ACCELERATION_STRUCTURE_INFO_KHR
13791     Возвращает "VkCopyAccelerationStructureInfoKHR"
13792   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_SHADER_GROUP_CREATE_INFO_KHR
13793     Возвращает "VkRayTracingShaderGroupCreateInfoKHR"
13794   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_INTERFACE_CREATE_INFO_KHR
13795     Возвращает "VkRayTracingPipelineInterfaceCreateInfoKHR"
13796   Ветка VK_STRUCTURE_TYPE_RAY_TRACING_PIPELINE_CREATE_INFO_KHR
13797     Возвращает "VkRayTracingPipelineCreateInfoKHR"
13798   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_FEATURES_KHR
13799     Возвращает "VkPhysicalDeviceRayTracingPipelineFeaturesKHR"
13800   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_TRACING_PIPELINE_PROPERTIES_KHR
13801     Возвращает "VkPhysicalDeviceRayTracingPipelinePropertiesKHR"
13802   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_RAY_QUERY_FEATURES_KHR
13803     Возвращает "VkPhysicalDeviceRayQueryFeaturesKHR"
13804   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_FEATURES_EXT
13805     Возвращает "VkPhysicalDeviceMeshShaderFeaturesEXT"
13806   Ветка VK_STRUCTURE_TYPE_PHYSICAL_DEVICE_MESH_SHADER_PROPERTIES_EXT
13807     Возвращает "VkPhysicalDeviceMeshShaderPropertiesEXT"
13808   Ветка default
13809     Возвращает "Unhandled VkStructureType"
```

<a id="sym-1943303"></a>

## vk_icdNegotiateLoaderICDInterfaceVersion

Source/ThirdParty/Vulkan/Include/vulkan/vk_icd.h, строка 66 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vk_icdNegotiateLoaderICDInterfaceVersion(uint32_t * pVersion)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943304"></a>

## vk_icdGetInstanceProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vk_icd.h, строка 67 · prototype

```
VKAPI_ATTR PFN_vkVoidFunction VKAPI_CALL vk_icdGetInstanceProcAddr(VkInstance instance,const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943305"></a>

## vk_icdGetPhysicalDeviceProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vk_icd.h, строка 68 · prototype

```
VKAPI_ATTR PFN_vkVoidFunction VKAPI_CALL vk_icdGetPhysicalDeviceProcAddr(VkInstance instance,const char * pName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943306"></a>

## vk_icdEnumerateAdapterPhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vk_icd.h, строка 70 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vk_icdEnumerateAdapterPhysicalDevices(VkInstance instance,LUID adapterLUID,uint32_t * pPhysicalDeviceCount,VkPhysicalDevice * pPhysicalDevices)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943307"></a>

## set_loader_magic_value

Source/ThirdParty/Vulkan/Include/vulkan/vk_icd.h, строка 91 · function

```
void set_loader_magic_value(void * pNewObject)
```

AST · строки 91–94

```
92 Объявляет — VK_LOADER_DATA *loader_info = (VK_LOADER_DATA *)pNewObject;
93 Записывает в loader_info->loaderMagic значение ICD_LOADER_MAGIC
```

<a id="sym-1943308"></a>

## valid_loader_magic_value

Source/ThirdParty/Vulkan/Include/vulkan/vk_icd.h, строка 96 · function

```
bool valid_loader_magic_value(void * pNewObject)
```

AST · строки 96–99

```
97 Объявляет — const VK_LOADER_DATA *loader_info = (VK_LOADER_DATA *)pNewObject;
98 Возвращает (loader_info->loaderMagic & 0xffffffff) == ICD_LOADER_MAGIC
```

<a id="sym-1943309"></a>

## vkNegotiateLoaderLayerInterfaceVersion

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 138 · prototype

```
VKAPI_ATTR VkResult VKAPI_CALL vkNegotiateLoaderLayerInterfaceVersion(VkNegotiateLayerInterface * pVersionStruct)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943310"></a>

## VkEnumerateInstanceExtensionPropertiesChain::VkResult

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 155 · prototype

```
VkEnumerateInstanceExtensionPropertiesChain::VkResult(VKAPI_PTR * pfnNextLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943311"></a>

## VkEnumerateInstanceExtensionPropertiesChain::CallDown

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 160 · function

```
VkResult VkEnumerateInstanceExtensionPropertiesChain::CallDown(const char * pLayerName,uint32_t * pPropertyCount,VkExtensionProperties * pProperties) const
```

Возвращает результат pfnNextLayer с аргументами pNextLink, pLayerName, pPropertyCount, pProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 160–162

```
161 Возвращает pfnNextLayer(pNextLink, pLayerName, pPropertyCount, pProperties)
```

<a id="sym-1943312"></a>

## VkEnumerateInstanceLayerPropertiesChain::VkResult

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 168 · prototype

```
VkEnumerateInstanceLayerPropertiesChain::VkResult(VKAPI_PTR * pfnNextLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943313"></a>

## VkEnumerateInstanceLayerPropertiesChain::CallDown

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 172 · function

```
VkResult VkEnumerateInstanceLayerPropertiesChain::CallDown(uint32_t * pPropertyCount,VkLayerProperties * pProperties) const
```

Возвращает результат pfnNextLayer с аргументами pNextLink, pPropertyCount, pProperties. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 172–174

```
173 Возвращает pfnNextLayer(pNextLink, pPropertyCount, pProperties)
```

<a id="sym-1943314"></a>

## VkEnumerateInstanceVersionChain::VkResult

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 180 · prototype

```
VkEnumerateInstanceVersionChain::VkResult(VKAPI_PTR * pfnNextLayer)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943315"></a>

## VkEnumerateInstanceVersionChain::CallDown

Source/ThirdParty/Vulkan/Include/vulkan/vk_layer.h, строка 184 · function

```
VkResult VkEnumerateInstanceVersionChain::CallDown(uint32_t * pApiVersion) const
```

Возвращает результат pfnNextLayer с аргументами pNextLink, pApiVersion. Возвращаемый тип обёртки определяет возможное преобразование результата.

AST · строки 184–186

```
185 Возвращает pfnNextLayer(pNextLink, pApiVersion)
```

<a id="sym-1943316"></a>

## LoadLibraryA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 54 · prototype

```
HINSTANCE __stdcall LoadLibraryA(char const * lpLibFileName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943317"></a>

## FreeLibrary

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 55 · prototype

```
int __stdcall FreeLibrary(HINSTANCE hLibModule)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943318"></a>

## GetProcAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 56 · prototype

```
FARPROC __stdcall GetProcAddress(HINSTANCE hModule,const char * lpProcName)
```

Реализация для этой записи пока не установлена.

<a id="sym-1943319"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 95 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D()
```

Границы Ctags · строки 95–95

```
95 Пустое тело функции.
```

<a id="sym-1943320"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 97 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D(std::array<T,N> const & data)
```

Границы Ctags · строки 97–97

```
97 Пустое тело функции.
```

<a id="sym-1943321"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 100 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D(std::string const & data)
```

AST · строки 100–103

```
102 Вызывает copy( data.data(), data.length() )
```

<a id="sym-1943322"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 107 · function

```
VULKAN_HPP_CONSTEXPR_14 VULKAN_HPP_NAMESPACE::ArrayWrapper1D::ArrayWrapper1D(std::string_view data)
```

AST · строки 107–110

```
109 Вызывает copy( data.data(), data.length() )
```

<a id="sym-1943323"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator []

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 115 · function

```
VULKAN_HPP_CONSTEXPR T const & VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator [](int index) const
```

Границы Ctags · строки 115–118

```
117 Возвращает std::array<T, N>::operator[]( index )
```

<a id="sym-1943324"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator []

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 120 · function

```
T & VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator [](int index)
```

Границы Ctags · строки 120–123

```
122 Возвращает std::array<T, N>::operator[]( index )
```

<a id="sym-1943325"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator T const*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 126 · function

```
VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator T const*() const
```

Возвращает результат this->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 126–129

```
128 Возвращает this->data()
```

<a id="sym-1943326"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator T*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 131 · function

```
VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator T*()
```

Возвращает результат this->data без аргументов. Возвращаемый тип обёртки определяет возможное преобразование результата.

Границы Ctags · строки 131–134

```
133 Возвращает this->data()
```

<a id="sym-1943327"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator std::string

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 137 · function

```
VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator std::string() const
```

Границы Ctags · строки 137–140

```
139 Возвращает std::string( this->data(), strnlen( this->data(), N ) )
```

<a id="sym-1943328"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator std::string_view

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 144 · function

```
VULKAN_HPP_NAMESPACE::ArrayWrapper1D::operator std::string_view() const
```

Границы Ctags · строки 144–147

```
146 Возвращает std::string_view( this->data(), strnlen( this->data(), N ) )
```

<a id="sym-1943329"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper1D::copy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 151 · function

```
VULKAN_HPP_CONSTEXPR_14 void VULKAN_HPP_NAMESPACE::ArrayWrapper1D::copy(char const * data,size_t len)
```

Границы Ctags · строки 151–159

```
153 Объявляет — size_t n = ( std::min )( N - 1, len );
154 Цикл — for ( size_t i = 0; i < n; ++i )
156   Записывает в ( *this )[i] значение data[i]
158 Записывает в ( *this )[n] значение 0
```

<a id="sym-1943330"></a>

## VULKAN_HPP_NAMESPACE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 165 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::operator <=>(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 165–169

```
167 Объявляет — int result = strcmp( lhs.data(), rhs.data() );
168 Возвращает ( result < 0 ) ? std::strong_ordering::less : ( ( result > 0 ) ? std::strong_ordering::greater : std::strong_ordering::equal )
```

<a id="sym-1943331"></a>

## VULKAN_HPP_NAMESPACE::operator <

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 172 · function

```
bool VULKAN_HPP_NAMESPACE::operator <(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 172–175

```
174 Возвращает strcmp( lhs.data(), rhs.data() ) < 0
```

<a id="sym-1943332"></a>

## VULKAN_HPP_NAMESPACE::operator <=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 178 · function

```
bool VULKAN_HPP_NAMESPACE::operator <=(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 178–181

```
180 Возвращает strcmp( lhs.data(), rhs.data() ) <= 0
```

<a id="sym-1943333"></a>

## VULKAN_HPP_NAMESPACE::operator >

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 184 · function

```
bool VULKAN_HPP_NAMESPACE::operator >(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 184–187

```
186 Возвращает strcmp( lhs.data(), rhs.data() ) > 0
```

<a id="sym-1943334"></a>

## VULKAN_HPP_NAMESPACE::operator >=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 190 · function

```
bool VULKAN_HPP_NAMESPACE::operator >=(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 190–193

```
192 Возвращает strcmp( lhs.data(), rhs.data() ) >= 0
```

<a id="sym-1943335"></a>

## VULKAN_HPP_NAMESPACE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 197 · function

```
bool VULKAN_HPP_NAMESPACE::operator ==(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 197–200

```
199 Возвращает strcmp( lhs.data(), rhs.data() ) == 0
```

<a id="sym-1943336"></a>

## VULKAN_HPP_NAMESPACE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 203 · function

```
bool VULKAN_HPP_NAMESPACE::operator !=(ArrayWrapper1D<char,N> const & lhs,ArrayWrapper1D<char,M> const & rhs)
```

AST · строки 203–206

```
205 Возвращает strcmp( lhs.data(), rhs.data() ) != 0
```

<a id="sym-1943337"></a>

## VULKAN_HPP_NAMESPACE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 211 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::operator <=>(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 211–214

```
213 Возвращает lhs <=> rhs.data()
```

<a id="sym-1943338"></a>

## VULKAN_HPP_NAMESPACE::operator <

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 217 · function

```
bool VULKAN_HPP_NAMESPACE::operator <(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 217–220

```
219 Возвращает lhs < rhs.data()
```

<a id="sym-1943339"></a>

## VULKAN_HPP_NAMESPACE::operator <=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 223 · function

```
bool VULKAN_HPP_NAMESPACE::operator <=(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 223–226

```
225 Возвращает lhs <= rhs.data()
```

<a id="sym-1943340"></a>

## VULKAN_HPP_NAMESPACE::operator >

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 229 · function

```
bool VULKAN_HPP_NAMESPACE::operator >(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 229–232

```
231 Возвращает lhs > rhs.data()
```

<a id="sym-1943341"></a>

## VULKAN_HPP_NAMESPACE::operator >=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 235 · function

```
bool VULKAN_HPP_NAMESPACE::operator >=(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 235–238

```
237 Возвращает lhs >= rhs.data()
```

<a id="sym-1943342"></a>

## VULKAN_HPP_NAMESPACE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 242 · function

```
bool VULKAN_HPP_NAMESPACE::operator ==(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 242–245

```
244 Возвращает lhs == rhs.data()
```

<a id="sym-1943343"></a>

## VULKAN_HPP_NAMESPACE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 248 · function

```
bool VULKAN_HPP_NAMESPACE::operator !=(std::string const & lhs,ArrayWrapper1D<char,N> const & rhs)
```

AST · строки 248–251

```
250 Возвращает lhs != rhs.data()
```

<a id="sym-1943344"></a>

## VULKAN_HPP_NAMESPACE::operator <=>

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 255 · function

```
std::strong_ordering VULKAN_HPP_NAMESPACE::operator <=>(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 255–258

```
257 Возвращает lhs.data() <=> rhs
```

<a id="sym-1943345"></a>

## VULKAN_HPP_NAMESPACE::operator <

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 261 · function

```
bool VULKAN_HPP_NAMESPACE::operator <(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 261–264

```
263 Возвращает lhs.data() < rhs
```

<a id="sym-1943346"></a>

## VULKAN_HPP_NAMESPACE::operator <=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 267 · function

```
bool VULKAN_HPP_NAMESPACE::operator <=(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 267–270

```
269 Возвращает lhs.data() <= rhs
```

<a id="sym-1943347"></a>

## VULKAN_HPP_NAMESPACE::operator >

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 273 · function

```
bool VULKAN_HPP_NAMESPACE::operator >(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 273–276

```
275 Возвращает lhs.data() > rhs
```

<a id="sym-1943348"></a>

## VULKAN_HPP_NAMESPACE::operator >=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 279 · function

```
bool VULKAN_HPP_NAMESPACE::operator >=(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 279–282

```
281 Возвращает lhs.data() >= rhs
```

<a id="sym-1943349"></a>

## VULKAN_HPP_NAMESPACE::operator ==

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 286 · function

```
bool VULKAN_HPP_NAMESPACE::operator ==(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 286–289

```
288 Возвращает lhs.data() == rhs
```

<a id="sym-1943350"></a>

## VULKAN_HPP_NAMESPACE::operator !=

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 292 · function

```
bool VULKAN_HPP_NAMESPACE::operator !=(ArrayWrapper1D<char,N> const & lhs,std::string const & rhs)
```

AST · строки 292–295

```
294 Возвращает lhs.data() != rhs
```

<a id="sym-1943351"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper2D::ArrayWrapper2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 301 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayWrapper2D::ArrayWrapper2D()
```

Границы Ctags · строки 301–301

```
301 Пустое тело функции.
```

<a id="sym-1943352"></a>

## VULKAN_HPP_NAMESPACE::ArrayWrapper2D::ArrayWrapper2D

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 303 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayWrapper2D::ArrayWrapper2D(std::array<std::array<T,M>,N> const & data)
```

Границы Ctags · строки 303–306

```
305 Пустое тело функции.
```

<a id="sym-1943353"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 314 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy()
```

Границы Ctags · строки 314–318

```
317 Пустое тело функции.
```

<a id="sym-1943354"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 320 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(std::nullptr_t)
```

Границы Ctags · строки 320–324

```
323 Пустое тело функции.
```

<a id="sym-1943355"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 326 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(T const & value)
```

AST · строки 326–330

```
327 Инициализирует — : m_count( 1 ) , m_ptr( &value )
329 Пустое тело функции.
```

<a id="sym-1943356"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 332 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(uint32_t count,T const * ptr)
```

AST · строки 332–336

```
333 Инициализирует — : m_count( count ) , m_ptr( ptr )
335 Пустое тело функции.
```

<a id="sym-1943357"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 339 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(T const (& ptr)[C])
```

AST · строки 339–343

```
340 Инициализирует — : m_count( C ) , m_ptr( ptr )
342 Пустое тело функции.
```

<a id="sym-1943358"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 350 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(std::initializer_list<T> const & list)
```

AST · строки 350–354

```
351 Инициализирует — : m_count( static_cast<uint32_t>( list.size() ) ) , m_ptr( list.begin() )
353 Пустое тело функции.
```

<a id="sym-1943359"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 357 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(std::initializer_list<typename std::remove_const<T>::type> const & list)
```

AST · строки 357–361

```
358 Инициализирует — : m_count( static_cast<uint32_t>( list.size() ) ) , m_ptr( list.begin() )
360 Пустое тело функции.
```

<a id="sym-1943360"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 372 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxy::ArrayProxy(V const & v)
```

AST · строки 372–376

```
373 Инициализирует — : m_count( static_cast<uint32_t>( v.size() ) ) , m_ptr( v.data() )
375 Пустое тело функции.
```

<a id="sym-1943361"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::begin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 378 · function

```
const T * VULKAN_HPP_NAMESPACE::ArrayProxy::begin() const
```

Границы Ctags · строки 378–381

```
380 Возвращает m_ptr
```

<a id="sym-1943362"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 383 · function

```
const T * VULKAN_HPP_NAMESPACE::ArrayProxy::end() const
```

Границы Ctags · строки 383–386

```
385 Возвращает m_ptr + m_count
```

<a id="sym-1943363"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::front

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 388 · function

```
const T & VULKAN_HPP_NAMESPACE::ArrayProxy::front() const
```

Границы Ctags · строки 388–392

```
390 Вызывает VULKAN_HPP_ASSERT( m_count && m_ptr )
391 Возвращает *m_ptr
```

<a id="sym-1943364"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::back

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 394 · function

```
const T & VULKAN_HPP_NAMESPACE::ArrayProxy::back() const
```

Границы Ctags · строки 394–398

```
396 Вызывает VULKAN_HPP_ASSERT( m_count && m_ptr )
397 Возвращает *( m_ptr + m_count - 1 )
```

<a id="sym-1943365"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::empty

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 400 · function

```
bool VULKAN_HPP_NAMESPACE::ArrayProxy::empty() const
```

Границы Ctags · строки 400–403

```
402 Возвращает ( m_count == 0 )
```

<a id="sym-1943366"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::size

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 405 · function

```
uint32_t VULKAN_HPP_NAMESPACE::ArrayProxy::size() const
```

Границы Ctags · строки 405–408

```
407 Возвращает m_count
```

<a id="sym-1943367"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxy::data

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 410 · function

```
T const * VULKAN_HPP_NAMESPACE::ArrayProxy::data() const
```

Границы Ctags · строки 410–413

```
412 Возвращает m_ptr
```

<a id="sym-1943368"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 424 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries()
```

Границы Ctags · строки 424–428

```
427 Пустое тело функции.
```

<a id="sym-1943369"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 430 · function

```
VULKAN_HPP_CONSTEXPR VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries(std::nullptr_t)
```

Границы Ctags · строки 430–434

```
433 Пустое тело функции.
```

<a id="sym-1943370"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 437 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries(B && value)
```

AST · строки 437–441

```
438 Инициализирует — : m_count( 1 ) , m_ptr( &value )
440 Пустое тело функции.
```

<a id="sym-1943371"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 443 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries(uint32_t count,T * ptr)
```

AST · строки 443–447

```
444 Инициализирует — : m_count( count ) , m_ptr( ptr )
446 Пустое тело функции.
```

<a id="sym-1943372"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 450 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries(T (& ptr)[C])
```

Границы Ctags · строки 450–454

```
453 Пустое тело функции.
```

<a id="sym-1943373"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 465 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries(V && v)
```

AST · строки 465–469

```
466 Инициализирует — : m_count( static_cast<uint32_t>( v.size() ) ) , m_ptr( v.data() )
468 Пустое тело функции.
```

<a id="sym-1943374"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 476 · function

```
VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::ArrayProxyNoTemporaries(V && v)
```

AST · строки 476–480

```
477 Инициализирует — : m_count( static_cast<uint32_t>( v.size() ) ) , m_ptr( v.begin() )
479 Пустое тело функции.
```

<a id="sym-1943375"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::begin

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 482 · function

```
const T * VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::begin() const
```

Границы Ctags · строки 482–485

```
484 Возвращает m_ptr
```

<a id="sym-1943376"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 487 · function

```
const T * VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::end() const
```

Границы Ctags · строки 487–490

```
489 Возвращает m_ptr + m_count
```

<a id="sym-1943377"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::front

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 492 · function

```
const T & VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::front() const
```

Границы Ctags · строки 492–496

```
494 Вызывает VULKAN_HPP_ASSERT( m_count && m_ptr )
495 Возвращает *m_ptr
```

<a id="sym-1943378"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::back

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 498 · function

```
const T & VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::back() const
```

Границы Ctags · строки 498–502

```
500 Вызывает VULKAN_HPP_ASSERT( m_count && m_ptr )
501 Возвращает *( m_ptr + m_count - 1 )
```

<a id="sym-1943379"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::empty

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 504 · function

```
bool VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::empty() const
```

Границы Ctags · строки 504–507

```
506 Возвращает ( m_count == 0 )
```

<a id="sym-1943380"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::size

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 509 · function

```
uint32_t VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::size() const
```

Границы Ctags · строки 509–512

```
511 Возвращает m_count
```

<a id="sym-1943381"></a>

## VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::data

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 514 · function

```
T * VULKAN_HPP_NAMESPACE::ArrayProxyNoTemporaries::data() const
```

Границы Ctags · строки 514–517

```
516 Возвращает m_ptr
```

<a id="sym-1943382"></a>

## VULKAN_HPP_NAMESPACE::StridedArrayProxy::StridedArrayProxy

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 530 · function

```
VULKAN_HPP_NAMESPACE::StridedArrayProxy::StridedArrayProxy(uint32_t count,T const * ptr,uint32_t stride)
```

AST · строки 530–535

```
531 Инициализирует — : ArrayProxy<T>( count, ptr ) , m_stride( stride )
534 Вызывает VULKAN_HPP_ASSERT( sizeof( T ) <= stride )
```

<a id="sym-1943383"></a>

## VULKAN_HPP_NAMESPACE::StridedArrayProxy::end

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 539 · function

```
const T * VULKAN_HPP_NAMESPACE::StridedArrayProxy::end() const
```

Границы Ctags · строки 539–542

```
541 Возвращает reinterpret_cast<T const *>( static_cast<uint8_t const *>( begin() ) + size() * m_stride )
```

<a id="sym-1943384"></a>

## VULKAN_HPP_NAMESPACE::StridedArrayProxy::back

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 546 · function

```
const T & VULKAN_HPP_NAMESPACE::StridedArrayProxy::back() const
```

Границы Ctags · строки 546–550

```
548 Вызывает VULKAN_HPP_ASSERT( begin() && size() )
549 Возвращает *reinterpret_cast<T const *>( static_cast<uint8_t const *>( begin() ) + ( size() - 1 ) * m_stride )
```

<a id="sym-1943385"></a>

## VULKAN_HPP_NAMESPACE::StridedArrayProxy::stride

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 556 · function

```
uint32_t VULKAN_HPP_NAMESPACE::StridedArrayProxy::stride() const
```

AST · строки 556–559

```
558 Возвращает m_stride
```

<a id="sym-1943386"></a>

## VULKAN_HPP_NAMESPACE::Optional::Optional

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 569 · function

```
VULKAN_HPP_NAMESPACE::Optional::Optional(RefType & reference)
```

AST · строки 569–572

```
571 Записывает в m_ptr значение &reference
```

<a id="sym-1943387"></a>

## VULKAN_HPP_NAMESPACE::Optional::Optional

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 574 · function

```
VULKAN_HPP_NAMESPACE::Optional::Optional(RefType * ptr)
```

Выполняет присваивание m_ptr из ptr. Для класса действие присваивания определяется выбранным оператором =.

AST · строки 574–577

```
576 Записывает в m_ptr значение ptr
```

<a id="sym-1943388"></a>

## VULKAN_HPP_NAMESPACE::Optional::Optional

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 579 · function

```
VULKAN_HPP_NAMESPACE::Optional::Optional(std::nullptr_t)
```

Выполняет присваивание m_ptr из nullptr. Для класса действие присваивания определяется выбранным оператором =.

Границы Ctags · строки 579–582

```
581 Записывает в m_ptr значение nullptr
```

<a id="sym-1943389"></a>

## VULKAN_HPP_NAMESPACE::Optional::operator RefType*

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 584 · function

```
VULKAN_HPP_NAMESPACE::Optional::operator RefType*() const
```

Границы Ctags · строки 584–587

```
586 Возвращает m_ptr
```

<a id="sym-1943390"></a>

## VULKAN_HPP_NAMESPACE::Optional::operator ->

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 589 · function

```
RefType const * VULKAN_HPP_NAMESPACE::Optional::operator ->() const
```

Границы Ctags · строки 589–592

```
591 Возвращает m_ptr
```

<a id="sym-1943391"></a>

## VULKAN_HPP_NAMESPACE::Optional::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 594 · function

```
RefType const * VULKAN_HPP_NAMESPACE::Optional::get() const
```

Границы Ctags · строки 594–597

```
596 Возвращает m_ptr
```

<a id="sym-1943392"></a>

## VULKAN_HPP_NAMESPACE::Optional::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 599 · function

```
VULKAN_HPP_NAMESPACE::Optional::operator bool() const
```

Границы Ctags · строки 599–602

```
601 Возвращает !!m_ptr
```

<a id="sym-1943393"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::StructureChain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 663 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::StructureChain()
```

Границы Ctags · строки 663–667

```
665 Вызывает VULKAN_HPP_STATIC_ASSERT( StructureChainValidation<sizeof...( ChainElements ) - 1, ChainElements...>::valid, "The structure chain is not valid!" )
666 Вызывает link<sizeof...( ChainElements ) - 1>()
```

<a id="sym-1943394"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::StructureChain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 669 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::StructureChain(StructureChain const & rhs)
```

AST · строки 669–676

```
669 Инициализирует — : std::tuple<ChainElements...>( rhs )
671 Вызывает VULKAN_HPP_STATIC_ASSERT( StructureChainValidation<sizeof...( ChainElements ) - 1, ChainElements...>::valid, "The structure chain is not valid!" )
672 Вызывает link( &std::get<0>( *this ), &std::get<0>( rhs ), reinterpret_cast<VkBaseOutStructure *>( &std::get<0>( *this ) ), reinterpret_cast<VkBaseInStructure const *>( &std::get<0>( rhs ) ) )
```

<a id="sym-1943395"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::StructureChain

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 678 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::StructureChain(ChainElements const &...elems)
```

AST · строки 678–682

```
678 Инициализирует — : std::tuple<ChainElements...>( elems... )
680 Вызывает VULKAN_HPP_STATIC_ASSERT( StructureChainValidation<sizeof...( ChainElements ) - 1, ChainElements...>::valid, "The structure chain is not valid!" )
681 Вызывает link<sizeof...( ChainElements ) - 1>()
```

<a id="sym-1943396"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 684 · function

```
StructureChain & VULKAN_HPP_NAMESPACE::StructureChain::operator =(StructureChain const & rhs)
```

Границы Ctags · строки 684–692

```
686 Вызывает std::tuple<ChainElements...>::operator=( rhs )
687 Вызывает link( &std::get<0>( *this ), &std::get<0>( rhs ), reinterpret_cast<VkBaseOutStructure *>( &std::get<0>( *this ) ), reinterpret_cast<VkBaseInStructure const *>( &std::get<0>( rhs ) ) )
691 Возвращает *this
```

<a id="sym-1943397"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 695 · function

```
VULKAN_HPP_NODISCARD T & VULKAN_HPP_NAMESPACE::StructureChain::get()
```

Границы Ctags · строки 695–698

```
697 Возвращает std::get<ChainElementIndex<0, T, Which, void, ChainElements...>::value>( static_cast<std::tuple<ChainElements...> &>( *this ) )
```

<a id="sym-1943398"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 701 · function

```
VULKAN_HPP_NODISCARD T const & VULKAN_HPP_NAMESPACE::StructureChain::get() const
```

Границы Ctags · строки 701–704

```
703 Возвращает std::get<ChainElementIndex<0, T, Which, void, ChainElements...>::value>( static_cast<std::tuple<ChainElements...> const &>( *this ) )
```

<a id="sym-1943399"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 707 · function

```
VULKAN_HPP_NODISCARD T && VULKAN_HPP_NAMESPACE::StructureChain::get()
```

Границы Ctags · строки 707–710

```
709 Возвращает std::move( std::get<ChainElementIndex<0, T, Which, void, ChainElements...>::value>( static_cast<std::tuple<ChainElements...> &>( *this ) ) )
```

<a id="sym-1943400"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 713 · function

```
VULKAN_HPP_NODISCARD std::tuple<T0 &,T1 &,Ts &...> VULKAN_HPP_NAMESPACE::StructureChain::get()
```

Границы Ctags · строки 713–716

```
715 Возвращает std::tie( get<T0>(), get<T1>(), get<Ts>()... )
```

<a id="sym-1943401"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 719 · function

```
VULKAN_HPP_NODISCARD std::tuple<T0 const &,T1 const &,Ts const &...> VULKAN_HPP_NAMESPACE::StructureChain::get() const
```

Границы Ctags · строки 719–722

```
721 Возвращает std::tie( get<T0>(), get<T1>(), get<Ts>()... )
```

<a id="sym-1943402"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 725 · function

```
VULKAN_HPP_NODISCARD std::tuple<T0 &&,T1 &&,Ts &&...> VULKAN_HPP_NAMESPACE::StructureChain::get()
```

Границы Ctags · строки 725–728

```
727 Возвращает std::forward_as_tuple( std::move( get<T0>() ), std::move( get<T1>() ), std::move( get<Ts>() )... )
```

<a id="sym-1943403"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 731 · function

```
VULKAN_HPP_NODISCARD std::tuple<T0 const &&,T1 const &&,Ts const &&...> VULKAN_HPP_NAMESPACE::StructureChain::get() const
```

Границы Ctags · строки 731–734

```
733 Возвращает std::forward_as_tuple( std::move( get<T0>() ), std::move( get<T1>() ), std::move( get<Ts>() )... )
```

<a id="sym-1943404"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::assign

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 738 · function

```
StructureChain & VULKAN_HPP_NAMESPACE::StructureChain::assign(const T & rhs)
```

Границы Ctags · строки 738–745

```
740 Объявляет — T & lhs = get<T, Which>();
741 Объявляет — auto pNext = lhs.pNext;
742 Записывает в lhs значение rhs
743 Записывает в lhs.pNext значение pNext
744 Возвращает *this
```

<a id="sym-1943405"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::isLinked

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 750 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::isLinked() const
```

Каждый обычный вызов этой реализации возвращает true.

AST · строки 750–753

```
752 Возвращает true
```

<a id="sym-1943406"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::isLinked

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 758 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::isLinked() const
```

AST · строки 758–762

```
760 Вызывает VULKAN_HPP_STATIC_ASSERT( IsPartOfStructureChain<ClassType, ChainElements...>::valid, "Can't unlink Structure that's not part of this StructureChain!" )
761 Возвращает isLinked( reinterpret_cast<VkBaseInStructure const *>( &get<ClassType, Which>() ) )
```

<a id="sym-1943407"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::relink

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 766 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::relink()
```

Границы Ctags · строки 766–774

```
768 Вызывает VULKAN_HPP_STATIC_ASSERT( IsPartOfStructureChain<ClassType, ChainElements...>::valid, "Can't relink Structure that's not part of this StructureChain!" )
769 Объявляет — auto pNext = reinterpret_cast<VkBaseInStructure *>( &get<ClassType, Which>() );
770 Вызывает VULKAN_HPP_ASSERT( !isLinked( pNext ) )
771 Объявляет — auto & headElement = std::get<0>( static_cast<std::tuple<ChainElements...> &>( *this ) );
772 Записывает в pNext->pNext значение reinterpret_cast<VkBaseInStructure const *>( headElement.pNext )
773 Записывает в headElement.pNext значение pNext
```

<a id="sym-1943408"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::unlink

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 778 · function

```
VULKAN_HPP_NAMESPACE::StructureChain::unlink()
```

Границы Ctags · строки 778–782

```
780 Вызывает VULKAN_HPP_STATIC_ASSERT( IsPartOfStructureChain<ClassType, ChainElements...>::valid, "Can't unlink Structure that's not part of this StructureChain!" )
781 Вызывает unlink( reinterpret_cast<VkBaseOutStructure const *>( &get<ClassType, Which>() ) )
```

<a id="sym-1943409"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::isLinked

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 808 · function

```
VULKAN_HPP_NODISCARD bool VULKAN_HPP_NAMESPACE::StructureChain::isLinked(VkBaseInStructure const * pNext) const
```

Границы Ctags · строки 808–821

```
810 Объявляет — VkBaseInStructure const * elementPtr = reinterpret_cast<VkBaseInStructure const *>( &std::get<0>( static_cast<std::tuple<ChainElements...> const &>( *this ) ) );
812 Цикл с условием — while ( elementPtr )
814   Если ( elementPtr->pNext == pNext )
816     Возвращает true
818   Записывает в elementPtr значение elementPtr->pNext
820 Возвращает false
```

<a id="sym-1943410"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::link

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 824 · function

```
std::enable_if<Index!=0,void>::type VULKAN_HPP_NAMESPACE::StructureChain::link()
```

Границы Ctags · строки 824–829

```
826 Объявляет — auto & x = std::get<Index - 1>( static_cast<std::tuple<ChainElements...> &>( *this ) );
827 Записывает в x.pNext значение &std::get<Index>( static_cast<std::tuple<ChainElements...> &>( *this ) )
828 Вызывает link<Index - 1>()
```

<a id="sym-1943411"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::link

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 832 · function

```
std::enable_if<Index==0,void>::type VULKAN_HPP_NAMESPACE::StructureChain::link()
```

Границы Ctags · строки 832–834

```
833 Пустое тело функции.
```

<a id="sym-1943412"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::link

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 836 · function

```
void VULKAN_HPP_NAMESPACE::StructureChain::link(void * dstBase,void const * srcBase,VkBaseOutStructure * dst,VkBaseInStructure const * src)
```

AST · строки 836–846

```
838 Цикл с условием — while ( src->pNext )
840   Объявляет — std::ptrdiff_t offset = reinterpret_cast<char const *>( src->pNext ) - reinterpret_cast<char const *>( srcBase );
841   Записывает в dst->pNext значение reinterpret_cast<VkBaseOutStructure *>( reinterpret_cast<char *>( dstBase ) + offset )
842   Записывает в dst значение dst->pNext
843   Записывает в src значение src->pNext
845 Записывает в dst->pNext значение nullptr
```

<a id="sym-1943413"></a>

## VULKAN_HPP_NAMESPACE::StructureChain::unlink

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 848 · function

```
void VULKAN_HPP_NAMESPACE::StructureChain::unlink(VkBaseOutStructure const * pNext)
```

Границы Ctags · строки 848–863

```
850 Объявляет — VkBaseOutStructure * elementPtr = reinterpret_cast<VkBaseOutStructure *>( &std::get<0>( static_cast<std::tuple<ChainElements...> &>( *this ) ) );
851 Цикл с условием — while ( elementPtr && ( elementPtr->pNext != pNext ) )
853   Записывает в elementPtr значение elementPtr->pNext
855 Если ( elementPtr )
857   Записывает в elementPtr->pNext значение pNext->pNext
859 Иначе
861   Вызывает VULKAN_HPP_ASSERT( false )
```

<a id="sym-1943414"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 900 · function

```
VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle()
```

AST · строки 900–900

```
900 Инициализирует — : Deleter(), m_value()
900 Пустое тело функции.
```

<a id="sym-1943415"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 902 · function

```
VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle(Type const & value,Deleter const & deleter=Deleter ())
```

AST · строки 902–906

```
903 Инициализирует — : Deleter( deleter ) , m_value( value )
905 Пустое тело функции.
```

<a id="sym-1943416"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 908 · prototype

```
VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle(UniqueHandle const &)
```

Явное объявление · строки 908–908

```
Функция явно удалена (= delete). Использование выбранной перегрузки недопустимо.
```

<a id="sym-1943417"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 910 · function

```
VULKAN_HPP_NAMESPACE::UniqueHandle::UniqueHandle(UniqueHandle && other)
```

AST · строки 910–914

```
911 Инициализирует — : Deleter( std::move( static_cast<Deleter &>( other ) ) ) , m_value( other.release() )
913 Пустое тело функции.
```

<a id="sym-1943418"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::~UniqueHandle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 916 · function

```
VULKAN_HPP_NAMESPACE::UniqueHandle::~UniqueHandle()
```

AST · строки 916–922

```
918 Если ( m_value )
920   Вызывает this->destroy( m_value )
```

<a id="sym-1943419"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 924 · prototype

```
UniqueHandle & VULKAN_HPP_NAMESPACE::UniqueHandle::operator =(UniqueHandle const &)
```

Явное объявление · строки 924–924

```
Оператор явно удалён. Выражение, для которого разрешение перегрузки выбирает этот оператор, недопустимо.
```

<a id="sym-1943420"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator =

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 926 · function

```
UniqueHandle & VULKAN_HPP_NAMESPACE::UniqueHandle::operator =(UniqueHandle && other)
```

Границы Ctags · строки 926–931

```
928 Вызывает reset( other.release() )
929 Записывает в *static_cast<Deleter *>( this ) значение std::move( static_cast<Deleter &>( other ) )
930 Возвращает *this
```

<a id="sym-1943421"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator bool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 933 · function

```
VULKAN_HPP_NAMESPACE::UniqueHandle::operator bool() const
```

Границы Ctags с фрагментами · строки 933–936

```
935 Возвращает m_value.operator bool()
```

<a id="sym-1943422"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator Type

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 939 · function

```
VULKAN_HPP_NAMESPACE::UniqueHandle::operator Type() const
```

Границы Ctags · строки 939–942

```
941 Возвращает m_value
```

<a id="sym-1943423"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator ->

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 945 · function

```
Type const * VULKAN_HPP_NAMESPACE::UniqueHandle::operator ->() const
```

Применяет унарный оператор & к m_value и возвращает результат.

Границы Ctags · строки 945–948

```
947 Возвращает &m_value
```

<a id="sym-1943424"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator ->

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 950 · function

```
Type * VULKAN_HPP_NAMESPACE::UniqueHandle::operator ->()
```

Применяет унарный оператор & к m_value и возвращает результат.

Границы Ctags · строки 950–953

```
952 Возвращает &m_value
```

<a id="sym-1943425"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 955 · function

```
Type const & VULKAN_HPP_NAMESPACE::UniqueHandle::operator *() const
```

Границы Ctags · строки 955–958

```
957 Возвращает m_value
```

<a id="sym-1943426"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::operator *

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 960 · function

```
Type & VULKAN_HPP_NAMESPACE::UniqueHandle::operator *()
```

Границы Ctags · строки 960–963

```
962 Возвращает m_value
```

<a id="sym-1943427"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 965 · function

```
const Type & VULKAN_HPP_NAMESPACE::UniqueHandle::get() const
```

Границы Ctags · строки 965–968

```
967 Возвращает m_value
```

<a id="sym-1943428"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::get

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 970 · function

```
Type & VULKAN_HPP_NAMESPACE::UniqueHandle::get()
```

Границы Ctags · строки 970–973

```
972 Возвращает m_value
```

<a id="sym-1943429"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::reset

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 975 · function

```
void VULKAN_HPP_NAMESPACE::UniqueHandle::reset(Type const & value=Type ())
```

AST · строки 975–985

```
977 Если ( m_value != value )
979   Если ( m_value )
981     Вызывает this->destroy( m_value )
983   Записывает в m_value значение value
```

<a id="sym-1943430"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::release

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 987 · function

```
Type VULKAN_HPP_NAMESPACE::UniqueHandle::release()
```

Границы Ctags · строки 987–992

```
989 Объявляет — Type value = m_value;
990 Записывает в m_value значение nullptr
991 Возвращает value
```

<a id="sym-1943431"></a>

## VULKAN_HPP_NAMESPACE::UniqueHandle::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 994 · function

```
void VULKAN_HPP_NAMESPACE::UniqueHandle::swap(UniqueHandle<Type,Dispatch> & rhs)
```

AST · строки 994–998

```
996 Вызывает std::swap( m_value, rhs.m_value )
997 Вызывает std::swap( static_cast<Deleter &>( *this ), static_cast<Deleter &>( rhs ) )
```

<a id="sym-1943432"></a>

## VULKAN_HPP_NAMESPACE::uniqueToRaw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1005 · function

```
VULKAN_HPP_INLINE std::vector<typename UniqueType::element_type> VULKAN_HPP_NAMESPACE::uniqueToRaw(std::vector<UniqueType> const & handles)
```

Границы Ctags · строки 1005–1010

```
1007 Объявляет — std::vector<typename UniqueType::element_type> newBuffer( handles.size() );
1008 Вызывает std::transform( handles.begin(), handles.end(), newBuffer.begin(), []( UniqueType const & handle ) { return handle.get(); } )
1009 Возвращает newBuffer
```

<a id="sym-1943433"></a>

## VULKAN_HPP_NAMESPACE::uniqueToRaw::__anone82b01d90202

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1008 · function

```
VULKAN_HPP_NAMESPACE::uniqueToRaw::__anone82b01d90202( UniqueType const & handle )
```

Лямбда AST · строки 1008–1008

```
1008 Захват лямбды — []
1008 Возвращает handle.get()
```

<a id="sym-1943434"></a>

## VULKAN_HPP_NAMESPACE::swap

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1013 · function

```
VULKAN_HPP_INLINE void VULKAN_HPP_NAMESPACE::swap(UniqueHandle<Type,Dispatch> & lhs,UniqueHandle<Type,Dispatch> & rhs)
```

Передаёт управление lhs.swap с аргументами  rhs . Сам вызов записан как отдельная инструкция.

Границы Ctags · строки 1013–1016

```
1015 Вызывает lhs.swap( rhs )
```

<a id="sym-1943435"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderBase::DispatchLoaderBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1863 · prototype

```
VULKAN_HPP_NAMESPACE::detail::DispatchLoaderBase::DispatchLoaderBase()
```

Явное объявление · строки 1863–1863

```
Специальная функция объявлена с = default. Реализацию формирует компилятор по правилам C++ для членов и базовых классов.
```

<a id="sym-1943436"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderBase::DispatchLoaderBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1864 · function

```
VULKAN_HPP_NAMESPACE::detail::DispatchLoaderBase::DispatchLoaderBase(std::nullptr_t)
```

Границы Ctags · строки 1864–1869

```
1868 Пустое тело функции.
```

<a id="sym-1943437"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderBase::getVkHeaderVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1872 · function

```
size_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderBase::getVkHeaderVersion() const
```

AST · строки 1872–1876

```
1874 Вызывает VULKAN_HPP_ASSERT( m_valid )
1875 Возвращает vkHeaderVersion
```

<a id="sym-1943438"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1891 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateInstance(const VkInstanceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkInstance * pInstance) const
```

AST · строки 1891–1894

```
1893 Возвращает ::vkCreateInstance( pCreateInfo, pAllocator, pInstance )
```

<a id="sym-1943439"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyInstance

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1896 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyInstance(VkInstance instance,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 1896–1899

```
1898 Возвращает ::vkDestroyInstance( instance, pAllocator )
```

<a id="sym-1943440"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDevices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1901 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDevices(VkInstance instance,uint32_t * pPhysicalDeviceCount,VkPhysicalDevice * pPhysicalDevices) const
```

AST · строки 1901–1904

```
1903 Возвращает ::vkEnumeratePhysicalDevices( instance, pPhysicalDeviceCount, pPhysicalDevices )
```

<a id="sym-1943441"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1906 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFeatures(VkPhysicalDevice physicalDevice,VkPhysicalDeviceFeatures * pFeatures) const
```

AST · строки 1906–1909

```
1908 Возвращает ::vkGetPhysicalDeviceFeatures( physicalDevice, pFeatures )
```

<a id="sym-1943442"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1911 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFormatProperties(VkPhysicalDevice physicalDevice,VkFormat format,VkFormatProperties * pFormatProperties) const
```

AST · строки 1911–1916

```
1915 Возвращает ::vkGetPhysicalDeviceFormatProperties( physicalDevice, format, pFormatProperties )
```

<a id="sym-1943443"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1918 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceImageFormatProperties(VkPhysicalDevice physicalDevice,VkFormat format,VkImageType type,VkImageTiling tiling,VkImageUsageFlags usage,VkImageCreateFlags flags,VkImageFormatProperties * pImageFormatProperties) const
```

AST · строки 1918–1927

```
1926 Возвращает ::vkGetPhysicalDeviceImageFormatProperties( physicalDevice, format, type, tiling, usage, flags, pImageFormatProperties )
```

<a id="sym-1943444"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1929 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceProperties(VkPhysicalDevice physicalDevice,VkPhysicalDeviceProperties * pProperties) const
```

AST · строки 1929–1932

```
1931 Возвращает ::vkGetPhysicalDeviceProperties( physicalDevice, pProperties )
```

<a id="sym-1943445"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1934 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyProperties(VkPhysicalDevice physicalDevice,uint32_t * pQueueFamilyPropertyCount,VkQueueFamilyProperties * pQueueFamilyProperties) const
```

AST · строки 1934–1939

```
1938 Возвращает ::vkGetPhysicalDeviceQueueFamilyProperties( physicalDevice, pQueueFamilyPropertyCount, pQueueFamilyProperties )
```

<a id="sym-1943446"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMemoryProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1941 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMemoryProperties(VkPhysicalDevice physicalDevice,VkPhysicalDeviceMemoryProperties * pMemoryProperties) const
```

AST · строки 1941–1945

```
1944 Возвращает ::vkGetPhysicalDeviceMemoryProperties( physicalDevice, pMemoryProperties )
```

<a id="sym-1943447"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetInstanceProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1947 · function

```
PFN_vkVoidFunction VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetInstanceProcAddr(VkInstance instance,const char * pName) const
```

AST · строки 1947–1950

```
1949 Возвращает ::vkGetInstanceProcAddr( instance, pName )
```

<a id="sym-1943448"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceProcAddr

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1952 · function

```
PFN_vkVoidFunction VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceProcAddr(VkDevice device,const char * pName) const
```

AST · строки 1952–1955

```
1954 Возвращает ::vkGetDeviceProcAddr( device, pName )
```

<a id="sym-1943449"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1957 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDevice(VkPhysicalDevice physicalDevice,const VkDeviceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDevice * pDevice) const
```

AST · строки 1957–1963

```
1962 Возвращает ::vkCreateDevice( physicalDevice, pCreateInfo, pAllocator, pDevice )
```

<a id="sym-1943450"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDevice

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1965 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDevice(VkDevice device,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 1965–1968

```
1967 Возвращает ::vkDestroyDevice( device, pAllocator )
```

<a id="sym-1943451"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateInstanceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1970 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateInstanceExtensionProperties(const char * pLayerName,uint32_t * pPropertyCount,VkExtensionProperties * pProperties) const
```

AST · строки 1970–1975

```
1974 Возвращает ::vkEnumerateInstanceExtensionProperties( pLayerName, pPropertyCount, pProperties )
```

<a id="sym-1943452"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateDeviceExtensionProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1977 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateDeviceExtensionProperties(VkPhysicalDevice physicalDevice,const char * pLayerName,uint32_t * pPropertyCount,VkExtensionProperties * pProperties) const
```

AST · строки 1977–1983

```
1982 Возвращает ::vkEnumerateDeviceExtensionProperties( physicalDevice, pLayerName, pPropertyCount, pProperties )
```

<a id="sym-1943453"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateInstanceLayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1985 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateInstanceLayerProperties(uint32_t * pPropertyCount,VkLayerProperties * pProperties) const
```

AST · строки 1985–1988

```
1987 Возвращает ::vkEnumerateInstanceLayerProperties( pPropertyCount, pProperties )
```

<a id="sym-1943454"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateDeviceLayerProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1990 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateDeviceLayerProperties(VkPhysicalDevice physicalDevice,uint32_t * pPropertyCount,VkLayerProperties * pProperties) const
```

AST · строки 1990–1995

```
1994 Возвращает ::vkEnumerateDeviceLayerProperties( physicalDevice, pPropertyCount, pProperties )
```

<a id="sym-1943455"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceQueue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 1997 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceQueue(VkDevice device,uint32_t queueFamilyIndex,uint32_t queueIndex,VkQueue * pQueue) const
```

AST · строки 1997–2000

```
1999 Возвращает ::vkGetDeviceQueue( device, queueFamilyIndex, queueIndex, pQueue )
```

<a id="sym-1943456"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueSubmit

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2002 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueSubmit(VkQueue queue,uint32_t submitCount,const VkSubmitInfo * pSubmits,VkFence fence) const
```

AST · строки 2002–2005

```
2004 Возвращает ::vkQueueSubmit( queue, submitCount, pSubmits, fence )
```

<a id="sym-1943457"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueWaitIdle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2007 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueWaitIdle(VkQueue queue) const
```

AST · строки 2007–2010

```
2009 Возвращает ::vkQueueWaitIdle( queue )
```

<a id="sym-1943458"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDeviceWaitIdle

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2012 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDeviceWaitIdle(VkDevice device) const
```

AST · строки 2012–2015

```
2014 Возвращает ::vkDeviceWaitIdle( device )
```

<a id="sym-1943459"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAllocateMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2017 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAllocateMemory(VkDevice device,const VkMemoryAllocateInfo * pAllocateInfo,const VkAllocationCallbacks * pAllocator,VkDeviceMemory * pMemory) const
```

AST · строки 2017–2023

```
2022 Возвращает ::vkAllocateMemory( device, pAllocateInfo, pAllocator, pMemory )
```

<a id="sym-1943460"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFreeMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2025 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFreeMemory(VkDevice device,VkDeviceMemory memory,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2025–2028

```
2027 Возвращает ::vkFreeMemory( device, memory, pAllocator )
```

<a id="sym-1943461"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMapMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2030 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMapMemory(VkDevice device,VkDeviceMemory memory,VkDeviceSize offset,VkDeviceSize size,VkMemoryMapFlags flags,void ** ppData) const
```

AST · строки 2030–2034

```
2033 Возвращает ::vkMapMemory( device, memory, offset, size, flags, ppData )
```

<a id="sym-1943462"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnmapMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2036 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnmapMemory(VkDevice device,VkDeviceMemory memory) const
```

AST · строки 2036–2039

```
2038 Возвращает ::vkUnmapMemory( device, memory )
```

<a id="sym-1943463"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFlushMappedMemoryRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2041 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFlushMappedMemoryRanges(VkDevice device,uint32_t memoryRangeCount,const VkMappedMemoryRange * pMemoryRanges) const
```

AST · строки 2041–2044

```
2043 Возвращает ::vkFlushMappedMemoryRanges( device, memoryRangeCount, pMemoryRanges )
```

<a id="sym-1943464"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkInvalidateMappedMemoryRanges

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2046 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkInvalidateMappedMemoryRanges(VkDevice device,uint32_t memoryRangeCount,const VkMappedMemoryRange * pMemoryRanges) const
```

AST · строки 2046–2049

```
2048 Возвращает ::vkInvalidateMappedMemoryRanges( device, memoryRangeCount, pMemoryRanges )
```

<a id="sym-1943465"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceMemoryCommitment

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2051 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceMemoryCommitment(VkDevice device,VkDeviceMemory memory,VkDeviceSize * pCommittedMemoryInBytes) const
```

AST · строки 2051–2054

```
2053 Возвращает ::vkGetDeviceMemoryCommitment( device, memory, pCommittedMemoryInBytes )
```

<a id="sym-1943466"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindBufferMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2056 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindBufferMemory(VkDevice device,VkBuffer buffer,VkDeviceMemory memory,VkDeviceSize memoryOffset) const
```

AST · строки 2056–2059

```
2058 Возвращает ::vkBindBufferMemory( device, buffer, memory, memoryOffset )
```

<a id="sym-1943467"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindImageMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2061 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindImageMemory(VkDevice device,VkImage image,VkDeviceMemory memory,VkDeviceSize memoryOffset) const
```

AST · строки 2061–2064

```
2063 Возвращает ::vkBindImageMemory( device, image, memory, memoryOffset )
```

<a id="sym-1943468"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2066 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferMemoryRequirements(VkDevice device,VkBuffer buffer,VkMemoryRequirements * pMemoryRequirements) const
```

AST · строки 2066–2069

```
2068 Возвращает ::vkGetBufferMemoryRequirements( device, buffer, pMemoryRequirements )
```

<a id="sym-1943469"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2071 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageMemoryRequirements(VkDevice device,VkImage image,VkMemoryRequirements * pMemoryRequirements) const
```

AST · строки 2071–2074

```
2073 Возвращает ::vkGetImageMemoryRequirements( device, image, pMemoryRequirements )
```

<a id="sym-1943470"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSparseMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2076 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSparseMemoryRequirements(VkDevice device,VkImage image,uint32_t * pSparseMemoryRequirementCount,VkSparseImageMemoryRequirements * pSparseMemoryRequirements) const
```

AST · строки 2076–2082

```
2081 Возвращает ::vkGetImageSparseMemoryRequirements( device, image, pSparseMemoryRequirementCount, pSparseMemoryRequirements )
```

<a id="sym-1943471"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSparseImageFormatProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2084 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSparseImageFormatProperties(VkPhysicalDevice physicalDevice,VkFormat format,VkImageType type,VkSampleCountFlagBits samples,VkImageUsageFlags usage,VkImageTiling tiling,uint32_t * pPropertyCount,VkSparseImageFormatProperties * pProperties) const
```

AST · строки 2084–2094

```
2093 Возвращает ::vkGetPhysicalDeviceSparseImageFormatProperties( physicalDevice, format, type, samples, usage, tiling, pPropertyCount, pProperties )
```

<a id="sym-1943472"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueBindSparse

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2096 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueBindSparse(VkQueue queue,uint32_t bindInfoCount,const VkBindSparseInfo * pBindInfo,VkFence fence) const
```

AST · строки 2096–2099

```
2098 Возвращает ::vkQueueBindSparse( queue, bindInfoCount, pBindInfo, fence )
```

<a id="sym-1943473"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2101 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateFence(VkDevice device,const VkFenceCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkFence * pFence) const
```

AST · строки 2101–2107

```
2106 Возвращает ::vkCreateFence( device, pCreateInfo, pAllocator, pFence )
```

<a id="sym-1943474"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyFence

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2109 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyFence(VkDevice device,VkFence fence,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2109–2112

```
2111 Возвращает ::vkDestroyFence( device, fence, pAllocator )
```

<a id="sym-1943475"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2114 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetFences(VkDevice device,uint32_t fenceCount,const VkFence * pFences) const
```

AST · строки 2114–2117

```
2116 Возвращает ::vkResetFences( device, fenceCount, pFences )
```

<a id="sym-1943476"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetFenceStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2119 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetFenceStatus(VkDevice device,VkFence fence) const
```

AST · строки 2119–2122

```
2121 Возвращает ::vkGetFenceStatus( device, fence )
```

<a id="sym-1943477"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitForFences

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2124 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitForFences(VkDevice device,uint32_t fenceCount,const VkFence * pFences,VkBool32 waitAll,uint64_t timeout) const
```

AST · строки 2124–2127

```
2126 Возвращает ::vkWaitForFences( device, fenceCount, pFences, waitAll, timeout )
```

<a id="sym-1943478"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2129 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSemaphore(VkDevice device,const VkSemaphoreCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSemaphore * pSemaphore) const
```

AST · строки 2129–2135

```
2134 Возвращает ::vkCreateSemaphore( device, pCreateInfo, pAllocator, pSemaphore )
```

<a id="sym-1943479"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2137 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySemaphore(VkDevice device,VkSemaphore semaphore,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2137–2140

```
2139 Возвращает ::vkDestroySemaphore( device, semaphore, pAllocator )
```

<a id="sym-1943480"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2142 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateQueryPool(VkDevice device,const VkQueryPoolCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkQueryPool * pQueryPool) const
```

AST · строки 2142–2148

```
2147 Возвращает ::vkCreateQueryPool( device, pCreateInfo, pAllocator, pQueryPool )
```

<a id="sym-1943481"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2150 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyQueryPool(VkDevice device,VkQueryPool queryPool,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2150–2153

```
2152 Возвращает ::vkDestroyQueryPool( device, queryPool, pAllocator )
```

<a id="sym-1943482"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetQueryPoolResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2155 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetQueryPoolResults(VkDevice device,VkQueryPool queryPool,uint32_t firstQuery,uint32_t queryCount,size_t dataSize,void * pData,VkDeviceSize stride,VkQueryResultFlags flags) const
```

AST · строки 2155–2165

```
2164 Возвращает ::vkGetQueryPoolResults( device, queryPool, firstQuery, queryCount, dataSize, pData, stride, flags )
```

<a id="sym-1943483"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2167 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateBuffer(VkDevice device,const VkBufferCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkBuffer * pBuffer) const
```

AST · строки 2167–2173

```
2172 Возвращает ::vkCreateBuffer( device, pCreateInfo, pAllocator, pBuffer )
```

<a id="sym-1943484"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2175 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyBuffer(VkDevice device,VkBuffer buffer,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2175–2178

```
2177 Возвращает ::vkDestroyBuffer( device, buffer, pAllocator )
```

<a id="sym-1943485"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2180 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateImage(VkDevice device,const VkImageCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkImage * pImage) const
```

AST · строки 2180–2186

```
2185 Возвращает ::vkCreateImage( device, pCreateInfo, pAllocator, pImage )
```

<a id="sym-1943486"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2188 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyImage(VkDevice device,VkImage image,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2188–2191

```
2190 Возвращает ::vkDestroyImage( device, image, pAllocator )
```

<a id="sym-1943487"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2193 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSubresourceLayout(VkDevice device,VkImage image,const VkImageSubresource * pSubresource,VkSubresourceLayout * pLayout) const
```

AST · строки 2193–2199

```
2198 Возвращает ::vkGetImageSubresourceLayout( device, image, pSubresource, pLayout )
```

<a id="sym-1943488"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2201 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateImageView(VkDevice device,const VkImageViewCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkImageView * pView) const
```

AST · строки 2201–2207

```
2206 Возвращает ::vkCreateImageView( device, pCreateInfo, pAllocator, pView )
```

<a id="sym-1943489"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyImageView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2209 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyImageView(VkDevice device,VkImageView imageView,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2209–2212

```
2211 Возвращает ::vkDestroyImageView( device, imageView, pAllocator )
```

<a id="sym-1943490"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2214 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCommandPool(VkDevice device,const VkCommandPoolCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkCommandPool * pCommandPool) const
```

AST · строки 2214–2220

```
2219 Возвращает ::vkCreateCommandPool( device, pCreateInfo, pAllocator, pCommandPool )
```

<a id="sym-1943491"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2222 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCommandPool(VkDevice device,VkCommandPool commandPool,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2222–2225

```
2224 Возвращает ::vkDestroyCommandPool( device, commandPool, pAllocator )
```

<a id="sym-1943492"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2227 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetCommandPool(VkDevice device,VkCommandPool commandPool,VkCommandPoolResetFlags flags) const
```

AST · строки 2227–2230

```
2229 Возвращает ::vkResetCommandPool( device, commandPool, flags )
```

<a id="sym-1943493"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAllocateCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2232 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAllocateCommandBuffers(VkDevice device,const VkCommandBufferAllocateInfo * pAllocateInfo,VkCommandBuffer * pCommandBuffers) const
```

AST · строки 2232–2237

```
2236 Возвращает ::vkAllocateCommandBuffers( device, pAllocateInfo, pCommandBuffers )
```

<a id="sym-1943494"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFreeCommandBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2239 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFreeCommandBuffers(VkDevice device,VkCommandPool commandPool,uint32_t commandBufferCount,const VkCommandBuffer * pCommandBuffers) const
```

AST · строки 2239–2245

```
2244 Возвращает ::vkFreeCommandBuffers( device, commandPool, commandBufferCount, pCommandBuffers )
```

<a id="sym-1943495"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBeginCommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2247 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBeginCommandBuffer(VkCommandBuffer commandBuffer,const VkCommandBufferBeginInfo * pBeginInfo) const
```

AST · строки 2247–2250

```
2249 Возвращает ::vkBeginCommandBuffer( commandBuffer, pBeginInfo )
```

<a id="sym-1943496"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEndCommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2252 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEndCommandBuffer(VkCommandBuffer commandBuffer) const
```

AST · строки 2252–2255

```
2254 Возвращает ::vkEndCommandBuffer( commandBuffer )
```

<a id="sym-1943497"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetCommandBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2257 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetCommandBuffer(VkCommandBuffer commandBuffer,VkCommandBufferResetFlags flags) const
```

AST · строки 2257–2260

```
2259 Возвращает ::vkResetCommandBuffer( commandBuffer, flags )
```

<a id="sym-1943498"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2262 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBuffer(VkCommandBuffer commandBuffer,VkBuffer srcBuffer,VkBuffer dstBuffer,uint32_t regionCount,const VkBufferCopy * pRegions) const
```

AST · строки 2262–2266

```
2265 Возвращает ::vkCmdCopyBuffer( commandBuffer, srcBuffer, dstBuffer, regionCount, pRegions )
```

<a id="sym-1943499"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2268 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImage(VkCommandBuffer commandBuffer,VkImage srcImage,VkImageLayout srcImageLayout,VkImage dstImage,VkImageLayout dstImageLayout,uint32_t regionCount,const VkImageCopy * pRegions) const
```

AST · строки 2268–2277

```
2276 Возвращает ::vkCmdCopyImage( commandBuffer, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions )
```

<a id="sym-1943500"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBufferToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2279 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBufferToImage(VkCommandBuffer commandBuffer,VkBuffer srcBuffer,VkImage dstImage,VkImageLayout dstImageLayout,uint32_t regionCount,const VkBufferImageCopy * pRegions) const
```

AST · строки 2279–2287

```
2286 Возвращает ::vkCmdCopyBufferToImage( commandBuffer, srcBuffer, dstImage, dstImageLayout, regionCount, pRegions )
```

<a id="sym-1943501"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImageToBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2289 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImageToBuffer(VkCommandBuffer commandBuffer,VkImage srcImage,VkImageLayout srcImageLayout,VkBuffer dstBuffer,uint32_t regionCount,const VkBufferImageCopy * pRegions) const
```

AST · строки 2289–2297

```
2296 Возвращает ::vkCmdCopyImageToBuffer( commandBuffer, srcImage, srcImageLayout, dstBuffer, regionCount, pRegions )
```

<a id="sym-1943502"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdUpdateBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2299 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdUpdateBuffer(VkCommandBuffer commandBuffer,VkBuffer dstBuffer,VkDeviceSize dstOffset,VkDeviceSize dataSize,const void * pData) const
```

AST · строки 2299–2303

```
2302 Возвращает ::vkCmdUpdateBuffer( commandBuffer, dstBuffer, dstOffset, dataSize, pData )
```

<a id="sym-1943503"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdFillBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2306 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdFillBuffer(VkCommandBuffer commandBuffer,VkBuffer dstBuffer,VkDeviceSize dstOffset,VkDeviceSize size,uint32_t data) const
```

AST · строки 2306–2309

```
2308 Возвращает ::vkCmdFillBuffer( commandBuffer, dstBuffer, dstOffset, size, data )
```

<a id="sym-1943504"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPipelineBarrier

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2311 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPipelineBarrier(VkCommandBuffer commandBuffer,VkPipelineStageFlags srcStageMask,VkPipelineStageFlags dstStageMask,VkDependencyFlags dependencyFlags,uint32_t memoryBarrierCount,const VkMemoryBarrier * pMemoryBarriers,uint32_t bufferMemoryBarrierCount,const VkBufferMemoryBarrier * pBufferMemoryBarriers,uint32_t imageMemoryBarrierCount,const VkImageMemoryBarrier * pImageMemoryBarriers) const
```

AST · строки 2311–2332

```
2322 Возвращает ::vkCmdPipelineBarrier( commandBuffer, srcStageMask, dstStageMask, dependencyFlags, memoryBarrierCount, pMemoryBarriers, bufferMemoryBarrierCount, pBufferMemoryBarriers, imageMemoryBarrierCount, pImageMemoryBarriers )
```

<a id="sym-1943505"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2334 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginQuery(VkCommandBuffer commandBuffer,VkQueryPool queryPool,uint32_t query,VkQueryControlFlags flags) const
```

AST · строки 2334–2337

```
2336 Возвращает ::vkCmdBeginQuery( commandBuffer, queryPool, query, flags )
```

<a id="sym-1943506"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndQuery

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2339 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndQuery(VkCommandBuffer commandBuffer,VkQueryPool queryPool,uint32_t query) const
```

AST · строки 2339–2342

```
2341 Возвращает ::vkCmdEndQuery( commandBuffer, queryPool, query )
```

<a id="sym-1943507"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResetQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2344 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResetQueryPool(VkCommandBuffer commandBuffer,VkQueryPool queryPool,uint32_t firstQuery,uint32_t queryCount) const
```

AST · строки 2344–2347

```
2346 Возвращает ::vkCmdResetQueryPool( commandBuffer, queryPool, firstQuery, queryCount )
```

<a id="sym-1943508"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteTimestamp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2349 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteTimestamp(VkCommandBuffer commandBuffer,VkPipelineStageFlagBits pipelineStage,VkQueryPool queryPool,uint32_t query) const
```

AST · строки 2349–2355

```
2354 Возвращает ::vkCmdWriteTimestamp( commandBuffer, pipelineStage, queryPool, query )
```

<a id="sym-1943509"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyQueryPoolResults

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2357 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyQueryPoolResults(VkCommandBuffer commandBuffer,VkQueryPool queryPool,uint32_t firstQuery,uint32_t queryCount,VkBuffer dstBuffer,VkDeviceSize dstOffset,VkDeviceSize stride,VkQueryResultFlags flags) const
```

AST · строки 2357–2367

```
2366 Возвращает ::vkCmdCopyQueryPoolResults( commandBuffer, queryPool, firstQuery, queryCount, dstBuffer, dstOffset, stride, flags )
```

<a id="sym-1943510"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdExecuteCommands

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2369 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdExecuteCommands(VkCommandBuffer commandBuffer,uint32_t commandBufferCount,const VkCommandBuffer * pCommandBuffers) const
```

AST · строки 2369–2372

```
2371 Возвращает ::vkCmdExecuteCommands( commandBuffer, commandBufferCount, pCommandBuffers )
```

<a id="sym-1943511"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2374 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateEvent(VkDevice device,const VkEventCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkEvent * pEvent) const
```

AST · строки 2374–2380

```
2379 Возвращает ::vkCreateEvent( device, pCreateInfo, pAllocator, pEvent )
```

<a id="sym-1943512"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2382 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyEvent(VkDevice device,VkEvent event,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2382–2385

```
2384 Возвращает ::vkDestroyEvent( device, event, pAllocator )
```

<a id="sym-1943513"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetEventStatus

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2387 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetEventStatus(VkDevice device,VkEvent event) const
```

AST · строки 2387–2390

```
2389 Возвращает ::vkGetEventStatus( device, event )
```

<a id="sym-1943514"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2392 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetEvent(VkDevice device,VkEvent event) const
```

AST · строки 2392–2395

```
2394 Возвращает ::vkSetEvent( device, event )
```

<a id="sym-1943515"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2397 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetEvent(VkDevice device,VkEvent event) const
```

AST · строки 2397–2400

```
2399 Возвращает ::vkResetEvent( device, event )
```

<a id="sym-1943516"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2402 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateBufferView(VkDevice device,const VkBufferViewCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkBufferView * pView) const
```

AST · строки 2402–2408

```
2407 Возвращает ::vkCreateBufferView( device, pCreateInfo, pAllocator, pView )
```

<a id="sym-1943517"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyBufferView

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2410 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyBufferView(VkDevice device,VkBufferView bufferView,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2410–2413

```
2412 Возвращает ::vkDestroyBufferView( device, bufferView, pAllocator )
```

<a id="sym-1943518"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2415 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateShaderModule(VkDevice device,const VkShaderModuleCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkShaderModule * pShaderModule) const
```

AST · строки 2415–2421

```
2420 Возвращает ::vkCreateShaderModule( device, pCreateInfo, pAllocator, pShaderModule )
```

<a id="sym-1943519"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyShaderModule

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2423 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyShaderModule(VkDevice device,VkShaderModule shaderModule,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2423–2426

```
2425 Возвращает ::vkDestroyShaderModule( device, shaderModule, pAllocator )
```

<a id="sym-1943520"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2428 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePipelineCache(VkDevice device,const VkPipelineCacheCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkPipelineCache * pPipelineCache) const
```

AST · строки 2428–2434

```
2433 Возвращает ::vkCreatePipelineCache( device, pCreateInfo, pAllocator, pPipelineCache )
```

<a id="sym-1943521"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPipelineCache

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2436 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPipelineCache(VkDevice device,VkPipelineCache pipelineCache,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2436–2439

```
2438 Возвращает ::vkDestroyPipelineCache( device, pipelineCache, pAllocator )
```

<a id="sym-1943522"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineCacheData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2441 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineCacheData(VkDevice device,VkPipelineCache pipelineCache,size_t * pDataSize,void * pData) const
```

AST · строки 2441–2444

```
2443 Возвращает ::vkGetPipelineCacheData( device, pipelineCache, pDataSize, pData )
```

<a id="sym-1943523"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMergePipelineCaches

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2447 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMergePipelineCaches(VkDevice device,VkPipelineCache dstCache,uint32_t srcCacheCount,const VkPipelineCache * pSrcCaches) const
```

AST · строки 2447–2450

```
2449 Возвращает ::vkMergePipelineCaches( device, dstCache, srcCacheCount, pSrcCaches )
```

<a id="sym-1943524"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateComputePipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2452 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateComputePipelines(VkDevice device,VkPipelineCache pipelineCache,uint32_t createInfoCount,const VkComputePipelineCreateInfo * pCreateInfos,const VkAllocationCallbacks * pAllocator,VkPipeline * pPipelines) const
```

AST · строки 2452–2460

```
2459 Возвращает ::vkCreateComputePipelines( device, pipelineCache, createInfoCount, pCreateInfos, pAllocator, pPipelines )
```

<a id="sym-1943525"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2462 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPipeline(VkDevice device,VkPipeline pipeline,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2462–2465

```
2464 Возвращает ::vkDestroyPipeline( device, pipeline, pAllocator )
```

<a id="sym-1943526"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2467 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePipelineLayout(VkDevice device,const VkPipelineLayoutCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkPipelineLayout * pPipelineLayout) const
```

AST · строки 2467–2473

```
2472 Возвращает ::vkCreatePipelineLayout( device, pCreateInfo, pAllocator, pPipelineLayout )
```

<a id="sym-1943527"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPipelineLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2475 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPipelineLayout(VkDevice device,VkPipelineLayout pipelineLayout,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2475–2478

```
2477 Возвращает ::vkDestroyPipelineLayout( device, pipelineLayout, pAllocator )
```

<a id="sym-1943528"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2480 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSampler(VkDevice device,const VkSamplerCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSampler * pSampler) const
```

AST · строки 2480–2486

```
2485 Возвращает ::vkCreateSampler( device, pCreateInfo, pAllocator, pSampler )
```

<a id="sym-1943529"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySampler

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2488 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySampler(VkDevice device,VkSampler sampler,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2488–2491

```
2490 Возвращает ::vkDestroySampler( device, sampler, pAllocator )
```

<a id="sym-1943530"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2493 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorSetLayout(VkDevice device,const VkDescriptorSetLayoutCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDescriptorSetLayout * pSetLayout) const
```

AST · строки 2493–2499

```
2498 Возвращает ::vkCreateDescriptorSetLayout( device, pCreateInfo, pAllocator, pSetLayout )
```

<a id="sym-1943531"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorSetLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2501 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorSetLayout(VkDevice device,VkDescriptorSetLayout descriptorSetLayout,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2501–2506

```
2505 Возвращает ::vkDestroyDescriptorSetLayout( device, descriptorSetLayout, pAllocator )
```

<a id="sym-1943532"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2508 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorPool(VkDevice device,const VkDescriptorPoolCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDescriptorPool * pDescriptorPool) const
```

AST · строки 2508–2514

```
2513 Возвращает ::vkCreateDescriptorPool( device, pCreateInfo, pAllocator, pDescriptorPool )
```

<a id="sym-1943533"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2516 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorPool(VkDevice device,VkDescriptorPool descriptorPool,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2516–2519

```
2518 Возвращает ::vkDestroyDescriptorPool( device, descriptorPool, pAllocator )
```

<a id="sym-1943534"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetDescriptorPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2521 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetDescriptorPool(VkDevice device,VkDescriptorPool descriptorPool,VkDescriptorPoolResetFlags flags) const
```

AST · строки 2521–2524

```
2523 Возвращает ::vkResetDescriptorPool( device, descriptorPool, flags )
```

<a id="sym-1943535"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAllocateDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2526 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAllocateDescriptorSets(VkDevice device,const VkDescriptorSetAllocateInfo * pAllocateInfo,VkDescriptorSet * pDescriptorSets) const
```

AST · строки 2526–2531

```
2530 Возвращает ::vkAllocateDescriptorSets( device, pAllocateInfo, pDescriptorSets )
```

<a id="sym-1943536"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFreeDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2533 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkFreeDescriptorSets(VkDevice device,VkDescriptorPool descriptorPool,uint32_t descriptorSetCount,const VkDescriptorSet * pDescriptorSets) const
```

AST · строки 2533–2539

```
2538 Возвращает ::vkFreeDescriptorSets( device, descriptorPool, descriptorSetCount, pDescriptorSets )
```

<a id="sym-1943537"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2541 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateDescriptorSets(VkDevice device,uint32_t descriptorWriteCount,const VkWriteDescriptorSet * pDescriptorWrites,uint32_t descriptorCopyCount,const VkCopyDescriptorSet * pDescriptorCopies) const
```

AST · строки 2541–2548

```
2547 Возвращает ::vkUpdateDescriptorSets( device, descriptorWriteCount, pDescriptorWrites, descriptorCopyCount, pDescriptorCopies )
```

<a id="sym-1943538"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindPipeline

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2550 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindPipeline(VkCommandBuffer commandBuffer,VkPipelineBindPoint pipelineBindPoint,VkPipeline pipeline) const
```

AST · строки 2550–2553

```
2552 Возвращает ::vkCmdBindPipeline( commandBuffer, pipelineBindPoint, pipeline )
```

<a id="sym-1943539"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindDescriptorSets

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2555 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindDescriptorSets(VkCommandBuffer commandBuffer,VkPipelineBindPoint pipelineBindPoint,VkPipelineLayout layout,uint32_t firstSet,uint32_t descriptorSetCount,const VkDescriptorSet * pDescriptorSets,uint32_t dynamicOffsetCount,const uint32_t * pDynamicOffsets) const
```

AST · строки 2555–2566

```
2564 Возвращает ::vkCmdBindDescriptorSets( commandBuffer, pipelineBindPoint, layout, firstSet, descriptorSetCount, pDescriptorSets, dynamicOffsetCount, pDynamicOffsets )
```

<a id="sym-1943540"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdClearColorImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2568 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdClearColorImage(VkCommandBuffer commandBuffer,VkImage image,VkImageLayout imageLayout,const VkClearColorValue * pColor,uint32_t rangeCount,const VkImageSubresourceRange * pRanges) const
```

AST · строки 2568–2576

```
2575 Возвращает ::vkCmdClearColorImage( commandBuffer, image, imageLayout, pColor, rangeCount, pRanges )
```

<a id="sym-1943541"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatch

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2578 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatch(VkCommandBuffer commandBuffer,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

AST · строки 2578–2581

```
2580 Возвращает ::vkCmdDispatch( commandBuffer, groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1943542"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2583 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchIndirect(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset) const
```

AST · строки 2583–2586

```
2585 Возвращает ::vkCmdDispatchIndirect( commandBuffer, buffer, offset )
```

<a id="sym-1943543"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2588 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetEvent(VkCommandBuffer commandBuffer,VkEvent event,VkPipelineStageFlags stageMask) const
```

AST · строки 2588–2591

```
2590 Возвращает ::vkCmdSetEvent( commandBuffer, event, stageMask )
```

<a id="sym-1943544"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResetEvent

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2593 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResetEvent(VkCommandBuffer commandBuffer,VkEvent event,VkPipelineStageFlags stageMask) const
```

AST · строки 2593–2596

```
2595 Возвращает ::vkCmdResetEvent( commandBuffer, event, stageMask )
```

<a id="sym-1943545"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWaitEvents

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2598 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWaitEvents(VkCommandBuffer commandBuffer,uint32_t eventCount,const VkEvent * pEvents,VkPipelineStageFlags srcStageMask,VkPipelineStageFlags dstStageMask,uint32_t memoryBarrierCount,const VkMemoryBarrier * pMemoryBarriers,uint32_t bufferMemoryBarrierCount,const VkBufferMemoryBarrier * pBufferMemoryBarriers,uint32_t imageMemoryBarrierCount,const VkImageMemoryBarrier * pImageMemoryBarriers) const
```

AST · строки 2598–2621

```
2610 Возвращает ::vkCmdWaitEvents( commandBuffer, eventCount, pEvents, srcStageMask, dstStageMask, memoryBarrierCount, pMemoryBarriers, bufferMemoryBarrierCount, pBufferMemoryBarriers, imageMemoryBarrierCount, pImageMemoryBarriers )
```

<a id="sym-1943546"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2623 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushConstants(VkCommandBuffer commandBuffer,VkPipelineLayout layout,VkShaderStageFlags stageFlags,uint32_t offset,uint32_t size,const void * pValues) const
```

AST · строки 2623–2631

```
2630 Возвращает ::vkCmdPushConstants( commandBuffer, layout, stageFlags, offset, size, pValues )
```

<a id="sym-1943547"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateGraphicsPipelines

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2633 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateGraphicsPipelines(VkDevice device,VkPipelineCache pipelineCache,uint32_t createInfoCount,const VkGraphicsPipelineCreateInfo * pCreateInfos,const VkAllocationCallbacks * pAllocator,VkPipeline * pPipelines) const
```

AST · строки 2633–2641

```
2640 Возвращает ::vkCreateGraphicsPipelines( device, pipelineCache, createInfoCount, pCreateInfos, pAllocator, pPipelines )
```

<a id="sym-1943548"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2643 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateFramebuffer(VkDevice device,const VkFramebufferCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkFramebuffer * pFramebuffer) const
```

AST · строки 2643–2649

```
2648 Возвращает ::vkCreateFramebuffer( device, pCreateInfo, pAllocator, pFramebuffer )
```

<a id="sym-1943549"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyFramebuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2651 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyFramebuffer(VkDevice device,VkFramebuffer framebuffer,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2651–2654

```
2653 Возвращает ::vkDestroyFramebuffer( device, framebuffer, pAllocator )
```

<a id="sym-1943550"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2656 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRenderPass(VkDevice device,const VkRenderPassCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkRenderPass * pRenderPass) const
```

AST · строки 2656–2662

```
2661 Возвращает ::vkCreateRenderPass( device, pCreateInfo, pAllocator, pRenderPass )
```

<a id="sym-1943551"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2664 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyRenderPass(VkDevice device,VkRenderPass renderPass,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2664–2667

```
2666 Возвращает ::vkDestroyRenderPass( device, renderPass, pAllocator )
```

<a id="sym-1943552"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRenderAreaGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2669 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRenderAreaGranularity(VkDevice device,VkRenderPass renderPass,VkExtent2D * pGranularity) const
```

AST · строки 2669–2672

```
2671 Возвращает ::vkGetRenderAreaGranularity( device, renderPass, pGranularity )
```

<a id="sym-1943553"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2674 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewport(VkCommandBuffer commandBuffer,uint32_t firstViewport,uint32_t viewportCount,const VkViewport * pViewports) const
```

AST · строки 2674–2680

```
2679 Возвращает ::vkCmdSetViewport( commandBuffer, firstViewport, viewportCount, pViewports )
```

<a id="sym-1943554"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetScissor

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2682 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetScissor(VkCommandBuffer commandBuffer,uint32_t firstScissor,uint32_t scissorCount,const VkRect2D * pScissors) const
```

AST · строки 2682–2685

```
2684 Возвращает ::vkCmdSetScissor( commandBuffer, firstScissor, scissorCount, pScissors )
```

<a id="sym-1943555"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetLineWidth

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2687 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetLineWidth(VkCommandBuffer commandBuffer,float lineWidth) const
```

AST · строки 2687–2690

```
2689 Возвращает ::vkCmdSetLineWidth( commandBuffer, lineWidth )
```

<a id="sym-1943556"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBias

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2692 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBias(VkCommandBuffer commandBuffer,float depthBiasConstantFactor,float depthBiasClamp,float depthBiasSlopeFactor) const
```

AST · строки 2692–2698

```
2697 Возвращает ::vkCmdSetDepthBias( commandBuffer, depthBiasConstantFactor, depthBiasClamp, depthBiasSlopeFactor )
```

<a id="sym-1943557"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetBlendConstants

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2700 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetBlendConstants(VkCommandBuffer commandBuffer,const float blendConstants[4]) const
```

AST · строки 2700–2703

```
2702 Возвращает ::vkCmdSetBlendConstants( commandBuffer, blendConstants )
```

<a id="sym-1943558"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBounds

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2705 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBounds(VkCommandBuffer commandBuffer,float minDepthBounds,float maxDepthBounds) const
```

AST · строки 2705–2708

```
2707 Возвращает ::vkCmdSetDepthBounds( commandBuffer, minDepthBounds, maxDepthBounds )
```

<a id="sym-1943559"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilCompareMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2710 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilCompareMask(VkCommandBuffer commandBuffer,VkStencilFaceFlags faceMask,uint32_t compareMask) const
```

AST · строки 2710–2713

```
2712 Возвращает ::vkCmdSetStencilCompareMask( commandBuffer, faceMask, compareMask )
```

<a id="sym-1943560"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilWriteMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2715 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilWriteMask(VkCommandBuffer commandBuffer,VkStencilFaceFlags faceMask,uint32_t writeMask) const
```

AST · строки 2715–2718

```
2717 Возвращает ::vkCmdSetStencilWriteMask( commandBuffer, faceMask, writeMask )
```

<a id="sym-1943561"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilReference

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2720 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilReference(VkCommandBuffer commandBuffer,VkStencilFaceFlags faceMask,uint32_t reference) const
```

AST · строки 2720–2723

```
2722 Возвращает ::vkCmdSetStencilReference( commandBuffer, faceMask, reference )
```

<a id="sym-1943562"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindIndexBuffer

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2725 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindIndexBuffer(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkIndexType indexType) const
```

AST · строки 2725–2728

```
2727 Возвращает ::vkCmdBindIndexBuffer( commandBuffer, buffer, offset, indexType )
```

<a id="sym-1943563"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindVertexBuffers

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2730 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindVertexBuffers(VkCommandBuffer commandBuffer,uint32_t firstBinding,uint32_t bindingCount,const VkBuffer * pBuffers,const VkDeviceSize * pOffsets) const
```

AST · строки 2730–2737

```
2736 Возвращает ::vkCmdBindVertexBuffers( commandBuffer, firstBinding, bindingCount, pBuffers, pOffsets )
```

<a id="sym-1943564"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDraw

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2739 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDraw(VkCommandBuffer commandBuffer,uint32_t vertexCount,uint32_t instanceCount,uint32_t firstVertex,uint32_t firstInstance) const
```

AST · строки 2739–2743

```
2742 Возвращает ::vkCmdDraw( commandBuffer, vertexCount, instanceCount, firstVertex, firstInstance )
```

<a id="sym-1943565"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexed

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2745 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexed(VkCommandBuffer commandBuffer,uint32_t indexCount,uint32_t instanceCount,uint32_t firstIndex,int32_t vertexOffset,uint32_t firstInstance) const
```

AST · строки 2745–2753

```
2752 Возвращает ::vkCmdDrawIndexed( commandBuffer, indexCount, instanceCount, firstIndex, vertexOffset, firstInstance )
```

<a id="sym-1943566"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2756 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirect(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 2756–2759

```
2758 Возвращает ::vkCmdDrawIndirect( commandBuffer, buffer, offset, drawCount, stride )
```

<a id="sym-1943567"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirect

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2761 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirect(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 2761–2765

```
2764 Возвращает ::vkCmdDrawIndexedIndirect( commandBuffer, buffer, offset, drawCount, stride )
```

<a id="sym-1943568"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBlitImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2767 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBlitImage(VkCommandBuffer commandBuffer,VkImage srcImage,VkImageLayout srcImageLayout,VkImage dstImage,VkImageLayout dstImageLayout,uint32_t regionCount,const VkImageBlit * pRegions,VkFilter filter) const
```

AST · строки 2767–2777

```
2776 Возвращает ::vkCmdBlitImage( commandBuffer, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions, filter )
```

<a id="sym-1943569"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdClearDepthStencilImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2779 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdClearDepthStencilImage(VkCommandBuffer commandBuffer,VkImage image,VkImageLayout imageLayout,const VkClearDepthStencilValue * pDepthStencil,uint32_t rangeCount,const VkImageSubresourceRange * pRanges) const
```

AST · строки 2779–2787

```
2786 Возвращает ::vkCmdClearDepthStencilImage( commandBuffer, image, imageLayout, pDepthStencil, rangeCount, pRanges )
```

<a id="sym-1943570"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdClearAttachments

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2789 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdClearAttachments(VkCommandBuffer commandBuffer,uint32_t attachmentCount,const VkClearAttachment * pAttachments,uint32_t rectCount,const VkClearRect * pRects) const
```

AST · строки 2789–2796

```
2795 Возвращает ::vkCmdClearAttachments( commandBuffer, attachmentCount, pAttachments, rectCount, pRects )
```

<a id="sym-1943571"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResolveImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2798 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResolveImage(VkCommandBuffer commandBuffer,VkImage srcImage,VkImageLayout srcImageLayout,VkImage dstImage,VkImageLayout dstImageLayout,uint32_t regionCount,const VkImageResolve * pRegions) const
```

AST · строки 2798–2807

```
2806 Возвращает ::vkCmdResolveImage( commandBuffer, srcImage, srcImageLayout, dstImage, dstImageLayout, regionCount, pRegions )
```

<a id="sym-1943572"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2809 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderPass(VkCommandBuffer commandBuffer,const VkRenderPassBeginInfo * pRenderPassBegin,VkSubpassContents contents) const
```

AST · строки 2809–2814

```
2813 Возвращает ::vkCmdBeginRenderPass( commandBuffer, pRenderPassBegin, contents )
```

<a id="sym-1943573"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdNextSubpass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2816 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdNextSubpass(VkCommandBuffer commandBuffer,VkSubpassContents contents) const
```

AST · строки 2816–2819

```
2818 Возвращает ::vkCmdNextSubpass( commandBuffer, contents )
```

<a id="sym-1943574"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderPass

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2821 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderPass(VkCommandBuffer commandBuffer) const
```

AST · строки 2821–2824

```
2823 Возвращает ::vkCmdEndRenderPass( commandBuffer )
```

<a id="sym-1943575"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateInstanceVersion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2828 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumerateInstanceVersion(uint32_t * pApiVersion) const
```

AST · строки 2828–2831

```
2830 Возвращает ::vkEnumerateInstanceVersion( pApiVersion )
```

<a id="sym-1943576"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindBufferMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2833 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindBufferMemory2(VkDevice device,uint32_t bindInfoCount,const VkBindBufferMemoryInfo * pBindInfos) const
```

AST · строки 2833–2836

```
2835 Возвращает ::vkBindBufferMemory2( device, bindInfoCount, pBindInfos )
```

<a id="sym-1943577"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindImageMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2838 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindImageMemory2(VkDevice device,uint32_t bindInfoCount,const VkBindImageMemoryInfo * pBindInfos) const
```

AST · строки 2838–2841

```
2840 Возвращает ::vkBindImageMemory2( device, bindInfoCount, pBindInfos )
```

<a id="sym-1943578"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupPeerMemoryFeatures

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2843 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupPeerMemoryFeatures(VkDevice device,uint32_t heapIndex,uint32_t localDeviceIndex,uint32_t remoteDeviceIndex,VkPeerMemoryFeatureFlags * pPeerMemoryFeatures) const
```

AST · строки 2843–2850

```
2849 Возвращает ::vkGetDeviceGroupPeerMemoryFeatures( device, heapIndex, localDeviceIndex, remoteDeviceIndex, pPeerMemoryFeatures )
```

<a id="sym-1943579"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDeviceMask

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2852 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDeviceMask(VkCommandBuffer commandBuffer,uint32_t deviceMask) const
```

AST · строки 2852–2855

```
2854 Возвращает ::vkCmdSetDeviceMask( commandBuffer, deviceMask )
```

<a id="sym-1943580"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDeviceGroups

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2857 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDeviceGroups(VkInstance instance,uint32_t * pPhysicalDeviceGroupCount,VkPhysicalDeviceGroupProperties * pPhysicalDeviceGroupProperties) const
```

AST · строки 2857–2862

```
2861 Возвращает ::vkEnumeratePhysicalDeviceGroups( instance, pPhysicalDeviceGroupCount, pPhysicalDeviceGroupProperties )
```

<a id="sym-1943581"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2864 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageMemoryRequirements2(VkDevice device,const VkImageMemoryRequirementsInfo2 * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 2864–2869

```
2868 Возвращает ::vkGetImageMemoryRequirements2( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943582"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2871 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferMemoryRequirements2(VkDevice device,const VkBufferMemoryRequirementsInfo2 * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 2871–2876

```
2875 Возвращает ::vkGetBufferMemoryRequirements2( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943583"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSparseMemoryRequirements2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2878 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSparseMemoryRequirements2(VkDevice device,const VkImageSparseMemoryRequirementsInfo2 * pInfo,uint32_t * pSparseMemoryRequirementCount,VkSparseImageMemoryRequirements2 * pSparseMemoryRequirements) const
```

AST · строки 2878–2884

```
2883 Возвращает ::vkGetImageSparseMemoryRequirements2( device, pInfo, pSparseMemoryRequirementCount, pSparseMemoryRequirements )
```

<a id="sym-1943584"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFeatures2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2886 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFeatures2(VkPhysicalDevice physicalDevice,VkPhysicalDeviceFeatures2 * pFeatures) const
```

AST · строки 2886–2889

```
2888 Возвращает ::vkGetPhysicalDeviceFeatures2( physicalDevice, pFeatures )
```

<a id="sym-1943585"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2891 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceProperties2(VkPhysicalDevice physicalDevice,VkPhysicalDeviceProperties2 * pProperties) const
```

AST · строки 2891–2894

```
2893 Возвращает ::vkGetPhysicalDeviceProperties2( physicalDevice, pProperties )
```

<a id="sym-1943586"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2896 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFormatProperties2(VkPhysicalDevice physicalDevice,VkFormat format,VkFormatProperties2 * pFormatProperties) const
```

AST · строки 2896–2901

```
2900 Возвращает ::vkGetPhysicalDeviceFormatProperties2( physicalDevice, format, pFormatProperties )
```

<a id="sym-1943587"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2903 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceImageFormatProperties2(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceImageFormatInfo2 * pImageFormatInfo,VkImageFormatProperties2 * pImageFormatProperties) const
```

AST · строки 2903–2908

```
2907 Возвращает ::vkGetPhysicalDeviceImageFormatProperties2( physicalDevice, pImageFormatInfo, pImageFormatProperties )
```

<a id="sym-1943588"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2910 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyProperties2(VkPhysicalDevice physicalDevice,uint32_t * pQueueFamilyPropertyCount,VkQueueFamilyProperties2 * pQueueFamilyProperties) const
```

AST · строки 2910–2915

```
2914 Возвращает ::vkGetPhysicalDeviceQueueFamilyProperties2( physicalDevice, pQueueFamilyPropertyCount, pQueueFamilyProperties )
```

<a id="sym-1943589"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMemoryProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2917 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMemoryProperties2(VkPhysicalDevice physicalDevice,VkPhysicalDeviceMemoryProperties2 * pMemoryProperties) const
```

AST · строки 2917–2921

```
2920 Возвращает ::vkGetPhysicalDeviceMemoryProperties2( physicalDevice, pMemoryProperties )
```

<a id="sym-1943590"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSparseImageFormatProperties2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2923 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSparseImageFormatProperties2(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceSparseImageFormatInfo2 * pFormatInfo,uint32_t * pPropertyCount,VkSparseImageFormatProperties2 * pProperties) const
```

AST · строки 2923–2929

```
2928 Возвращает ::vkGetPhysicalDeviceSparseImageFormatProperties2( physicalDevice, pFormatInfo, pPropertyCount, pProperties )
```

<a id="sym-1943591"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTrimCommandPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2931 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTrimCommandPool(VkDevice device,VkCommandPool commandPool,VkCommandPoolTrimFlags flags) const
```

AST · строки 2931–2934

```
2933 Возвращает ::vkTrimCommandPool( device, commandPool, flags )
```

<a id="sym-1943592"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceQueue2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2936 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceQueue2(VkDevice device,const VkDeviceQueueInfo2 * pQueueInfo,VkQueue * pQueue) const
```

AST · строки 2936–2939

```
2938 Возвращает ::vkGetDeviceQueue2( device, pQueueInfo, pQueue )
```

<a id="sym-1943593"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalBufferProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2941 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalBufferProperties(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceExternalBufferInfo * pExternalBufferInfo,VkExternalBufferProperties * pExternalBufferProperties) const
```

AST · строки 2941–2946

```
2945 Возвращает ::vkGetPhysicalDeviceExternalBufferProperties( physicalDevice, pExternalBufferInfo, pExternalBufferProperties )
```

<a id="sym-1943594"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalFenceProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2948 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalFenceProperties(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceExternalFenceInfo * pExternalFenceInfo,VkExternalFenceProperties * pExternalFenceProperties) const
```

AST · строки 2948–2953

```
2952 Возвращает ::vkGetPhysicalDeviceExternalFenceProperties( physicalDevice, pExternalFenceInfo, pExternalFenceProperties )
```

<a id="sym-1943595"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalSemaphoreProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2955 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalSemaphoreProperties(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceExternalSemaphoreInfo * pExternalSemaphoreInfo,VkExternalSemaphoreProperties * pExternalSemaphoreProperties) const
```

AST · строки 2955–2960

```
2959 Возвращает ::vkGetPhysicalDeviceExternalSemaphoreProperties( physicalDevice, pExternalSemaphoreInfo, pExternalSemaphoreProperties )
```

<a id="sym-1943596"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchBase

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2962 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchBase(VkCommandBuffer commandBuffer,uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

AST · строки 2962–2971

```
2970 Возвращает ::vkCmdDispatchBase( commandBuffer, baseGroupX, baseGroupY, baseGroupZ, groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1943597"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2973 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorUpdateTemplate(VkDevice device,const VkDescriptorUpdateTemplateCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDescriptorUpdateTemplate * pDescriptorUpdateTemplate) const
```

AST · строки 2973–2979

```
2978 Возвращает ::vkCreateDescriptorUpdateTemplate( device, pCreateInfo, pAllocator, pDescriptorUpdateTemplate )
```

<a id="sym-1943598"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorUpdateTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2981 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorUpdateTemplate(VkDevice device,VkDescriptorUpdateTemplate descriptorUpdateTemplate,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 2981–2986

```
2985 Возвращает ::vkDestroyDescriptorUpdateTemplate( device, descriptorUpdateTemplate, pAllocator )
```

<a id="sym-1943599"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateDescriptorSetWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2988 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateDescriptorSetWithTemplate(VkDevice device,VkDescriptorSet descriptorSet,VkDescriptorUpdateTemplate descriptorUpdateTemplate,const void * pData) const
```

AST · строки 2988–2994

```
2993 Возвращает ::vkUpdateDescriptorSetWithTemplate( device, descriptorSet, descriptorUpdateTemplate, pData )
```

<a id="sym-1943600"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDescriptorSetLayoutSupport

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 2996 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDescriptorSetLayoutSupport(VkDevice device,const VkDescriptorSetLayoutCreateInfo * pCreateInfo,VkDescriptorSetLayoutSupport * pSupport) const
```

AST · строки 2996–3001

```
3000 Возвращает ::vkGetDescriptorSetLayoutSupport( device, pCreateInfo, pSupport )
```

<a id="sym-1943601"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3003 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSamplerYcbcrConversion(VkDevice device,const VkSamplerYcbcrConversionCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSamplerYcbcrConversion * pYcbcrConversion) const
```

AST · строки 3003–3009

```
3008 Возвращает ::vkCreateSamplerYcbcrConversion( device, pCreateInfo, pAllocator, pYcbcrConversion )
```

<a id="sym-1943602"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySamplerYcbcrConversion

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3011 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySamplerYcbcrConversion(VkDevice device,VkSamplerYcbcrConversion ycbcrConversion,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3011–3016

```
3015 Возвращает ::vkDestroySamplerYcbcrConversion( device, ycbcrConversion, pAllocator )
```

<a id="sym-1943603"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetQueryPool

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3020 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetQueryPool(VkDevice device,VkQueryPool queryPool,uint32_t firstQuery,uint32_t queryCount) const
```

AST · строки 3020–3023

```
3022 Возвращает ::vkResetQueryPool( device, queryPool, firstQuery, queryCount )
```

<a id="sym-1943604"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreCounterValue

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3025 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreCounterValue(VkDevice device,VkSemaphore semaphore,uint64_t * pValue) const
```

AST · строки 3025–3028

```
3027 Возвращает ::vkGetSemaphoreCounterValue( device, semaphore, pValue )
```

<a id="sym-1943605"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitSemaphores

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3030 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitSemaphores(VkDevice device,const VkSemaphoreWaitInfo * pWaitInfo,uint64_t timeout) const
```

AST · строки 3030–3033

```
3032 Возвращает ::vkWaitSemaphores( device, pWaitInfo, timeout )
```

<a id="sym-1943606"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSignalSemaphore

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3035 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSignalSemaphore(VkDevice device,const VkSemaphoreSignalInfo * pSignalInfo) const
```

AST · строки 3035–3038

```
3037 Возвращает ::vkSignalSemaphore( device, pSignalInfo )
```

<a id="sym-1943607"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferDeviceAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3040 · function

```
VkDeviceAddress VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferDeviceAddress(VkDevice device,const VkBufferDeviceAddressInfo * pInfo) const
```

AST · строки 3040–3043

```
3042 Возвращает ::vkGetBufferDeviceAddress( device, pInfo )
```

<a id="sym-1943608"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3045 · function

```
uint64_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferOpaqueCaptureAddress(VkDevice device,const VkBufferDeviceAddressInfo * pInfo) const
```

AST · строки 3045–3048

```
3047 Возвращает ::vkGetBufferOpaqueCaptureAddress( device, pInfo )
```

<a id="sym-1943609"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceMemoryOpaqueCaptureAddress

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3050 · function

```
uint64_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceMemoryOpaqueCaptureAddress(VkDevice device,const VkDeviceMemoryOpaqueCaptureAddressInfo * pInfo) const
```

AST · строки 3050–3053

```
3052 Возвращает ::vkGetDeviceMemoryOpaqueCaptureAddress( device, pInfo )
```

<a id="sym-1943610"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3055 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectCount(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 3055–3064

```
3063 Возвращает ::vkCmdDrawIndirectCount( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943611"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirectCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3066 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirectCount(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 3066–3075

```
3074 Возвращает ::vkCmdDrawIndexedIndirectCount( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943612"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3077 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRenderPass2(VkDevice device,const VkRenderPassCreateInfo2 * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkRenderPass * pRenderPass) const
```

AST · строки 3077–3083

```
3082 Возвращает ::vkCreateRenderPass2( device, pCreateInfo, pAllocator, pRenderPass )
```

<a id="sym-1943613"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3085 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderPass2(VkCommandBuffer commandBuffer,const VkRenderPassBeginInfo * pRenderPassBegin,const VkSubpassBeginInfo * pSubpassBeginInfo) const
```

AST · строки 3085–3090

```
3089 Возвращает ::vkCmdBeginRenderPass2( commandBuffer, pRenderPassBegin, pSubpassBeginInfo )
```

<a id="sym-1943614"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdNextSubpass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3092 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdNextSubpass2(VkCommandBuffer commandBuffer,const VkSubpassBeginInfo * pSubpassBeginInfo,const VkSubpassEndInfo * pSubpassEndInfo) const
```

AST · строки 3092–3097

```
3096 Возвращает ::vkCmdNextSubpass2( commandBuffer, pSubpassBeginInfo, pSubpassEndInfo )
```

<a id="sym-1943615"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderPass2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3099 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderPass2(VkCommandBuffer commandBuffer,const VkSubpassEndInfo * pSubpassEndInfo) const
```

AST · строки 3099–3102

```
3101 Возвращает ::vkCmdEndRenderPass2( commandBuffer, pSubpassEndInfo )
```

<a id="sym-1943616"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceToolProperties

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3106 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceToolProperties(VkPhysicalDevice physicalDevice,uint32_t * pToolCount,VkPhysicalDeviceToolProperties * pToolProperties) const
```

AST · строки 3106–3111

```
3110 Возвращает ::vkGetPhysicalDeviceToolProperties( physicalDevice, pToolCount, pToolProperties )
```

<a id="sym-1943617"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3113 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePrivateDataSlot(VkDevice device,const VkPrivateDataSlotCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkPrivateDataSlot * pPrivateDataSlot) const
```

AST · строки 3113–3119

```
3118 Возвращает ::vkCreatePrivateDataSlot( device, pCreateInfo, pAllocator, pPrivateDataSlot )
```

<a id="sym-1943618"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPrivateDataSlot

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3121 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPrivateDataSlot(VkDevice device,VkPrivateDataSlot privateDataSlot,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3121–3124

```
3123 Возвращает ::vkDestroyPrivateDataSlot( device, privateDataSlot, pAllocator )
```

<a id="sym-1943619"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3126 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetPrivateData(VkDevice device,VkObjectType objectType,uint64_t objectHandle,VkPrivateDataSlot privateDataSlot,uint64_t data) const
```

AST · строки 3126–3130

```
3129 Возвращает ::vkSetPrivateData( device, objectType, objectHandle, privateDataSlot, data )
```

<a id="sym-1943620"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPrivateData

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3132 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPrivateData(VkDevice device,VkObjectType objectType,uint64_t objectHandle,VkPrivateDataSlot privateDataSlot,uint64_t * pData) const
```

AST · строки 3132–3136

```
3135 Возвращает ::vkGetPrivateData( device, objectType, objectHandle, privateDataSlot, pData )
```

<a id="sym-1943621"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPipelineBarrier2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3138 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPipelineBarrier2(VkCommandBuffer commandBuffer,const VkDependencyInfo * pDependencyInfo) const
```

AST · строки 3138–3141

```
3140 Возвращает ::vkCmdPipelineBarrier2( commandBuffer, pDependencyInfo )
```

<a id="sym-1943622"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteTimestamp2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3143 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteTimestamp2(VkCommandBuffer commandBuffer,VkPipelineStageFlags2 stage,VkQueryPool queryPool,uint32_t query) const
```

AST · строки 3143–3146

```
3145 Возвращает ::vkCmdWriteTimestamp2( commandBuffer, stage, queryPool, query )
```

<a id="sym-1943623"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueSubmit2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3148 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueSubmit2(VkQueue queue,uint32_t submitCount,const VkSubmitInfo2 * pSubmits,VkFence fence) const
```

AST · строки 3148–3151

```
3150 Возвращает ::vkQueueSubmit2( queue, submitCount, pSubmits, fence )
```

<a id="sym-1943624"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3153 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBuffer2(VkCommandBuffer commandBuffer,const VkCopyBufferInfo2 * pCopyBufferInfo) const
```

AST · строки 3153–3156

```
3155 Возвращает ::vkCmdCopyBuffer2( commandBuffer, pCopyBufferInfo )
```

<a id="sym-1943625"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3158 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImage2(VkCommandBuffer commandBuffer,const VkCopyImageInfo2 * pCopyImageInfo) const
```

AST · строки 3158–3161

```
3160 Возвращает ::vkCmdCopyImage2( commandBuffer, pCopyImageInfo )
```

<a id="sym-1943626"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBufferToImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3163 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyBufferToImage2(VkCommandBuffer commandBuffer,const VkCopyBufferToImageInfo2 * pCopyBufferToImageInfo) const
```

AST · строки 3163–3166

```
3165 Возвращает ::vkCmdCopyBufferToImage2( commandBuffer, pCopyBufferToImageInfo )
```

<a id="sym-1943627"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImageToBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3168 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyImageToBuffer2(VkCommandBuffer commandBuffer,const VkCopyImageToBufferInfo2 * pCopyImageToBufferInfo) const
```

AST · строки 3168–3171

```
3170 Возвращает ::vkCmdCopyImageToBuffer2( commandBuffer, pCopyImageToBufferInfo )
```

<a id="sym-1943628"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceBufferMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3173 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceBufferMemoryRequirements(VkDevice device,const VkDeviceBufferMemoryRequirements * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 3173–3178

```
3177 Возвращает ::vkGetDeviceBufferMemoryRequirements( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943629"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceImageMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3180 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceImageMemoryRequirements(VkDevice device,const VkDeviceImageMemoryRequirements * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 3180–3185

```
3184 Возвращает ::vkGetDeviceImageMemoryRequirements( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943630"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceImageSparseMemoryRequirements

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3187 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceImageSparseMemoryRequirements(VkDevice device,const VkDeviceImageMemoryRequirements * pInfo,uint32_t * pSparseMemoryRequirementCount,VkSparseImageMemoryRequirements2 * pSparseMemoryRequirements) const
```

AST · строки 3187–3193

```
3192 Возвращает ::vkGetDeviceImageSparseMemoryRequirements( device, pInfo, pSparseMemoryRequirementCount, pSparseMemoryRequirements )
```

<a id="sym-1943631"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3195 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetEvent2(VkCommandBuffer commandBuffer,VkEvent event,const VkDependencyInfo * pDependencyInfo) const
```

AST · строки 3195–3198

```
3197 Возвращает ::vkCmdSetEvent2( commandBuffer, event, pDependencyInfo )
```

<a id="sym-1943632"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResetEvent2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3200 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResetEvent2(VkCommandBuffer commandBuffer,VkEvent event,VkPipelineStageFlags2 stageMask) const
```

AST · строки 3200–3203

```
3202 Возвращает ::vkCmdResetEvent2( commandBuffer, event, stageMask )
```

<a id="sym-1943633"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWaitEvents2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3205 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWaitEvents2(VkCommandBuffer commandBuffer,uint32_t eventCount,const VkEvent * pEvents,const VkDependencyInfo * pDependencyInfos) const
```

AST · строки 3205–3211

```
3210 Возвращает ::vkCmdWaitEvents2( commandBuffer, eventCount, pEvents, pDependencyInfos )
```

<a id="sym-1943634"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBlitImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3213 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBlitImage2(VkCommandBuffer commandBuffer,const VkBlitImageInfo2 * pBlitImageInfo) const
```

AST · строки 3213–3216

```
3215 Возвращает ::vkCmdBlitImage2( commandBuffer, pBlitImageInfo )
```

<a id="sym-1943635"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResolveImage2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3218 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdResolveImage2(VkCommandBuffer commandBuffer,const VkResolveImageInfo2 * pResolveImageInfo) const
```

AST · строки 3218–3221

```
3220 Возвращает ::vkCmdResolveImage2( commandBuffer, pResolveImageInfo )
```

<a id="sym-1943636"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3223 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRendering(VkCommandBuffer commandBuffer,const VkRenderingInfo * pRenderingInfo) const
```

AST · строки 3223–3226

```
3225 Возвращает ::vkCmdBeginRendering( commandBuffer, pRenderingInfo )
```

<a id="sym-1943637"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRendering

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3228 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRendering(VkCommandBuffer commandBuffer) const
```

AST · строки 3228–3231

```
3230 Возвращает ::vkCmdEndRendering( commandBuffer )
```

<a id="sym-1943638"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCullMode

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3233 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCullMode(VkCommandBuffer commandBuffer,VkCullModeFlags cullMode) const
```

AST · строки 3233–3236

```
3235 Возвращает ::vkCmdSetCullMode( commandBuffer, cullMode )
```

<a id="sym-1943639"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetFrontFace

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3238 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetFrontFace(VkCommandBuffer commandBuffer,VkFrontFace frontFace) const
```

AST · строки 3238–3241

```
3240 Возвращает ::vkCmdSetFrontFace( commandBuffer, frontFace )
```

<a id="sym-1943640"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPrimitiveTopology

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3243 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPrimitiveTopology(VkCommandBuffer commandBuffer,VkPrimitiveTopology primitiveTopology) const
```

AST · строки 3243–3246

```
3245 Возвращает ::vkCmdSetPrimitiveTopology( commandBuffer, primitiveTopology )
```

<a id="sym-1943641"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3248 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportWithCount(VkCommandBuffer commandBuffer,uint32_t viewportCount,const VkViewport * pViewports) const
```

AST · строки 3248–3251

```
3250 Возвращает ::vkCmdSetViewportWithCount( commandBuffer, viewportCount, pViewports )
```

<a id="sym-1943642"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetScissorWithCount

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3253 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetScissorWithCount(VkCommandBuffer commandBuffer,uint32_t scissorCount,const VkRect2D * pScissors) const
```

AST · строки 3253–3256

```
3255 Возвращает ::vkCmdSetScissorWithCount( commandBuffer, scissorCount, pScissors )
```

<a id="sym-1943643"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindVertexBuffers2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3258 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindVertexBuffers2(VkCommandBuffer commandBuffer,uint32_t firstBinding,uint32_t bindingCount,const VkBuffer * pBuffers,const VkDeviceSize * pOffsets,const VkDeviceSize * pSizes,const VkDeviceSize * pStrides) const
```

AST · строки 3258–3267

```
3266 Возвращает ::vkCmdBindVertexBuffers2( commandBuffer, firstBinding, bindingCount, pBuffers, pOffsets, pSizes, pStrides )
```

<a id="sym-1943644"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3269 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthTestEnable(VkCommandBuffer commandBuffer,VkBool32 depthTestEnable) const
```

AST · строки 3269–3272

```
3271 Возвращает ::vkCmdSetDepthTestEnable( commandBuffer, depthTestEnable )
```

<a id="sym-1943645"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthWriteEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3274 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthWriteEnable(VkCommandBuffer commandBuffer,VkBool32 depthWriteEnable) const
```

AST · строки 3274–3277

```
3276 Возвращает ::vkCmdSetDepthWriteEnable( commandBuffer, depthWriteEnable )
```

<a id="sym-1943646"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthCompareOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3279 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthCompareOp(VkCommandBuffer commandBuffer,VkCompareOp depthCompareOp) const
```

AST · строки 3279–3282

```
3281 Возвращает ::vkCmdSetDepthCompareOp( commandBuffer, depthCompareOp )
```

<a id="sym-1943647"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBoundsTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3284 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBoundsTestEnable(VkCommandBuffer commandBuffer,VkBool32 depthBoundsTestEnable) const
```

AST · строки 3284–3287

```
3286 Возвращает ::vkCmdSetDepthBoundsTestEnable( commandBuffer, depthBoundsTestEnable )
```

<a id="sym-1943648"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilTestEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3289 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilTestEnable(VkCommandBuffer commandBuffer,VkBool32 stencilTestEnable) const
```

AST · строки 3289–3292

```
3291 Возвращает ::vkCmdSetStencilTestEnable( commandBuffer, stencilTestEnable )
```

<a id="sym-1943649"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilOp

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3294 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilOp(VkCommandBuffer commandBuffer,VkStencilFaceFlags faceMask,VkStencilOp failOp,VkStencilOp passOp,VkStencilOp depthFailOp,VkCompareOp compareOp) const
```

AST · строки 3294–3302

```
3301 Возвращает ::vkCmdSetStencilOp( commandBuffer, faceMask, failOp, passOp, depthFailOp, compareOp )
```

<a id="sym-1943650"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRasterizerDiscardEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3304 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRasterizerDiscardEnable(VkCommandBuffer commandBuffer,VkBool32 rasterizerDiscardEnable) const
```

AST · строки 3304–3307

```
3306 Возвращает ::vkCmdSetRasterizerDiscardEnable( commandBuffer, rasterizerDiscardEnable )
```

<a id="sym-1943651"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBiasEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3309 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBiasEnable(VkCommandBuffer commandBuffer,VkBool32 depthBiasEnable) const
```

AST · строки 3309–3312

```
3311 Возвращает ::vkCmdSetDepthBiasEnable( commandBuffer, depthBiasEnable )
```

<a id="sym-1943652"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPrimitiveRestartEnable

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3314 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPrimitiveRestartEnable(VkCommandBuffer commandBuffer,VkBool32 primitiveRestartEnable) const
```

AST · строки 3314–3317

```
3316 Возвращает ::vkCmdSetPrimitiveRestartEnable( commandBuffer, primitiveRestartEnable )
```

<a id="sym-1943653"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMapMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3321 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMapMemory2(VkDevice device,const VkMemoryMapInfo * pMemoryMapInfo,void ** ppData) const
```

AST · строки 3321–3324

```
3323 Возвращает ::vkMapMemory2( device, pMemoryMapInfo, ppData )
```

<a id="sym-1943654"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnmapMemory2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3326 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnmapMemory2(VkDevice device,const VkMemoryUnmapInfo * pMemoryUnmapInfo) const
```

AST · строки 3326–3329

```
3328 Возвращает ::vkUnmapMemory2( device, pMemoryUnmapInfo )
```

<a id="sym-1943655"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceImageSubresourceLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3331 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceImageSubresourceLayout(VkDevice device,const VkDeviceImageSubresourceInfo * pInfo,VkSubresourceLayout2 * pLayout) const
```

AST · строки 3331–3336

```
3335 Возвращает ::vkGetDeviceImageSubresourceLayout( device, pInfo, pLayout )
```

<a id="sym-1943656"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSubresourceLayout2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3338 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSubresourceLayout2(VkDevice device,VkImage image,const VkImageSubresource2 * pSubresource,VkSubresourceLayout2 * pLayout) const
```

AST · строки 3338–3344

```
3343 Возвращает ::vkGetImageSubresourceLayout2( device, image, pSubresource, pLayout )
```

<a id="sym-1943657"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyMemoryToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3346 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyMemoryToImage(VkDevice device,const VkCopyMemoryToImageInfo * pCopyMemoryToImageInfo) const
```

AST · строки 3346–3349

```
3348 Возвращает ::vkCopyMemoryToImage( device, pCopyMemoryToImageInfo )
```

<a id="sym-1943658"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToMemory

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3351 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToMemory(VkDevice device,const VkCopyImageToMemoryInfo * pCopyImageToMemoryInfo) const
```

AST · строки 3351–3354

```
3353 Возвращает ::vkCopyImageToMemory( device, pCopyImageToMemoryInfo )
```

<a id="sym-1943659"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToImage

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3356 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToImage(VkDevice device,const VkCopyImageToImageInfo * pCopyImageToImageInfo) const
```

AST · строки 3356–3359

```
3358 Возвращает ::vkCopyImageToImage( device, pCopyImageToImageInfo )
```

<a id="sym-1943660"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTransitionImageLayout

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3362 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTransitionImageLayout(VkDevice device,uint32_t transitionCount,const VkHostImageLayoutTransitionInfo * pTransitions) const
```

AST · строки 3362–3365

```
3364 Возвращает ::vkTransitionImageLayout( device, transitionCount, pTransitions )
```

<a id="sym-1943661"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSet

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3367 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSet(VkCommandBuffer commandBuffer,VkPipelineBindPoint pipelineBindPoint,VkPipelineLayout layout,uint32_t set,uint32_t descriptorWriteCount,const VkWriteDescriptorSet * pDescriptorWrites) const
```

AST · строки 3367–3375

```
3374 Возвращает ::vkCmdPushDescriptorSet( commandBuffer, pipelineBindPoint, layout, set, descriptorWriteCount, pDescriptorWrites )
```

<a id="sym-1943662"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetWithTemplate

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3377 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetWithTemplate(VkCommandBuffer commandBuffer,VkDescriptorUpdateTemplate descriptorUpdateTemplate,VkPipelineLayout layout,uint32_t set,const void * pData) const
```

AST · строки 3377–3384

```
3383 Возвращает ::vkCmdPushDescriptorSetWithTemplate( commandBuffer, descriptorUpdateTemplate, layout, set, pData )
```

<a id="sym-1943663"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindDescriptorSets2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3386 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindDescriptorSets2(VkCommandBuffer commandBuffer,const VkBindDescriptorSetsInfo * pBindDescriptorSetsInfo) const
```

AST · строки 3386–3389

```
3388 Возвращает ::vkCmdBindDescriptorSets2( commandBuffer, pBindDescriptorSetsInfo )
```

<a id="sym-1943664"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushConstants2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3391 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushConstants2(VkCommandBuffer commandBuffer,const VkPushConstantsInfo * pPushConstantsInfo) const
```

AST · строки 3391–3394

```
3393 Возвращает ::vkCmdPushConstants2( commandBuffer, pPushConstantsInfo )
```

<a id="sym-1943665"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSet2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3396 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSet2(VkCommandBuffer commandBuffer,const VkPushDescriptorSetInfo * pPushDescriptorSetInfo) const
```

AST · строки 3396–3399

```
3398 Возвращает ::vkCmdPushDescriptorSet2( commandBuffer, pPushDescriptorSetInfo )
```

<a id="sym-1943666"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetWithTemplate2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3401 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetWithTemplate2(VkCommandBuffer commandBuffer,const VkPushDescriptorSetWithTemplateInfo * pPushDescriptorSetWithTemplateInfo) const
```

AST · строки 3401–3405

```
3404 Возвращает ::vkCmdPushDescriptorSetWithTemplate2( commandBuffer, pPushDescriptorSetWithTemplateInfo )
```

<a id="sym-1943667"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetLineStipple

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3407 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetLineStipple(VkCommandBuffer commandBuffer,uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

AST · строки 3407–3410

```
3409 Возвращает ::vkCmdSetLineStipple( commandBuffer, lineStippleFactor, lineStipplePattern )
```

<a id="sym-1943668"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindIndexBuffer2

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3412 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindIndexBuffer2(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkDeviceSize size,VkIndexType indexType) const
```

AST · строки 3412–3416

```
3415 Возвращает ::vkCmdBindIndexBuffer2( commandBuffer, buffer, offset, size, indexType )
```

<a id="sym-1943669"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRenderingAreaGranularity

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3418 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRenderingAreaGranularity(VkDevice device,const VkRenderingAreaInfo * pRenderingAreaInfo,VkExtent2D * pGranularity) const
```

AST · строки 3418–3421

```
3420 Возвращает ::vkGetRenderingAreaGranularity( device, pRenderingAreaInfo, pGranularity )
```

<a id="sym-1943670"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingAttachmentLocations

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3423 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingAttachmentLocations(VkCommandBuffer commandBuffer,const VkRenderingAttachmentLocationInfo * pLocationInfo) const
```

AST · строки 3423–3427

```
3426 Возвращает ::vkCmdSetRenderingAttachmentLocations( commandBuffer, pLocationInfo )
```

<a id="sym-1943671"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingInputAttachmentIndices

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3429 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingInputAttachmentIndices(VkCommandBuffer commandBuffer,const VkRenderingInputAttachmentIndexInfo * pInputAttachmentIndexInfo) const
```

AST · строки 3429–3433

```
3432 Возвращает ::vkCmdSetRenderingInputAttachmentIndices( commandBuffer, pInputAttachmentIndexInfo )
```

<a id="sym-1943672"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3437 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySurfaceKHR(VkInstance instance,VkSurfaceKHR surface,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3437–3440

```
3439 Возвращает ::vkDestroySurfaceKHR( instance, surface, pAllocator )
```

<a id="sym-1943673"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3442 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceSupportKHR(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex,VkSurfaceKHR surface,VkBool32 * pSupported) const
```

AST · строки 3442–3448

```
3447 Возвращает ::vkGetPhysicalDeviceSurfaceSupportKHR( physicalDevice, queueFamilyIndex, surface, pSupported )
```

<a id="sym-1943674"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3450 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceCapabilitiesKHR(VkPhysicalDevice physicalDevice,VkSurfaceKHR surface,VkSurfaceCapabilitiesKHR * pSurfaceCapabilities) const
```

AST · строки 3450–3455

```
3454 Возвращает ::vkGetPhysicalDeviceSurfaceCapabilitiesKHR( physicalDevice, surface, pSurfaceCapabilities )
```

<a id="sym-1943675"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceFormatsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3457 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceFormatsKHR(VkPhysicalDevice physicalDevice,VkSurfaceKHR surface,uint32_t * pSurfaceFormatCount,VkSurfaceFormatKHR * pSurfaceFormats) const
```

AST · строки 3457–3463

```
3462 Возвращает ::vkGetPhysicalDeviceSurfaceFormatsKHR( physicalDevice, surface, pSurfaceFormatCount, pSurfaceFormats )
```

<a id="sym-1943676"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfacePresentModesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3465 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfacePresentModesKHR(VkPhysicalDevice physicalDevice,VkSurfaceKHR surface,uint32_t * pPresentModeCount,VkPresentModeKHR * pPresentModes) const
```

AST · строки 3465–3471

```
3470 Возвращает ::vkGetPhysicalDeviceSurfacePresentModesKHR( physicalDevice, surface, pPresentModeCount, pPresentModes )
```

<a id="sym-1943677"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3475 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSwapchainKHR(VkDevice device,const VkSwapchainCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSwapchainKHR * pSwapchain) const
```

AST · строки 3475–3481

```
3480 Возвращает ::vkCreateSwapchainKHR( device, pCreateInfo, pAllocator, pSwapchain )
```

<a id="sym-1943678"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySwapchainKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3483 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySwapchainKHR(VkDevice device,VkSwapchainKHR swapchain,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3483–3486

```
3485 Возвращает ::vkDestroySwapchainKHR( device, swapchain, pAllocator )
```

<a id="sym-1943679"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainImagesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3488 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainImagesKHR(VkDevice device,VkSwapchainKHR swapchain,uint32_t * pSwapchainImageCount,VkImage * pSwapchainImages) const
```

AST · строки 3488–3494

```
3493 Возвращает ::vkGetSwapchainImagesKHR( device, swapchain, pSwapchainImageCount, pSwapchainImages )
```

<a id="sym-1943680"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireNextImageKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3496 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireNextImageKHR(VkDevice device,VkSwapchainKHR swapchain,uint64_t timeout,VkSemaphore semaphore,VkFence fence,uint32_t * pImageIndex) const
```

AST · строки 3496–3500

```
3499 Возвращает ::vkAcquireNextImageKHR( device, swapchain, timeout, semaphore, fence, pImageIndex )
```

<a id="sym-1943681"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueuePresentKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3502 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueuePresentKHR(VkQueue queue,const VkPresentInfoKHR * pPresentInfo) const
```

AST · строки 3502–3505

```
3504 Возвращает ::vkQueuePresentKHR( queue, pPresentInfo )
```

<a id="sym-1943682"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupPresentCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3507 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupPresentCapabilitiesKHR(VkDevice device,VkDeviceGroupPresentCapabilitiesKHR * pDeviceGroupPresentCapabilities) const
```

AST · строки 3507–3511

```
3510 Возвращает ::vkGetDeviceGroupPresentCapabilitiesKHR( device, pDeviceGroupPresentCapabilities )
```

<a id="sym-1943683"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupSurfacePresentModesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3514 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupSurfacePresentModesKHR(VkDevice device,VkSurfaceKHR surface,VkDeviceGroupPresentModeFlagsKHR * pModes) const
```

AST · строки 3514–3517

```
3516 Возвращает ::vkGetDeviceGroupSurfacePresentModesKHR( device, surface, pModes )
```

<a id="sym-1943684"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDevicePresentRectanglesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3519 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDevicePresentRectanglesKHR(VkPhysicalDevice physicalDevice,VkSurfaceKHR surface,uint32_t * pRectCount,VkRect2D * pRects) const
```

AST · строки 3519–3525

```
3524 Возвращает ::vkGetPhysicalDevicePresentRectanglesKHR( physicalDevice, surface, pRectCount, pRects )
```

<a id="sym-1943685"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireNextImage2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3527 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireNextImage2KHR(VkDevice device,const VkAcquireNextImageInfoKHR * pAcquireInfo,uint32_t * pImageIndex) const
```

AST · строки 3527–3530

```
3529 Возвращает ::vkAcquireNextImage2KHR( device, pAcquireInfo, pImageIndex )
```

<a id="sym-1943686"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3534 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayPropertiesKHR(VkPhysicalDevice physicalDevice,uint32_t * pPropertyCount,VkDisplayPropertiesKHR * pProperties) const
```

AST · строки 3534–3539

```
3538 Возвращает ::vkGetPhysicalDeviceDisplayPropertiesKHR( physicalDevice, pPropertyCount, pProperties )
```

<a id="sym-1943687"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayPlanePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3541 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayPlanePropertiesKHR(VkPhysicalDevice physicalDevice,uint32_t * pPropertyCount,VkDisplayPlanePropertiesKHR * pProperties) const
```

AST · строки 3541–3546

```
3545 Возвращает ::vkGetPhysicalDeviceDisplayPlanePropertiesKHR( physicalDevice, pPropertyCount, pProperties )
```

<a id="sym-1943688"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayPlaneSupportedDisplaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3548 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayPlaneSupportedDisplaysKHR(VkPhysicalDevice physicalDevice,uint32_t planeIndex,uint32_t * pDisplayCount,VkDisplayKHR * pDisplays) const
```

AST · строки 3548–3554

```
3553 Возвращает ::vkGetDisplayPlaneSupportedDisplaysKHR( physicalDevice, planeIndex, pDisplayCount, pDisplays )
```

<a id="sym-1943689"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayModePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3556 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayModePropertiesKHR(VkPhysicalDevice physicalDevice,VkDisplayKHR display,uint32_t * pPropertyCount,VkDisplayModePropertiesKHR * pProperties) const
```

AST · строки 3556–3562

```
3561 Возвращает ::vkGetDisplayModePropertiesKHR( physicalDevice, display, pPropertyCount, pProperties )
```

<a id="sym-1943690"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDisplayModeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3564 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDisplayModeKHR(VkPhysicalDevice physicalDevice,VkDisplayKHR display,const VkDisplayModeCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDisplayModeKHR * pMode) const
```

AST · строки 3564–3571

```
3570 Возвращает ::vkCreateDisplayModeKHR( physicalDevice, display, pCreateInfo, pAllocator, pMode )
```

<a id="sym-1943691"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayPlaneCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3573 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayPlaneCapabilitiesKHR(VkPhysicalDevice physicalDevice,VkDisplayModeKHR mode,uint32_t planeIndex,VkDisplayPlaneCapabilitiesKHR * pCapabilities) const
```

AST · строки 3573–3579

```
3578 Возвращает ::vkGetDisplayPlaneCapabilitiesKHR( physicalDevice, mode, planeIndex, pCapabilities )
```

<a id="sym-1943692"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDisplayPlaneSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3581 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDisplayPlaneSurfaceKHR(VkInstance instance,const VkDisplaySurfaceCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3581–3587

```
3586 Возвращает ::vkCreateDisplayPlaneSurfaceKHR( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943693"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSharedSwapchainsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3591 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSharedSwapchainsKHR(VkDevice device,uint32_t swapchainCount,const VkSwapchainCreateInfoKHR * pCreateInfos,const VkAllocationCallbacks * pAllocator,VkSwapchainKHR * pSwapchains) const
```

AST · строки 3591–3598

```
3597 Возвращает ::vkCreateSharedSwapchainsKHR( device, swapchainCount, pCreateInfos, pAllocator, pSwapchains )
```

<a id="sym-1943694"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateXlibSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3603 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateXlibSurfaceKHR(VkInstance instance,const VkXlibSurfaceCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3603–3609

```
3608 Возвращает ::vkCreateXlibSurfaceKHR( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943695"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceXlibPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3611 · function

```
VkBool32 VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceXlibPresentationSupportKHR(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex,Display * dpy,VisualID visualID) const
```

AST · строки 3611–3617

```
3616 Возвращает ::vkGetPhysicalDeviceXlibPresentationSupportKHR( physicalDevice, queueFamilyIndex, dpy, visualID )
```

<a id="sym-1943696"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateXcbSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3623 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateXcbSurfaceKHR(VkInstance instance,const VkXcbSurfaceCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3623–3629

```
3628 Возвращает ::vkCreateXcbSurfaceKHR( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943697"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceXcbPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3631 · function

```
VkBool32 VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceXcbPresentationSupportKHR(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex,xcb_connection_t * connection,xcb_visualid_t visual_id) const
```

AST · строки 3631–3637

```
3636 Возвращает ::vkGetPhysicalDeviceXcbPresentationSupportKHR( physicalDevice, queueFamilyIndex, connection, visual_id )
```

<a id="sym-1943698"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateWaylandSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3643 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateWaylandSurfaceKHR(VkInstance instance,const VkWaylandSurfaceCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3643–3649

```
3648 Возвращает ::vkCreateWaylandSurfaceKHR( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943699"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceWaylandPresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3651 · function

```
VkBool32 VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceWaylandPresentationSupportKHR(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex,struct wl_display * display) const
```

AST · строки 3651–3656

```
3655 Возвращает ::vkGetPhysicalDeviceWaylandPresentationSupportKHR( physicalDevice, queueFamilyIndex, display )
```

<a id="sym-1943700"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateAndroidSurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3662 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateAndroidSurfaceKHR(VkInstance instance,const VkAndroidSurfaceCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3662–3668

```
3667 Возвращает ::vkCreateAndroidSurfaceKHR( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943701"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateWin32SurfaceKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3674 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateWin32SurfaceKHR(VkInstance instance,const VkWin32SurfaceCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3674–3680

```
3679 Возвращает ::vkCreateWin32SurfaceKHR( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943702"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceWin32PresentationSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3682 · function

```
VkBool32 VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceWin32PresentationSupportKHR(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex) const
```

AST · строки 3682–3685

```
3684 Возвращает ::vkGetPhysicalDeviceWin32PresentationSupportKHR( physicalDevice, queueFamilyIndex )
```

<a id="sym-1943703"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3690 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDebugReportCallbackEXT(VkInstance instance,const VkDebugReportCallbackCreateInfoEXT * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDebugReportCallbackEXT * pCallback) const
```

AST · строки 3690–3696

```
3695 Возвращает ::vkCreateDebugReportCallbackEXT( instance, pCreateInfo, pAllocator, pCallback )
```

<a id="sym-1943704"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDebugReportCallbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3698 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDebugReportCallbackEXT(VkInstance instance,VkDebugReportCallbackEXT callback,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3698–3703

```
3702 Возвращает ::vkDestroyDebugReportCallbackEXT( instance, callback, pAllocator )
```

<a id="sym-1943705"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDebugReportMessageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3705 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDebugReportMessageEXT(VkInstance instance,VkDebugReportFlagsEXT flags,VkDebugReportObjectTypeEXT objectType,uint64_t object,size_t location,int32_t messageCode,const char * pLayerPrefix,const char * pMessage) const
```

AST · строки 3705–3715

```
3714 Возвращает ::vkDebugReportMessageEXT( instance, flags, objectType, object, location, messageCode, pLayerPrefix, pMessage )
```

<a id="sym-1943706"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDebugMarkerSetObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3719 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDebugMarkerSetObjectTagEXT(VkDevice device,const VkDebugMarkerObjectTagInfoEXT * pTagInfo) const
```

AST · строки 3719–3722

```
3721 Возвращает ::vkDebugMarkerSetObjectTagEXT( device, pTagInfo )
```

<a id="sym-1943707"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDebugMarkerSetObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3724 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDebugMarkerSetObjectNameEXT(VkDevice device,const VkDebugMarkerObjectNameInfoEXT * pNameInfo) const
```

AST · строки 3724–3727

```
3726 Возвращает ::vkDebugMarkerSetObjectNameEXT( device, pNameInfo )
```

<a id="sym-1943708"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDebugMarkerBeginEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3729 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDebugMarkerBeginEXT(VkCommandBuffer commandBuffer,const VkDebugMarkerMarkerInfoEXT * pMarkerInfo) const
```

AST · строки 3729–3732

```
3731 Возвращает ::vkCmdDebugMarkerBeginEXT( commandBuffer, pMarkerInfo )
```

<a id="sym-1943709"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDebugMarkerEndEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3734 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDebugMarkerEndEXT(VkCommandBuffer commandBuffer) const
```

AST · строки 3734–3737

```
3736 Возвращает ::vkCmdDebugMarkerEndEXT( commandBuffer )
```

<a id="sym-1943710"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDebugMarkerInsertEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3739 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDebugMarkerInsertEXT(VkCommandBuffer commandBuffer,const VkDebugMarkerMarkerInfoEXT * pMarkerInfo) const
```

AST · строки 3739–3742

```
3741 Возвращает ::vkCmdDebugMarkerInsertEXT( commandBuffer, pMarkerInfo )
```

<a id="sym-1943711"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceVideoCapabilitiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3746 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceVideoCapabilitiesKHR(VkPhysicalDevice physicalDevice,const VkVideoProfileInfoKHR * pVideoProfile,VkVideoCapabilitiesKHR * pCapabilities) const
```

AST · строки 3746–3751

```
3750 Возвращает ::vkGetPhysicalDeviceVideoCapabilitiesKHR( physicalDevice, pVideoProfile, pCapabilities )
```

<a id="sym-1943712"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceVideoFormatPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3753 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceVideoFormatPropertiesKHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceVideoFormatInfoKHR * pVideoFormatInfo,uint32_t * pVideoFormatPropertyCount,VkVideoFormatPropertiesKHR * pVideoFormatProperties) const
```

AST · строки 3753–3759

```
3758 Возвращает ::vkGetPhysicalDeviceVideoFormatPropertiesKHR( physicalDevice, pVideoFormatInfo, pVideoFormatPropertyCount, pVideoFormatProperties )
```

<a id="sym-1943713"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateVideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3761 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateVideoSessionKHR(VkDevice device,const VkVideoSessionCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkVideoSessionKHR * pVideoSession) const
```

AST · строки 3761–3767

```
3766 Возвращает ::vkCreateVideoSessionKHR( device, pCreateInfo, pAllocator, pVideoSession )
```

<a id="sym-1943714"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyVideoSessionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3769 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyVideoSessionKHR(VkDevice device,VkVideoSessionKHR videoSession,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3769–3772

```
3771 Возвращает ::vkDestroyVideoSessionKHR( device, videoSession, pAllocator )
```

<a id="sym-1943715"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetVideoSessionMemoryRequirementsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3774 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetVideoSessionMemoryRequirementsKHR(VkDevice device,VkVideoSessionKHR videoSession,uint32_t * pMemoryRequirementsCount,VkVideoSessionMemoryRequirementsKHR * pMemoryRequirements) const
```

AST · строки 3774–3780

```
3779 Возвращает ::vkGetVideoSessionMemoryRequirementsKHR( device, videoSession, pMemoryRequirementsCount, pMemoryRequirements )
```

<a id="sym-1943716"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindVideoSessionMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3782 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindVideoSessionMemoryKHR(VkDevice device,VkVideoSessionKHR videoSession,uint32_t bindSessionMemoryInfoCount,const VkBindVideoSessionMemoryInfoKHR * pBindSessionMemoryInfos) const
```

AST · строки 3782–3788

```
3787 Возвращает ::vkBindVideoSessionMemoryKHR( device, videoSession, bindSessionMemoryInfoCount, pBindSessionMemoryInfos )
```

<a id="sym-1943717"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3790 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateVideoSessionParametersKHR(VkDevice device,const VkVideoSessionParametersCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkVideoSessionParametersKHR * pVideoSessionParameters) const
```

AST · строки 3790–3796

```
3795 Возвращает ::vkCreateVideoSessionParametersKHR( device, pCreateInfo, pAllocator, pVideoSessionParameters )
```

<a id="sym-1943718"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3798 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateVideoSessionParametersKHR(VkDevice device,VkVideoSessionParametersKHR videoSessionParameters,const VkVideoSessionParametersUpdateInfoKHR * pUpdateInfo) const
```

AST · строки 3798–3803

```
3802 Возвращает ::vkUpdateVideoSessionParametersKHR( device, videoSessionParameters, pUpdateInfo )
```

<a id="sym-1943719"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3805 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyVideoSessionParametersKHR(VkDevice device,VkVideoSessionParametersKHR videoSessionParameters,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3805–3810

```
3809 Возвращает ::vkDestroyVideoSessionParametersKHR( device, videoSessionParameters, pAllocator )
```

<a id="sym-1943720"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3812 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginVideoCodingKHR(VkCommandBuffer commandBuffer,const VkVideoBeginCodingInfoKHR * pBeginInfo) const
```

AST · строки 3812–3815

```
3814 Возвращает ::vkCmdBeginVideoCodingKHR( commandBuffer, pBeginInfo )
```

<a id="sym-1943721"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3817 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndVideoCodingKHR(VkCommandBuffer commandBuffer,const VkVideoEndCodingInfoKHR * pEndCodingInfo) const
```

AST · строки 3817–3820

```
3819 Возвращает ::vkCmdEndVideoCodingKHR( commandBuffer, pEndCodingInfo )
```

<a id="sym-1943722"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdControlVideoCodingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3822 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdControlVideoCodingKHR(VkCommandBuffer commandBuffer,const VkVideoCodingControlInfoKHR * pCodingControlInfo) const
```

AST · строки 3822–3825

```
3824 Возвращает ::vkCmdControlVideoCodingKHR( commandBuffer, pCodingControlInfo )
```

<a id="sym-1943723"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDecodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3829 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDecodeVideoKHR(VkCommandBuffer commandBuffer,const VkVideoDecodeInfoKHR * pDecodeInfo) const
```

AST · строки 3829–3832

```
3831 Возвращает ::vkCmdDecodeVideoKHR( commandBuffer, pDecodeInfo )
```

<a id="sym-1943724"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindTransformFeedbackBuffersEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3836 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindTransformFeedbackBuffersEXT(VkCommandBuffer commandBuffer,uint32_t firstBinding,uint32_t bindingCount,const VkBuffer * pBuffers,const VkDeviceSize * pOffsets,const VkDeviceSize * pSizes) const
```

AST · строки 3836–3844

```
3843 Возвращает ::vkCmdBindTransformFeedbackBuffersEXT( commandBuffer, firstBinding, bindingCount, pBuffers, pOffsets, pSizes )
```

<a id="sym-1943725"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3846 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginTransformFeedbackEXT(VkCommandBuffer commandBuffer,uint32_t firstCounterBuffer,uint32_t counterBufferCount,const VkBuffer * pCounterBuffers,const VkDeviceSize * pCounterBufferOffsets) const
```

AST · строки 3846–3853

```
3852 Возвращает ::vkCmdBeginTransformFeedbackEXT( commandBuffer, firstCounterBuffer, counterBufferCount, pCounterBuffers, pCounterBufferOffsets )
```

<a id="sym-1943726"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndTransformFeedbackEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3855 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndTransformFeedbackEXT(VkCommandBuffer commandBuffer,uint32_t firstCounterBuffer,uint32_t counterBufferCount,const VkBuffer * pCounterBuffers,const VkDeviceSize * pCounterBufferOffsets) const
```

AST · строки 3855–3862

```
3861 Возвращает ::vkCmdEndTransformFeedbackEXT( commandBuffer, firstCounterBuffer, counterBufferCount, pCounterBuffers, pCounterBufferOffsets )
```

<a id="sym-1943727"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3864 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginQueryIndexedEXT(VkCommandBuffer commandBuffer,VkQueryPool queryPool,uint32_t query,VkQueryControlFlags flags,uint32_t index) const
```

AST · строки 3864–3868

```
3867 Возвращает ::vkCmdBeginQueryIndexedEXT( commandBuffer, queryPool, query, flags, index )
```

<a id="sym-1943728"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndQueryIndexedEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3870 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndQueryIndexedEXT(VkCommandBuffer commandBuffer,VkQueryPool queryPool,uint32_t query,uint32_t index) const
```

AST · строки 3870–3873

```
3872 Возвращает ::vkCmdEndQueryIndexedEXT( commandBuffer, queryPool, query, index )
```

<a id="sym-1943729"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectByteCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3875 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectByteCountEXT(VkCommandBuffer commandBuffer,uint32_t instanceCount,uint32_t firstInstance,VkBuffer counterBuffer,VkDeviceSize counterBufferOffset,uint32_t counterOffset,uint32_t vertexStride) const
```

AST · строки 3875–3884

```
3883 Возвращает ::vkCmdDrawIndirectByteCountEXT( commandBuffer, instanceCount, firstInstance, counterBuffer, counterBufferOffset, counterOffset, vertexStride )
```

<a id="sym-1943730"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3888 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCuModuleNVX(VkDevice device,const VkCuModuleCreateInfoNVX * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkCuModuleNVX * pModule) const
```

AST · строки 3888–3894

```
3893 Возвращает ::vkCreateCuModuleNVX( device, pCreateInfo, pAllocator, pModule )
```

<a id="sym-1943731"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3896 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCuFunctionNVX(VkDevice device,const VkCuFunctionCreateInfoNVX * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkCuFunctionNVX * pFunction) const
```

AST · строки 3896–3902

```
3901 Возвращает ::vkCreateCuFunctionNVX( device, pCreateInfo, pAllocator, pFunction )
```

<a id="sym-1943732"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCuModuleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3904 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCuModuleNVX(VkDevice device,VkCuModuleNVX module,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3904–3907

```
3906 Возвращает ::vkDestroyCuModuleNVX( device, module, pAllocator )
```

<a id="sym-1943733"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCuFunctionNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3909 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCuFunctionNVX(VkDevice device,VkCuFunctionNVX function,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 3909–3912

```
3911 Возвращает ::vkDestroyCuFunctionNVX( device, function, pAllocator )
```

<a id="sym-1943734"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCuLaunchKernelNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3914 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCuLaunchKernelNVX(VkCommandBuffer commandBuffer,const VkCuLaunchInfoNVX * pLaunchInfo) const
```

AST · строки 3914–3917

```
3916 Возвращает ::vkCmdCuLaunchKernelNVX( commandBuffer, pLaunchInfo )
```

<a id="sym-1943735"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageViewHandleNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3921 · function

```
uint32_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageViewHandleNVX(VkDevice device,const VkImageViewHandleInfoNVX * pInfo) const
```

AST · строки 3921–3924

```
3923 Возвращает ::vkGetImageViewHandleNVX( device, pInfo )
```

<a id="sym-1943736"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageViewHandle64NVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3926 · function

```
uint64_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageViewHandle64NVX(VkDevice device,const VkImageViewHandleInfoNVX * pInfo) const
```

AST · строки 3926–3929

```
3928 Возвращает ::vkGetImageViewHandle64NVX( device, pInfo )
```

<a id="sym-1943737"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageViewAddressNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3931 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageViewAddressNVX(VkDevice device,VkImageView imageView,VkImageViewAddressPropertiesNVX * pProperties) const
```

AST · строки 3931–3934

```
3933 Возвращает ::vkGetImageViewAddressNVX( device, imageView, pProperties )
```

<a id="sym-1943738"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceCombinedImageSamplerIndexNVX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3936 · function

```
uint64_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceCombinedImageSamplerIndexNVX(VkDevice device,uint64_t imageViewIndex,uint64_t samplerIndex) const
```

AST · строки 3936–3939

```
3938 Возвращает ::vkGetDeviceCombinedImageSamplerIndexNVX( device, imageViewIndex, samplerIndex )
```

<a id="sym-1943739"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3943 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectCountAMD(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 3943–3952

```
3951 Возвращает ::vkCmdDrawIndirectCountAMD( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943740"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirectCountAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3954 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirectCountAMD(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 3954–3963

```
3962 Возвращает ::vkCmdDrawIndexedIndirectCountAMD( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943741"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetShaderInfoAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3967 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetShaderInfoAMD(VkDevice device,VkPipeline pipeline,VkShaderStageFlagBits shaderStage,VkShaderInfoTypeAMD infoType,size_t * pInfoSize,void * pInfo) const
```

AST · строки 3967–3975

```
3974 Возвращает ::vkGetShaderInfoAMD( device, pipeline, shaderStage, infoType, pInfoSize, pInfo )
```

<a id="sym-1943742"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3979 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderingKHR(VkCommandBuffer commandBuffer,const VkRenderingInfo * pRenderingInfo) const
```

AST · строки 3979–3982

```
3981 Возвращает ::vkCmdBeginRenderingKHR( commandBuffer, pRenderingInfo )
```

<a id="sym-1943743"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderingKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3984 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderingKHR(VkCommandBuffer commandBuffer) const
```

AST · строки 3984–3987

```
3986 Возвращает ::vkCmdEndRenderingKHR( commandBuffer )
```

<a id="sym-1943744"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateStreamDescriptorSurfaceGGP

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 3992 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateStreamDescriptorSurfaceGGP(VkInstance instance,const VkStreamDescriptorSurfaceCreateInfoGGP * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 3992–3998

```
3997 Возвращает ::vkCreateStreamDescriptorSurfaceGGP( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943745"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalImageFormatPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4004 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalImageFormatPropertiesNV(VkPhysicalDevice physicalDevice,VkFormat format,VkImageType type,VkImageTiling tiling,VkImageUsageFlags usage,VkImageCreateFlags flags,VkExternalMemoryHandleTypeFlagsNV externalHandleType,VkExternalImageFormatPropertiesNV * pExternalImageFormatProperties) const
```

AST · строки 4004–4015

```
4013 Возвращает ::vkGetPhysicalDeviceExternalImageFormatPropertiesNV( physicalDevice, format, type, tiling, usage, flags, externalHandleType, pExternalImageFormatProperties )
```

<a id="sym-1943746"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryWin32HandleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4020 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryWin32HandleNV(VkDevice device,VkDeviceMemory memory,VkExternalMemoryHandleTypeFlagsNV handleType,HANDLE * pHandle) const
```

AST · строки 4020–4026

```
4025 Возвращает ::vkGetMemoryWin32HandleNV( device, memory, handleType, pHandle )
```

<a id="sym-1943747"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFeatures2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4031 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFeatures2KHR(VkPhysicalDevice physicalDevice,VkPhysicalDeviceFeatures2 * pFeatures) const
```

AST · строки 4031–4034

```
4033 Возвращает ::vkGetPhysicalDeviceFeatures2KHR( physicalDevice, pFeatures )
```

<a id="sym-1943748"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4036 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceProperties2KHR(VkPhysicalDevice physicalDevice,VkPhysicalDeviceProperties2 * pProperties) const
```

AST · строки 4036–4039

```
4038 Возвращает ::vkGetPhysicalDeviceProperties2KHR( physicalDevice, pProperties )
```

<a id="sym-1943749"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4041 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFormatProperties2KHR(VkPhysicalDevice physicalDevice,VkFormat format,VkFormatProperties2 * pFormatProperties) const
```

AST · строки 4041–4046

```
4045 Возвращает ::vkGetPhysicalDeviceFormatProperties2KHR( physicalDevice, format, pFormatProperties )
```

<a id="sym-1943750"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4048 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceImageFormatProperties2KHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceImageFormatInfo2 * pImageFormatInfo,VkImageFormatProperties2 * pImageFormatProperties) const
```

AST · строки 4048–4053

```
4052 Возвращает ::vkGetPhysicalDeviceImageFormatProperties2KHR( physicalDevice, pImageFormatInfo, pImageFormatProperties )
```

<a id="sym-1943751"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4055 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyProperties2KHR(VkPhysicalDevice physicalDevice,uint32_t * pQueueFamilyPropertyCount,VkQueueFamilyProperties2 * pQueueFamilyProperties) const
```

AST · строки 4055–4060

```
4059 Возвращает ::vkGetPhysicalDeviceQueueFamilyProperties2KHR( physicalDevice, pQueueFamilyPropertyCount, pQueueFamilyProperties )
```

<a id="sym-1943752"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMemoryProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4062 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMemoryProperties2KHR(VkPhysicalDevice physicalDevice,VkPhysicalDeviceMemoryProperties2 * pMemoryProperties) const
```

AST · строки 4062–4066

```
4065 Возвращает ::vkGetPhysicalDeviceMemoryProperties2KHR( physicalDevice, pMemoryProperties )
```

<a id="sym-1943753"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSparseImageFormatProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4068 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSparseImageFormatProperties2KHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceSparseImageFormatInfo2 * pFormatInfo,uint32_t * pPropertyCount,VkSparseImageFormatProperties2 * pProperties) const
```

AST · строки 4068–4074

```
4073 Возвращает ::vkGetPhysicalDeviceSparseImageFormatProperties2KHR( physicalDevice, pFormatInfo, pPropertyCount, pProperties )
```

<a id="sym-1943754"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupPeerMemoryFeaturesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4078 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupPeerMemoryFeaturesKHR(VkDevice device,uint32_t heapIndex,uint32_t localDeviceIndex,uint32_t remoteDeviceIndex,VkPeerMemoryFeatureFlags * pPeerMemoryFeatures) const
```

AST · строки 4078–4085

```
4084 Возвращает ::vkGetDeviceGroupPeerMemoryFeaturesKHR( device, heapIndex, localDeviceIndex, remoteDeviceIndex, pPeerMemoryFeatures )
```

<a id="sym-1943755"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDeviceMaskKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4087 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDeviceMaskKHR(VkCommandBuffer commandBuffer,uint32_t deviceMask) const
```

AST · строки 4087–4090

```
4089 Возвращает ::vkCmdSetDeviceMaskKHR( commandBuffer, deviceMask )
```

<a id="sym-1943756"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchBaseKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4092 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchBaseKHR(VkCommandBuffer commandBuffer,uint32_t baseGroupX,uint32_t baseGroupY,uint32_t baseGroupZ,uint32_t groupCountX,uint32_t groupCountY,uint32_t groupCountZ) const
```

AST · строки 4092–4101

```
4100 Возвращает ::vkCmdDispatchBaseKHR( commandBuffer, baseGroupX, baseGroupY, baseGroupZ, groupCountX, groupCountY, groupCountZ )
```

<a id="sym-1943757"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateViSurfaceNN

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4106 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateViSurfaceNN(VkInstance instance,const VkViSurfaceCreateInfoNN * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 4106–4112

```
4111 Возвращает ::vkCreateViSurfaceNN( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943758"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTrimCommandPoolKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4117 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTrimCommandPoolKHR(VkDevice device,VkCommandPool commandPool,VkCommandPoolTrimFlags flags) const
```

AST · строки 4117–4120

```
4119 Возвращает ::vkTrimCommandPoolKHR( device, commandPool, flags )
```

<a id="sym-1943759"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDeviceGroupsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4124 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDeviceGroupsKHR(VkInstance instance,uint32_t * pPhysicalDeviceGroupCount,VkPhysicalDeviceGroupProperties * pPhysicalDeviceGroupProperties) const
```

AST · строки 4124–4129

```
4128 Возвращает ::vkEnumeratePhysicalDeviceGroupsKHR( instance, pPhysicalDeviceGroupCount, pPhysicalDeviceGroupProperties )
```

<a id="sym-1943760"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalBufferPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4133 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalBufferPropertiesKHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceExternalBufferInfo * pExternalBufferInfo,VkExternalBufferProperties * pExternalBufferProperties) const
```

AST · строки 4133–4138

```
4137 Возвращает ::vkGetPhysicalDeviceExternalBufferPropertiesKHR( physicalDevice, pExternalBufferInfo, pExternalBufferProperties )
```

<a id="sym-1943761"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4144 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryWin32HandleKHR(VkDevice device,const VkMemoryGetWin32HandleInfoKHR * pGetWin32HandleInfo,HANDLE * pHandle) const
```

AST · строки 4144–4147

```
4146 Возвращает ::vkGetMemoryWin32HandleKHR( device, pGetWin32HandleInfo, pHandle )
```

<a id="sym-1943762"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryWin32HandlePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4149 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryWin32HandlePropertiesKHR(VkDevice device,VkExternalMemoryHandleTypeFlagBits handleType,HANDLE handle,VkMemoryWin32HandlePropertiesKHR * pMemoryWin32HandleProperties) const
```

AST · строки 4149–4155

```
4154 Возвращает ::vkGetMemoryWin32HandlePropertiesKHR( device, handleType, handle, pMemoryWin32HandleProperties )
```

<a id="sym-1943763"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4160 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryFdKHR(VkDevice device,const VkMemoryGetFdInfoKHR * pGetFdInfo,int * pFd) const
```

AST · строки 4160–4163

```
4162 Возвращает ::vkGetMemoryFdKHR( device, pGetFdInfo, pFd )
```

<a id="sym-1943764"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryFdPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4165 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryFdPropertiesKHR(VkDevice device,VkExternalMemoryHandleTypeFlagBits handleType,int fd,VkMemoryFdPropertiesKHR * pMemoryFdProperties) const
```

AST · строки 4165–4171

```
4170 Возвращает ::vkGetMemoryFdPropertiesKHR( device, handleType, fd, pMemoryFdProperties )
```

<a id="sym-1943765"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalSemaphorePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4175 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalSemaphorePropertiesKHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceExternalSemaphoreInfo * pExternalSemaphoreInfo,VkExternalSemaphoreProperties * pExternalSemaphoreProperties) const
```

AST · строки 4175–4180

```
4179 Возвращает ::vkGetPhysicalDeviceExternalSemaphorePropertiesKHR( physicalDevice, pExternalSemaphoreInfo, pExternalSemaphoreProperties )
```

<a id="sym-1943766"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportSemaphoreWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4185 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportSemaphoreWin32HandleKHR(VkDevice device,const VkImportSemaphoreWin32HandleInfoKHR * pImportSemaphoreWin32HandleInfo) const
```

AST · строки 4185–4189

```
4188 Возвращает ::vkImportSemaphoreWin32HandleKHR( device, pImportSemaphoreWin32HandleInfo )
```

<a id="sym-1943767"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4191 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreWin32HandleKHR(VkDevice device,const VkSemaphoreGetWin32HandleInfoKHR * pGetWin32HandleInfo,HANDLE * pHandle) const
```

AST · строки 4191–4196

```
4195 Возвращает ::vkGetSemaphoreWin32HandleKHR( device, pGetWin32HandleInfo, pHandle )
```

<a id="sym-1943768"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportSemaphoreFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4201 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportSemaphoreFdKHR(VkDevice device,const VkImportSemaphoreFdInfoKHR * pImportSemaphoreFdInfo) const
```

AST · строки 4201–4204

```
4203 Возвращает ::vkImportSemaphoreFdKHR( device, pImportSemaphoreFdInfo )
```

<a id="sym-1943769"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4206 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreFdKHR(VkDevice device,const VkSemaphoreGetFdInfoKHR * pGetFdInfo,int * pFd) const
```

AST · строки 4206–4209

```
4208 Возвращает ::vkGetSemaphoreFdKHR( device, pGetFdInfo, pFd )
```

<a id="sym-1943770"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4213 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetKHR(VkCommandBuffer commandBuffer,VkPipelineBindPoint pipelineBindPoint,VkPipelineLayout layout,uint32_t set,uint32_t descriptorWriteCount,const VkWriteDescriptorSet * pDescriptorWrites) const
```

AST · строки 4213–4221

```
4220 Возвращает ::vkCmdPushDescriptorSetKHR( commandBuffer, pipelineBindPoint, layout, set, descriptorWriteCount, pDescriptorWrites )
```

<a id="sym-1943771"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4223 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDescriptorSetWithTemplateKHR(VkCommandBuffer commandBuffer,VkDescriptorUpdateTemplate descriptorUpdateTemplate,VkPipelineLayout layout,uint32_t set,const void * pData) const
```

AST · строки 4223–4230

```
4229 Возвращает ::vkCmdPushDescriptorSetWithTemplateKHR( commandBuffer, descriptorUpdateTemplate, layout, set, pData )
```

<a id="sym-1943772"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4234 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginConditionalRenderingEXT(VkCommandBuffer commandBuffer,const VkConditionalRenderingBeginInfoEXT * pConditionalRenderingBegin) const
```

AST · строки 4234–4238

```
4237 Возвращает ::vkCmdBeginConditionalRenderingEXT( commandBuffer, pConditionalRenderingBegin )
```

<a id="sym-1943773"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndConditionalRenderingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4240 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndConditionalRenderingEXT(VkCommandBuffer commandBuffer) const
```

AST · строки 4240–4243

```
4242 Возвращает ::vkCmdEndConditionalRenderingEXT( commandBuffer )
```

<a id="sym-1943774"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorUpdateTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4247 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDescriptorUpdateTemplateKHR(VkDevice device,const VkDescriptorUpdateTemplateCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDescriptorUpdateTemplate * pDescriptorUpdateTemplate) const
```

AST · строки 4247–4253

```
4252 Возвращает ::vkCreateDescriptorUpdateTemplateKHR( device, pCreateInfo, pAllocator, pDescriptorUpdateTemplate )
```

<a id="sym-1943775"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorUpdateTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4255 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDescriptorUpdateTemplateKHR(VkDevice device,VkDescriptorUpdateTemplate descriptorUpdateTemplate,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 4255–4260

```
4259 Возвращает ::vkDestroyDescriptorUpdateTemplateKHR( device, descriptorUpdateTemplate, pAllocator )
```

<a id="sym-1943776"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateDescriptorSetWithTemplateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4262 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUpdateDescriptorSetWithTemplateKHR(VkDevice device,VkDescriptorSet descriptorSet,VkDescriptorUpdateTemplate descriptorUpdateTemplate,const void * pData) const
```

AST · строки 4262–4268

```
4267 Возвращает ::vkUpdateDescriptorSetWithTemplateKHR( device, descriptorSet, descriptorUpdateTemplate, pData )
```

<a id="sym-1943777"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportWScalingNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4272 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportWScalingNV(VkCommandBuffer commandBuffer,uint32_t firstViewport,uint32_t viewportCount,const VkViewportWScalingNV * pViewportWScalings) const
```

AST · строки 4272–4278

```
4277 Возвращает ::vkCmdSetViewportWScalingNV( commandBuffer, firstViewport, viewportCount, pViewportWScalings )
```

<a id="sym-1943778"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4282 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseDisplayEXT(VkPhysicalDevice physicalDevice,VkDisplayKHR display) const
```

AST · строки 4282–4285

```
4284 Возвращает ::vkReleaseDisplayEXT( physicalDevice, display )
```

<a id="sym-1943779"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireXlibDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4290 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireXlibDisplayEXT(VkPhysicalDevice physicalDevice,Display * dpy,VkDisplayKHR display) const
```

AST · строки 4290–4293

```
4292 Возвращает ::vkAcquireXlibDisplayEXT( physicalDevice, dpy, display )
```

<a id="sym-1943780"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRandROutputDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4296 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRandROutputDisplayEXT(VkPhysicalDevice physicalDevice,Display * dpy,RROutput rrOutput,VkDisplayKHR * pDisplay) const
```

AST · строки 4296–4299

```
4298 Возвращает ::vkGetRandROutputDisplayEXT( physicalDevice, dpy, rrOutput, pDisplay )
```

<a id="sym-1943781"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceCapabilities2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4304 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceCapabilities2EXT(VkPhysicalDevice physicalDevice,VkSurfaceKHR surface,VkSurfaceCapabilities2EXT * pSurfaceCapabilities) const
```

AST · строки 4304–4309

```
4308 Возвращает ::vkGetPhysicalDeviceSurfaceCapabilities2EXT( physicalDevice, surface, pSurfaceCapabilities )
```

<a id="sym-1943782"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDisplayPowerControlEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4313 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDisplayPowerControlEXT(VkDevice device,VkDisplayKHR display,const VkDisplayPowerInfoEXT * pDisplayPowerInfo) const
```

AST · строки 4313–4316

```
4315 Возвращает ::vkDisplayPowerControlEXT( device, display, pDisplayPowerInfo )
```

<a id="sym-1943783"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkRegisterDeviceEventEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4318 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkRegisterDeviceEventEXT(VkDevice device,const VkDeviceEventInfoEXT * pDeviceEventInfo,const VkAllocationCallbacks * pAllocator,VkFence * pFence) const
```

AST · строки 4318–4324

```
4323 Возвращает ::vkRegisterDeviceEventEXT( device, pDeviceEventInfo, pAllocator, pFence )
```

<a id="sym-1943784"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkRegisterDisplayEventEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4326 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkRegisterDisplayEventEXT(VkDevice device,VkDisplayKHR display,const VkDisplayEventInfoEXT * pDisplayEventInfo,const VkAllocationCallbacks * pAllocator,VkFence * pFence) const
```

AST · строки 4326–4333

```
4332 Возвращает ::vkRegisterDisplayEventEXT( device, display, pDisplayEventInfo, pAllocator, pFence )
```

<a id="sym-1943785"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainCounterEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4335 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainCounterEXT(VkDevice device,VkSwapchainKHR swapchain,VkSurfaceCounterFlagBitsEXT counter,uint64_t * pCounterValue) const
```

AST · строки 4335–4341

```
4340 Возвращает ::vkGetSwapchainCounterEXT( device, swapchain, counter, pCounterValue )
```

<a id="sym-1943786"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRefreshCycleDurationGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4345 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRefreshCycleDurationGOOGLE(VkDevice device,VkSwapchainKHR swapchain,VkRefreshCycleDurationGOOGLE * pDisplayTimingProperties) const
```

AST · строки 4345–4350

```
4349 Возвращает ::vkGetRefreshCycleDurationGOOGLE( device, swapchain, pDisplayTimingProperties )
```

<a id="sym-1943787"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPastPresentationTimingGOOGLE

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4352 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPastPresentationTimingGOOGLE(VkDevice device,VkSwapchainKHR swapchain,uint32_t * pPresentationTimingCount,VkPastPresentationTimingGOOGLE * pPresentationTimings) const
```

AST · строки 4352–4358

```
4357 Возвращает ::vkGetPastPresentationTimingGOOGLE( device, swapchain, pPresentationTimingCount, pPresentationTimings )
```

<a id="sym-1943788"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDiscardRectangleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4362 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDiscardRectangleEXT(VkCommandBuffer commandBuffer,uint32_t firstDiscardRectangle,uint32_t discardRectangleCount,const VkRect2D * pDiscardRectangles) const
```

AST · строки 4362–4368

```
4367 Возвращает ::vkCmdSetDiscardRectangleEXT( commandBuffer, firstDiscardRectangle, discardRectangleCount, pDiscardRectangles )
```

<a id="sym-1943789"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDiscardRectangleEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4370 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDiscardRectangleEnableEXT(VkCommandBuffer commandBuffer,VkBool32 discardRectangleEnable) const
```

AST · строки 4370–4373

```
4372 Возвращает ::vkCmdSetDiscardRectangleEnableEXT( commandBuffer, discardRectangleEnable )
```

<a id="sym-1943790"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDiscardRectangleModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4375 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDiscardRectangleModeEXT(VkCommandBuffer commandBuffer,VkDiscardRectangleModeEXT discardRectangleMode) const
```

AST · строки 4375–4378

```
4377 Возвращает ::vkCmdSetDiscardRectangleModeEXT( commandBuffer, discardRectangleMode )
```

<a id="sym-1943791"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetHdrMetadataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4382 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetHdrMetadataEXT(VkDevice device,uint32_t swapchainCount,const VkSwapchainKHR * pSwapchains,const VkHdrMetadataEXT * pMetadata) const
```

AST · строки 4382–4388

```
4387 Возвращает ::vkSetHdrMetadataEXT( device, swapchainCount, pSwapchains, pMetadata )
```

<a id="sym-1943792"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4392 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRenderPass2KHR(VkDevice device,const VkRenderPassCreateInfo2 * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkRenderPass * pRenderPass) const
```

AST · строки 4392–4398

```
4397 Возвращает ::vkCreateRenderPass2KHR( device, pCreateInfo, pAllocator, pRenderPass )
```

<a id="sym-1943793"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4400 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginRenderPass2KHR(VkCommandBuffer commandBuffer,const VkRenderPassBeginInfo * pRenderPassBegin,const VkSubpassBeginInfo * pSubpassBeginInfo) const
```

AST · строки 4400–4405

```
4404 Возвращает ::vkCmdBeginRenderPass2KHR( commandBuffer, pRenderPassBegin, pSubpassBeginInfo )
```

<a id="sym-1943794"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdNextSubpass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4407 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdNextSubpass2KHR(VkCommandBuffer commandBuffer,const VkSubpassBeginInfo * pSubpassBeginInfo,const VkSubpassEndInfo * pSubpassEndInfo) const
```

AST · строки 4407–4412

```
4411 Возвращает ::vkCmdNextSubpass2KHR( commandBuffer, pSubpassBeginInfo, pSubpassEndInfo )
```

<a id="sym-1943795"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderPass2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4414 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndRenderPass2KHR(VkCommandBuffer commandBuffer,const VkSubpassEndInfo * pSubpassEndInfo) const
```

AST · строки 4414–4417

```
4416 Возвращает ::vkCmdEndRenderPass2KHR( commandBuffer, pSubpassEndInfo )
```

<a id="sym-1943796"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainStatusKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4421 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainStatusKHR(VkDevice device,VkSwapchainKHR swapchain) const
```

AST · строки 4421–4424

```
4423 Возвращает ::vkGetSwapchainStatusKHR( device, swapchain )
```

<a id="sym-1943797"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalFencePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4428 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceExternalFencePropertiesKHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceExternalFenceInfo * pExternalFenceInfo,VkExternalFenceProperties * pExternalFenceProperties) const
```

AST · строки 4428–4433

```
4432 Возвращает ::vkGetPhysicalDeviceExternalFencePropertiesKHR( physicalDevice, pExternalFenceInfo, pExternalFenceProperties )
```

<a id="sym-1943798"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportFenceWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4438 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportFenceWin32HandleKHR(VkDevice device,const VkImportFenceWin32HandleInfoKHR * pImportFenceWin32HandleInfo) const
```

AST · строки 4438–4441

```
4440 Возвращает ::vkImportFenceWin32HandleKHR( device, pImportFenceWin32HandleInfo )
```

<a id="sym-1943799"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetFenceWin32HandleKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4443 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetFenceWin32HandleKHR(VkDevice device,const VkFenceGetWin32HandleInfoKHR * pGetWin32HandleInfo,HANDLE * pHandle) const
```

AST · строки 4443–4446

```
4445 Возвращает ::vkGetFenceWin32HandleKHR( device, pGetWin32HandleInfo, pHandle )
```

<a id="sym-1943800"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportFenceFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4451 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkImportFenceFdKHR(VkDevice device,const VkImportFenceFdInfoKHR * pImportFenceFdInfo) const
```

AST · строки 4451–4454

```
4453 Возвращает ::vkImportFenceFdKHR( device, pImportFenceFdInfo )
```

<a id="sym-1943801"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetFenceFdKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4456 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetFenceFdKHR(VkDevice device,const VkFenceGetFdInfoKHR * pGetFdInfo,int * pFd) const
```

AST · строки 4456–4459

```
4458 Возвращает ::vkGetFenceFdKHR( device, pGetFdInfo, pFd )
```

<a id="sym-1943802"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4464 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR(VkPhysicalDevice physicalDevice,uint32_t queueFamilyIndex,uint32_t * pCounterCount,VkPerformanceCounterKHR * pCounters,VkPerformanceCounterDescriptionKHR * pCounterDescriptions) const
```

AST · строки 4464–4472

```
4470 Возвращает ::vkEnumeratePhysicalDeviceQueueFamilyPerformanceQueryCountersKHR( physicalDevice, queueFamilyIndex, pCounterCount, pCounters, pCounterDescriptions )
```

<a id="sym-1943803"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4474 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR(VkPhysicalDevice physicalDevice,const VkQueryPoolPerformanceCreateInfoKHR * pPerformanceQueryCreateInfo,uint32_t * pNumPasses) const
```

AST · строки 4474–4479

```
4478 Возвращает ::vkGetPhysicalDeviceQueueFamilyPerformanceQueryPassesKHR( physicalDevice, pPerformanceQueryCreateInfo, pNumPasses )
```

<a id="sym-1943804"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireProfilingLockKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4481 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireProfilingLockKHR(VkDevice device,const VkAcquireProfilingLockInfoKHR * pInfo) const
```

AST · строки 4481–4484

```
4483 Возвращает ::vkAcquireProfilingLockKHR( device, pInfo )
```

<a id="sym-1943805"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseProfilingLockKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4486 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseProfilingLockKHR(VkDevice device) const
```

AST · строки 4486–4489

```
4488 Возвращает ::vkReleaseProfilingLockKHR( device )
```

<a id="sym-1943806"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4493 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceCapabilities2KHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceSurfaceInfo2KHR * pSurfaceInfo,VkSurfaceCapabilities2KHR * pSurfaceCapabilities) const
```

AST · строки 4493–4498

```
4497 Возвращает ::vkGetPhysicalDeviceSurfaceCapabilities2KHR( physicalDevice, pSurfaceInfo, pSurfaceCapabilities )
```

<a id="sym-1943807"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceFormats2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4500 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfaceFormats2KHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceSurfaceInfo2KHR * pSurfaceInfo,uint32_t * pSurfaceFormatCount,VkSurfaceFormat2KHR * pSurfaceFormats) const
```

AST · строки 4500–4506

```
4505 Возвращает ::vkGetPhysicalDeviceSurfaceFormats2KHR( physicalDevice, pSurfaceInfo, pSurfaceFormatCount, pSurfaceFormats )
```

<a id="sym-1943808"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4510 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayProperties2KHR(VkPhysicalDevice physicalDevice,uint32_t * pPropertyCount,VkDisplayProperties2KHR * pProperties) const
```

AST · строки 4510–4515

```
4514 Возвращает ::vkGetPhysicalDeviceDisplayProperties2KHR( physicalDevice, pPropertyCount, pProperties )
```

<a id="sym-1943809"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayPlaneProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4517 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDisplayPlaneProperties2KHR(VkPhysicalDevice physicalDevice,uint32_t * pPropertyCount,VkDisplayPlaneProperties2KHR * pProperties) const
```

AST · строки 4517–4522

```
4521 Возвращает ::vkGetPhysicalDeviceDisplayPlaneProperties2KHR( physicalDevice, pPropertyCount, pProperties )
```

<a id="sym-1943810"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayModeProperties2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4524 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayModeProperties2KHR(VkPhysicalDevice physicalDevice,VkDisplayKHR display,uint32_t * pPropertyCount,VkDisplayModeProperties2KHR * pProperties) const
```

AST · строки 4524–4530

```
4529 Возвращает ::vkGetDisplayModeProperties2KHR( physicalDevice, display, pPropertyCount, pProperties )
```

<a id="sym-1943811"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayPlaneCapabilities2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4532 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDisplayPlaneCapabilities2KHR(VkPhysicalDevice physicalDevice,const VkDisplayPlaneInfo2KHR * pDisplayPlaneInfo,VkDisplayPlaneCapabilities2KHR * pCapabilities) const
```

AST · строки 4532–4537

```
4536 Возвращает ::vkGetDisplayPlaneCapabilities2KHR( physicalDevice, pDisplayPlaneInfo, pCapabilities )
```

<a id="sym-1943812"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateIOSSurfaceMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4542 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateIOSSurfaceMVK(VkInstance instance,const VkIOSSurfaceCreateInfoMVK * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 4542–4548

```
4547 Возвращает ::vkCreateIOSSurfaceMVK( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943813"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateMacOSSurfaceMVK

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4554 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateMacOSSurfaceMVK(VkInstance instance,const VkMacOSSurfaceCreateInfoMVK * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 4554–4560

```
4559 Возвращает ::vkCreateMacOSSurfaceMVK( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943814"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetDebugUtilsObjectNameEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4565 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetDebugUtilsObjectNameEXT(VkDevice device,const VkDebugUtilsObjectNameInfoEXT * pNameInfo) const
```

AST · строки 4565–4568

```
4567 Возвращает ::vkSetDebugUtilsObjectNameEXT( device, pNameInfo )
```

<a id="sym-1943815"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetDebugUtilsObjectTagEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4570 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetDebugUtilsObjectTagEXT(VkDevice device,const VkDebugUtilsObjectTagInfoEXT * pTagInfo) const
```

AST · строки 4570–4573

```
4572 Возвращает ::vkSetDebugUtilsObjectTagEXT( device, pTagInfo )
```

<a id="sym-1943816"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueBeginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4575 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueBeginDebugUtilsLabelEXT(VkQueue queue,const VkDebugUtilsLabelEXT * pLabelInfo) const
```

AST · строки 4575–4578

```
4577 Возвращает ::vkQueueBeginDebugUtilsLabelEXT( queue, pLabelInfo )
```

<a id="sym-1943817"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueEndDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4580 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueEndDebugUtilsLabelEXT(VkQueue queue) const
```

AST · строки 4580–4583

```
4582 Возвращает ::vkQueueEndDebugUtilsLabelEXT( queue )
```

<a id="sym-1943818"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueInsertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4585 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueInsertDebugUtilsLabelEXT(VkQueue queue,const VkDebugUtilsLabelEXT * pLabelInfo) const
```

AST · строки 4585–4588

```
4587 Возвращает ::vkQueueInsertDebugUtilsLabelEXT( queue, pLabelInfo )
```

<a id="sym-1943819"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4590 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBeginDebugUtilsLabelEXT(VkCommandBuffer commandBuffer,const VkDebugUtilsLabelEXT * pLabelInfo) const
```

AST · строки 4590–4593

```
4592 Возвращает ::vkCmdBeginDebugUtilsLabelEXT( commandBuffer, pLabelInfo )
```

<a id="sym-1943820"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4595 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEndDebugUtilsLabelEXT(VkCommandBuffer commandBuffer) const
```

AST · строки 4595–4598

```
4597 Возвращает ::vkCmdEndDebugUtilsLabelEXT( commandBuffer )
```

<a id="sym-1943821"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdInsertDebugUtilsLabelEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4600 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdInsertDebugUtilsLabelEXT(VkCommandBuffer commandBuffer,const VkDebugUtilsLabelEXT * pLabelInfo) const
```

AST · строки 4600–4603

```
4602 Возвращает ::vkCmdInsertDebugUtilsLabelEXT( commandBuffer, pLabelInfo )
```

<a id="sym-1943822"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4605 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDebugUtilsMessengerEXT(VkInstance instance,const VkDebugUtilsMessengerCreateInfoEXT * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkDebugUtilsMessengerEXT * pMessenger) const
```

AST · строки 4605–4611

```
4610 Возвращает ::vkCreateDebugUtilsMessengerEXT( instance, pCreateInfo, pAllocator, pMessenger )
```

<a id="sym-1943823"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDebugUtilsMessengerEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4613 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDebugUtilsMessengerEXT(VkInstance instance,VkDebugUtilsMessengerEXT messenger,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 4613–4618

```
4617 Возвращает ::vkDestroyDebugUtilsMessengerEXT( instance, messenger, pAllocator )
```

<a id="sym-1943824"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSubmitDebugUtilsMessageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4620 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSubmitDebugUtilsMessageEXT(VkInstance instance,VkDebugUtilsMessageSeverityFlagBitsEXT messageSeverity,VkDebugUtilsMessageTypeFlagsEXT messageTypes,const VkDebugUtilsMessengerCallbackDataEXT * pCallbackData) const
```

AST · строки 4620–4626

```
4625 Возвращает ::vkSubmitDebugUtilsMessageEXT( instance, messageSeverity, messageTypes, pCallbackData )
```

<a id="sym-1943825"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAndroidHardwareBufferPropertiesANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4631 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAndroidHardwareBufferPropertiesANDROID(VkDevice device,const struct AHardwareBuffer * buffer,VkAndroidHardwareBufferPropertiesANDROID * pProperties) const
```

AST · строки 4631–4636

```
4635 Возвращает ::vkGetAndroidHardwareBufferPropertiesANDROID( device, buffer, pProperties )
```

<a id="sym-1943826"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryAndroidHardwareBufferANDROID

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4638 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryAndroidHardwareBufferANDROID(VkDevice device,const VkMemoryGetAndroidHardwareBufferInfoANDROID * pInfo,struct AHardwareBuffer ** pBuffer) const
```

AST · строки 4638–4643

```
4642 Возвращает ::vkGetMemoryAndroidHardwareBufferANDROID( device, pInfo, pBuffer )
```

<a id="sym-1943827"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateExecutionGraphPipelinesAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4649 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateExecutionGraphPipelinesAMDX(VkDevice device,VkPipelineCache pipelineCache,uint32_t createInfoCount,const VkExecutionGraphPipelineCreateInfoAMDX * pCreateInfos,const VkAllocationCallbacks * pAllocator,VkPipeline * pPipelines) const
```

AST · строки 4649–4657

```
4656 Возвращает ::vkCreateExecutionGraphPipelinesAMDX( device, pipelineCache, createInfoCount, pCreateInfos, pAllocator, pPipelines )
```

<a id="sym-1943828"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetExecutionGraphPipelineScratchSizeAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4659 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetExecutionGraphPipelineScratchSizeAMDX(VkDevice device,VkPipeline executionGraph,VkExecutionGraphPipelineScratchSizeAMDX * pSizeInfo) const
```

AST · строки 4659–4664

```
4663 Возвращает ::vkGetExecutionGraphPipelineScratchSizeAMDX( device, executionGraph, pSizeInfo )
```

<a id="sym-1943829"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetExecutionGraphPipelineNodeIndexAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4666 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetExecutionGraphPipelineNodeIndexAMDX(VkDevice device,VkPipeline executionGraph,const VkPipelineShaderStageNodeCreateInfoAMDX * pNodeInfo,uint32_t * pNodeIndex) const
```

AST · строки 4666–4672

```
4671 Возвращает ::vkGetExecutionGraphPipelineNodeIndexAMDX( device, executionGraph, pNodeInfo, pNodeIndex )
```

<a id="sym-1943830"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdInitializeGraphScratchMemoryAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4674 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdInitializeGraphScratchMemoryAMDX(VkCommandBuffer commandBuffer,VkPipeline executionGraph,VkDeviceAddress scratch,VkDeviceSize scratchSize) const
```

AST · строки 4674–4680

```
4679 Возвращает ::vkCmdInitializeGraphScratchMemoryAMDX( commandBuffer, executionGraph, scratch, scratchSize )
```

<a id="sym-1943831"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchGraphAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4682 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchGraphAMDX(VkCommandBuffer commandBuffer,VkDeviceAddress scratch,VkDeviceSize scratchSize,const VkDispatchGraphCountInfoAMDX * pCountInfo) const
```

AST · строки 4682–4688

```
4687 Возвращает ::vkCmdDispatchGraphAMDX( commandBuffer, scratch, scratchSize, pCountInfo )
```

<a id="sym-1943832"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchGraphIndirectAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4690 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchGraphIndirectAMDX(VkCommandBuffer commandBuffer,VkDeviceAddress scratch,VkDeviceSize scratchSize,const VkDispatchGraphCountInfoAMDX * pCountInfo) const
```

AST · строки 4690–4696

```
4695 Возвращает ::vkCmdDispatchGraphIndirectAMDX( commandBuffer, scratch, scratchSize, pCountInfo )
```

<a id="sym-1943833"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchGraphIndirectCountAMDX

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4698 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchGraphIndirectCountAMDX(VkCommandBuffer commandBuffer,VkDeviceAddress scratch,VkDeviceSize scratchSize,VkDeviceAddress countInfo) const
```

AST · строки 4698–4704

```
4703 Возвращает ::vkCmdDispatchGraphIndirectCountAMDX( commandBuffer, scratch, scratchSize, countInfo )
```

<a id="sym-1943834"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWriteSamplerDescriptorsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4709 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWriteSamplerDescriptorsEXT(VkDevice device,uint32_t samplerCount,const VkSamplerCreateInfo * pSamplers,const VkHostAddressRangeEXT * pDescriptors) const
```

AST · строки 4709–4715

```
4714 Возвращает ::vkWriteSamplerDescriptorsEXT( device, samplerCount, pSamplers, pDescriptors )
```

<a id="sym-1943835"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWriteResourceDescriptorsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4717 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWriteResourceDescriptorsEXT(VkDevice device,uint32_t resourceCount,const VkResourceDescriptorInfoEXT * pResources,const VkHostAddressRangeEXT * pDescriptors) const
```

AST · строки 4717–4723

```
4722 Возвращает ::vkWriteResourceDescriptorsEXT( device, resourceCount, pResources, pDescriptors )
```

<a id="sym-1943836"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindSamplerHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4725 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindSamplerHeapEXT(VkCommandBuffer commandBuffer,const VkBindHeapInfoEXT * pBindInfo) const
```

AST · строки 4725–4728

```
4727 Возвращает ::vkCmdBindSamplerHeapEXT( commandBuffer, pBindInfo )
```

<a id="sym-1943837"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindResourceHeapEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4730 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindResourceHeapEXT(VkCommandBuffer commandBuffer,const VkBindHeapInfoEXT * pBindInfo) const
```

AST · строки 4730–4733

```
4732 Возвращает ::vkCmdBindResourceHeapEXT( commandBuffer, pBindInfo )
```

<a id="sym-1943838"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4735 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPushDataEXT(VkCommandBuffer commandBuffer,const VkPushDataInfoEXT * pPushDataInfo) const
```

AST · строки 4735–4738

```
4737 Возвращает ::vkCmdPushDataEXT( commandBuffer, pPushDataInfo )
```

<a id="sym-1943839"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageOpaqueCaptureDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4740 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageOpaqueCaptureDataEXT(VkDevice device,uint32_t imageCount,const VkImage * pImages,VkHostAddressRangeEXT * pDatas) const
```

AST · строки 4740–4746

```
4745 Возвращает ::vkGetImageOpaqueCaptureDataEXT( device, imageCount, pImages, pDatas )
```

<a id="sym-1943840"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDescriptorSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4748 · function

```
VkDeviceSize VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceDescriptorSizeEXT(VkPhysicalDevice physicalDevice,VkDescriptorType descriptorType) const
```

AST · строки 4748–4751

```
4750 Возвращает ::vkGetPhysicalDeviceDescriptorSizeEXT( physicalDevice, descriptorType )
```

<a id="sym-1943841"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkRegisterCustomBorderColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4753 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkRegisterCustomBorderColorEXT(VkDevice device,const VkSamplerCustomBorderColorCreateInfoEXT * pBorderColor,VkBool32 requestIndex,uint32_t * pIndex) const
```

AST · строки 4753–4759

```
4758 Возвращает ::vkRegisterCustomBorderColorEXT( device, pBorderColor, requestIndex, pIndex )
```

<a id="sym-1943842"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnregisterCustomBorderColorEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4761 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnregisterCustomBorderColorEXT(VkDevice device,uint32_t index) const
```

AST · строки 4761–4764

```
4763 Возвращает ::vkUnregisterCustomBorderColorEXT( device, index )
```

<a id="sym-1943843"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetTensorOpaqueCaptureDataARM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4766 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetTensorOpaqueCaptureDataARM(VkDevice device,uint32_t tensorCount,const VkTensorARM * pTensors,VkHostAddressRangeEXT * pDatas) const
```

AST · строки 4766–4772

```
4771 Возвращает ::vkGetTensorOpaqueCaptureDataARM( device, tensorCount, pTensors, pDatas )
```

<a id="sym-1943844"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetSampleLocationsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4776 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetSampleLocationsEXT(VkCommandBuffer commandBuffer,const VkSampleLocationsInfoEXT * pSampleLocationsInfo) const
```

AST · строки 4776–4779

```
4778 Возвращает ::vkCmdSetSampleLocationsEXT( commandBuffer, pSampleLocationsInfo )
```

<a id="sym-1943845"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMultisamplePropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4781 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceMultisamplePropertiesEXT(VkPhysicalDevice physicalDevice,VkSampleCountFlagBits samples,VkMultisamplePropertiesEXT * pMultisampleProperties) const
```

AST · строки 4781–4786

```
4785 Возвращает ::vkGetPhysicalDeviceMultisamplePropertiesEXT( physicalDevice, samples, pMultisampleProperties )
```

<a id="sym-1943846"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4790 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageMemoryRequirements2KHR(VkDevice device,const VkImageMemoryRequirementsInfo2 * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 4790–4795

```
4794 Возвращает ::vkGetImageMemoryRequirements2KHR( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943847"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4797 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferMemoryRequirements2KHR(VkDevice device,const VkBufferMemoryRequirementsInfo2 * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 4797–4802

```
4801 Возвращает ::vkGetBufferMemoryRequirements2KHR( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943848"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSparseMemoryRequirements2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4804 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSparseMemoryRequirements2KHR(VkDevice device,const VkImageSparseMemoryRequirementsInfo2 * pInfo,uint32_t * pSparseMemoryRequirementCount,VkSparseImageMemoryRequirements2 * pSparseMemoryRequirements) const
```

AST · строки 4804–4810

```
4809 Возвращает ::vkGetImageSparseMemoryRequirements2KHR( device, pInfo, pSparseMemoryRequirementCount, pSparseMemoryRequirements )
```

<a id="sym-1943849"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4814 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateAccelerationStructureKHR(VkDevice device,const VkAccelerationStructureCreateInfoKHR * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkAccelerationStructureKHR * pAccelerationStructure) const
```

AST · строки 4814–4820

```
4819 Возвращает ::vkCreateAccelerationStructureKHR( device, pCreateInfo, pAllocator, pAccelerationStructure )
```

<a id="sym-1943850"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4822 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyAccelerationStructureKHR(VkDevice device,VkAccelerationStructureKHR accelerationStructure,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 4822–4827

```
4826 Возвращает ::vkDestroyAccelerationStructureKHR( device, accelerationStructure, pAllocator )
```

<a id="sym-1943851"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBuildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4829 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBuildAccelerationStructuresKHR(VkCommandBuffer commandBuffer,uint32_t infoCount,const VkAccelerationStructureBuildGeometryInfoKHR * pInfos,const VkAccelerationStructureBuildRangeInfoKHR * const * ppBuildRangeInfos) const
```

AST · строки 4829–4835

```
4834 Возвращает ::vkCmdBuildAccelerationStructuresKHR( commandBuffer, infoCount, pInfos, ppBuildRangeInfos )
```

<a id="sym-1943852"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBuildAccelerationStructuresIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4837 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBuildAccelerationStructuresIndirectKHR(VkCommandBuffer commandBuffer,uint32_t infoCount,const VkAccelerationStructureBuildGeometryInfoKHR * pInfos,const VkDeviceAddress * pIndirectDeviceAddresses,const uint32_t * pIndirectStrides,const uint32_t * const * ppMaxPrimitiveCounts) const
```

AST · строки 4837–4846

```
4844 Возвращает ::vkCmdBuildAccelerationStructuresIndirectKHR( commandBuffer, infoCount, pInfos, pIndirectDeviceAddresses, pIndirectStrides, ppMaxPrimitiveCounts )
```

<a id="sym-1943853"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBuildAccelerationStructuresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4848 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBuildAccelerationStructuresKHR(VkDevice device,VkDeferredOperationKHR deferredOperation,uint32_t infoCount,const VkAccelerationStructureBuildGeometryInfoKHR * pInfos,const VkAccelerationStructureBuildRangeInfoKHR * const * ppBuildRangeInfos) const
```

AST · строки 4848–4855

```
4854 Возвращает ::vkBuildAccelerationStructuresKHR( device, deferredOperation, infoCount, pInfos, ppBuildRangeInfos )
```

<a id="sym-1943854"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4857 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyAccelerationStructureKHR(VkDevice device,VkDeferredOperationKHR deferredOperation,const VkCopyAccelerationStructureInfoKHR * pInfo) const
```

AST · строки 4857–4862

```
4861 Возвращает ::vkCopyAccelerationStructureKHR( device, deferredOperation, pInfo )
```

<a id="sym-1943855"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4864 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyAccelerationStructureToMemoryKHR(VkDevice device,VkDeferredOperationKHR deferredOperation,const VkCopyAccelerationStructureToMemoryInfoKHR * pInfo) const
```

AST · строки 4864–4869

```
4868 Возвращает ::vkCopyAccelerationStructureToMemoryKHR( device, deferredOperation, pInfo )
```

<a id="sym-1943856"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4871 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyMemoryToAccelerationStructureKHR(VkDevice device,VkDeferredOperationKHR deferredOperation,const VkCopyMemoryToAccelerationStructureInfoKHR * pInfo) const
```

AST · строки 4871–4876

```
4875 Возвращает ::vkCopyMemoryToAccelerationStructureKHR( device, deferredOperation, pInfo )
```

<a id="sym-1943857"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWriteAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4878 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWriteAccelerationStructuresPropertiesKHR(VkDevice device,uint32_t accelerationStructureCount,const VkAccelerationStructureKHR * pAccelerationStructures,VkQueryType queryType,size_t dataSize,void * pData,size_t stride) const
```

AST · строки 4878–4887

```
4886 Возвращает ::vkWriteAccelerationStructuresPropertiesKHR( device, accelerationStructureCount, pAccelerationStructures, queryType, dataSize, pData, stride )
```

<a id="sym-1943858"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4889 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyAccelerationStructureKHR(VkCommandBuffer commandBuffer,const VkCopyAccelerationStructureInfoKHR * pInfo) const
```

AST · строки 4889–4892

```
4891 Возвращает ::vkCmdCopyAccelerationStructureKHR( commandBuffer, pInfo )
```

<a id="sym-1943859"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyAccelerationStructureToMemoryKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4894 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyAccelerationStructureToMemoryKHR(VkCommandBuffer commandBuffer,const VkCopyAccelerationStructureToMemoryInfoKHR * pInfo) const
```

AST · строки 4894–4898

```
4897 Возвращает ::vkCmdCopyAccelerationStructureToMemoryKHR( commandBuffer, pInfo )
```

<a id="sym-1943860"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyMemoryToAccelerationStructureKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4900 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyMemoryToAccelerationStructureKHR(VkCommandBuffer commandBuffer,const VkCopyMemoryToAccelerationStructureInfoKHR * pInfo) const
```

AST · строки 4900–4904

```
4903 Возвращает ::vkCmdCopyMemoryToAccelerationStructureKHR( commandBuffer, pInfo )
```

<a id="sym-1943861"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureDeviceAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4906 · function

```
VkDeviceAddress VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureDeviceAddressKHR(VkDevice device,const VkAccelerationStructureDeviceAddressInfoKHR * pInfo) const
```

AST · строки 4906–4910

```
4909 Возвращает ::vkGetAccelerationStructureDeviceAddressKHR( device, pInfo )
```

<a id="sym-1943862"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteAccelerationStructuresPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4912 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteAccelerationStructuresPropertiesKHR(VkCommandBuffer commandBuffer,uint32_t accelerationStructureCount,const VkAccelerationStructureKHR * pAccelerationStructures,VkQueryType queryType,VkQueryPool queryPool,uint32_t firstQuery) const
```

AST · строки 4912–4921

```
4919 Возвращает ::vkCmdWriteAccelerationStructuresPropertiesKHR( commandBuffer, accelerationStructureCount, pAccelerationStructures, queryType, queryPool, firstQuery )
```

<a id="sym-1943863"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceAccelerationStructureCompatibilityKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4923 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceAccelerationStructureCompatibilityKHR(VkDevice device,const VkAccelerationStructureVersionInfoKHR * pVersionInfo,VkAccelerationStructureCompatibilityKHR * pCompatibility) const
```

AST · строки 4923–4928

```
4927 Возвращает ::vkGetDeviceAccelerationStructureCompatibilityKHR( device, pVersionInfo, pCompatibility )
```

<a id="sym-1943864"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureBuildSizesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4930 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureBuildSizesKHR(VkDevice device,VkAccelerationStructureBuildTypeKHR buildType,const VkAccelerationStructureBuildGeometryInfoKHR * pBuildInfo,const uint32_t * pMaxPrimitiveCounts,VkAccelerationStructureBuildSizesInfoKHR * pSizeInfo) const
```

AST · строки 4930–4937

```
4936 Возвращает ::vkGetAccelerationStructureBuildSizesKHR( device, buildType, pBuildInfo, pMaxPrimitiveCounts, pSizeInfo )
```

<a id="sym-1943865"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdTraceRaysKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4941 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdTraceRaysKHR(VkCommandBuffer commandBuffer,const VkStridedDeviceAddressRegionKHR * pRaygenShaderBindingTable,const VkStridedDeviceAddressRegionKHR * pMissShaderBindingTable,const VkStridedDeviceAddressRegionKHR * pHitShaderBindingTable,const VkStridedDeviceAddressRegionKHR * pCallableShaderBindingTable,uint32_t width,uint32_t height,uint32_t depth) const
```

AST · строки 4941–4952

```
4950 Возвращает ::vkCmdTraceRaysKHR( commandBuffer, pRaygenShaderBindingTable, pMissShaderBindingTable, pHitShaderBindingTable, pCallableShaderBindingTable, width, height, depth )
```

<a id="sym-1943866"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRayTracingPipelinesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4954 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRayTracingPipelinesKHR(VkDevice device,VkDeferredOperationKHR deferredOperation,VkPipelineCache pipelineCache,uint32_t createInfoCount,const VkRayTracingPipelineCreateInfoKHR * pCreateInfos,const VkAllocationCallbacks * pAllocator,VkPipeline * pPipelines) const
```

AST · строки 4954–4963

```
4962 Возвращает ::vkCreateRayTracingPipelinesKHR( device, deferredOperation, pipelineCache, createInfoCount, pCreateInfos, pAllocator, pPipelines )
```

<a id="sym-1943867"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingShaderGroupHandlesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4965 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingShaderGroupHandlesKHR(VkDevice device,VkPipeline pipeline,uint32_t firstGroup,uint32_t groupCount,size_t dataSize,void * pData) const
```

AST · строки 4965–4969

```
4968 Возвращает ::vkGetRayTracingShaderGroupHandlesKHR( device, pipeline, firstGroup, groupCount, dataSize, pData )
```

<a id="sym-1943868"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingCaptureReplayShaderGroupHandlesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4971 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingCaptureReplayShaderGroupHandlesKHR(VkDevice device,VkPipeline pipeline,uint32_t firstGroup,uint32_t groupCount,size_t dataSize,void * pData) const
```

AST · строки 4971–4975

```
4974 Возвращает ::vkGetRayTracingCaptureReplayShaderGroupHandlesKHR( device, pipeline, firstGroup, groupCount, dataSize, pData )
```

<a id="sym-1943869"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdTraceRaysIndirectKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4977 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdTraceRaysIndirectKHR(VkCommandBuffer commandBuffer,const VkStridedDeviceAddressRegionKHR * pRaygenShaderBindingTable,const VkStridedDeviceAddressRegionKHR * pMissShaderBindingTable,const VkStridedDeviceAddressRegionKHR * pHitShaderBindingTable,const VkStridedDeviceAddressRegionKHR * pCallableShaderBindingTable,VkDeviceAddress indirectDeviceAddress) const
```

AST · строки 4977–4986

```
4984 Возвращает ::vkCmdTraceRaysIndirectKHR( commandBuffer, pRaygenShaderBindingTable, pMissShaderBindingTable, pHitShaderBindingTable, pCallableShaderBindingTable, indirectDeviceAddress )
```

<a id="sym-1943870"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingShaderGroupStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4988 · function

```
VkDeviceSize VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingShaderGroupStackSizeKHR(VkDevice device,VkPipeline pipeline,uint32_t group,VkShaderGroupShaderKHR groupShader) const
```

AST · строки 4988–4994

```
4993 Возвращает ::vkGetRayTracingShaderGroupStackSizeKHR( device, pipeline, group, groupShader )
```

<a id="sym-1943871"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRayTracingPipelineStackSizeKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 4996 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRayTracingPipelineStackSizeKHR(VkCommandBuffer commandBuffer,uint32_t pipelineStackSize) const
```

AST · строки 4996–4999

```
4998 Возвращает ::vkCmdSetRayTracingPipelineStackSizeKHR( commandBuffer, pipelineStackSize )
```

<a id="sym-1943872"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSamplerYcbcrConversionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5003 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateSamplerYcbcrConversionKHR(VkDevice device,const VkSamplerYcbcrConversionCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSamplerYcbcrConversion * pYcbcrConversion) const
```

AST · строки 5003–5009

```
5008 Возвращает ::vkCreateSamplerYcbcrConversionKHR( device, pCreateInfo, pAllocator, pYcbcrConversion )
```

<a id="sym-1943873"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySamplerYcbcrConversionKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5011 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroySamplerYcbcrConversionKHR(VkDevice device,VkSamplerYcbcrConversion ycbcrConversion,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5011–5016

```
5015 Возвращает ::vkDestroySamplerYcbcrConversionKHR( device, ycbcrConversion, pAllocator )
```

<a id="sym-1943874"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindBufferMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5020 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindBufferMemory2KHR(VkDevice device,uint32_t bindInfoCount,const VkBindBufferMemoryInfo * pBindInfos) const
```

AST · строки 5020–5023

```
5022 Возвращает ::vkBindBufferMemory2KHR( device, bindInfoCount, pBindInfos )
```

<a id="sym-1943875"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindImageMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5025 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindImageMemory2KHR(VkDevice device,uint32_t bindInfoCount,const VkBindImageMemoryInfo * pBindInfos) const
```

AST · строки 5025–5028

```
5027 Возвращает ::vkBindImageMemory2KHR( device, bindInfoCount, pBindInfos )
```

<a id="sym-1943876"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageDrmFormatModifierPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5032 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageDrmFormatModifierPropertiesEXT(VkDevice device,VkImage image,VkImageDrmFormatModifierPropertiesEXT * pProperties) const
```

AST · строки 5032–5037

```
5036 Возвращает ::vkGetImageDrmFormatModifierPropertiesEXT( device, image, pProperties )
```

<a id="sym-1943877"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5041 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateValidationCacheEXT(VkDevice device,const VkValidationCacheCreateInfoEXT * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkValidationCacheEXT * pValidationCache) const
```

AST · строки 5041–5047

```
5046 Возвращает ::vkCreateValidationCacheEXT( device, pCreateInfo, pAllocator, pValidationCache )
```

<a id="sym-1943878"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyValidationCacheEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5050 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyValidationCacheEXT(VkDevice device,VkValidationCacheEXT validationCache,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5050–5053

```
5052 Возвращает ::vkDestroyValidationCacheEXT( device, validationCache, pAllocator )
```

<a id="sym-1943879"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMergeValidationCachesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5055 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMergeValidationCachesEXT(VkDevice device,VkValidationCacheEXT dstCache,uint32_t srcCacheCount,const VkValidationCacheEXT * pSrcCaches) const
```

AST · строки 5055–5061

```
5060 Возвращает ::vkMergeValidationCachesEXT( device, dstCache, srcCacheCount, pSrcCaches )
```

<a id="sym-1943880"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetValidationCacheDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5063 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetValidationCacheDataEXT(VkDevice device,VkValidationCacheEXT validationCache,size_t * pDataSize,void * pData) const
```

AST · строки 5063–5066

```
5065 Возвращает ::vkGetValidationCacheDataEXT( device, validationCache, pDataSize, pData )
```

<a id="sym-1943881"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindShadingRateImageNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5070 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindShadingRateImageNV(VkCommandBuffer commandBuffer,VkImageView imageView,VkImageLayout imageLayout) const
```

AST · строки 5070–5073

```
5072 Возвращает ::vkCmdBindShadingRateImageNV( commandBuffer, imageView, imageLayout )
```

<a id="sym-1943882"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportShadingRatePaletteNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5075 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportShadingRatePaletteNV(VkCommandBuffer commandBuffer,uint32_t firstViewport,uint32_t viewportCount,const VkShadingRatePaletteNV * pShadingRatePalettes) const
```

AST · строки 5075–5081

```
5080 Возвращает ::vkCmdSetViewportShadingRatePaletteNV( commandBuffer, firstViewport, viewportCount, pShadingRatePalettes )
```

<a id="sym-1943883"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCoarseSampleOrderNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5083 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCoarseSampleOrderNV(VkCommandBuffer commandBuffer,VkCoarseSampleOrderTypeNV sampleOrderType,uint32_t customSampleOrderCount,const VkCoarseSampleOrderCustomNV * pCustomSampleOrders) const
```

AST · строки 5083–5089

```
5088 Возвращает ::vkCmdSetCoarseSampleOrderNV( commandBuffer, sampleOrderType, customSampleOrderCount, pCustomSampleOrders )
```

<a id="sym-1943884"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5093 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateAccelerationStructureNV(VkDevice device,const VkAccelerationStructureCreateInfoNV * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkAccelerationStructureNV * pAccelerationStructure) const
```

AST · строки 5093–5099

```
5098 Возвращает ::vkCreateAccelerationStructureNV( device, pCreateInfo, pAllocator, pAccelerationStructure )
```

<a id="sym-1943885"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5101 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyAccelerationStructureNV(VkDevice device,VkAccelerationStructureNV accelerationStructure,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5101–5106

```
5105 Возвращает ::vkDestroyAccelerationStructureNV( device, accelerationStructure, pAllocator )
```

<a id="sym-1943886"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5108 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureMemoryRequirementsNV(VkDevice device,const VkAccelerationStructureMemoryRequirementsInfoNV * pInfo,VkMemoryRequirements2KHR * pMemoryRequirements) const
```

AST · строки 5108–5113

```
5112 Возвращает ::vkGetAccelerationStructureMemoryRequirementsNV( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943887"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindAccelerationStructureMemoryNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5115 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkBindAccelerationStructureMemoryNV(VkDevice device,uint32_t bindInfoCount,const VkBindAccelerationStructureMemoryInfoNV * pBindInfos) const
```

AST · строки 5115–5120

```
5119 Возвращает ::vkBindAccelerationStructureMemoryNV( device, bindInfoCount, pBindInfos )
```

<a id="sym-1943888"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBuildAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5122 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBuildAccelerationStructureNV(VkCommandBuffer commandBuffer,const VkAccelerationStructureInfoNV * pInfo,VkBuffer instanceData,VkDeviceSize instanceOffset,VkBool32 update,VkAccelerationStructureNV dst,VkAccelerationStructureNV src,VkBuffer scratch,VkDeviceSize scratchOffset) const
```

AST · строки 5122–5133

```
5132 Возвращает ::vkCmdBuildAccelerationStructureNV( commandBuffer, pInfo, instanceData, instanceOffset, update, dst, src, scratch, scratchOffset )
```

<a id="sym-1943889"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyAccelerationStructureNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5135 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCopyAccelerationStructureNV(VkCommandBuffer commandBuffer,VkAccelerationStructureNV dst,VkAccelerationStructureNV src,VkCopyAccelerationStructureModeKHR mode) const
```

AST · строки 5135–5141

```
5140 Возвращает ::vkCmdCopyAccelerationStructureNV( commandBuffer, dst, src, mode )
```

<a id="sym-1943890"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdTraceRaysNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5143 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdTraceRaysNV(VkCommandBuffer commandBuffer,VkBuffer raygenShaderBindingTableBuffer,VkDeviceSize raygenShaderBindingOffset,VkBuffer missShaderBindingTableBuffer,VkDeviceSize missShaderBindingOffset,VkDeviceSize missShaderBindingStride,VkBuffer hitShaderBindingTableBuffer,VkDeviceSize hitShaderBindingOffset,VkDeviceSize hitShaderBindingStride,VkBuffer callableShaderBindingTableBuffer,VkDeviceSize callableShaderBindingOffset,VkDeviceSize callableShaderBindingStride,uint32_t width,uint32_t height,uint32_t depth) const
```

AST · строки 5143–5174

```
5159 Возвращает ::vkCmdTraceRaysNV( commandBuffer, raygenShaderBindingTableBuffer, raygenShaderBindingOffset, missShaderBindingTableBuffer, missShaderBindingOffset, missShaderBindingStride, hitShaderBindingTableBuffer, hitShaderBindingOffset, hitShaderBindingStride, callableShaderBindingTableBuffer, callableShaderBindingOffset, callableShaderBindingStride, width, height, depth )
```

<a id="sym-1943891"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRayTracingPipelinesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5176 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateRayTracingPipelinesNV(VkDevice device,VkPipelineCache pipelineCache,uint32_t createInfoCount,const VkRayTracingPipelineCreateInfoNV * pCreateInfos,const VkAllocationCallbacks * pAllocator,VkPipeline * pPipelines) const
```

AST · строки 5176–5184

```
5183 Возвращает ::vkCreateRayTracingPipelinesNV( device, pipelineCache, createInfoCount, pCreateInfos, pAllocator, pPipelines )
```

<a id="sym-1943892"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingShaderGroupHandlesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5186 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetRayTracingShaderGroupHandlesNV(VkDevice device,VkPipeline pipeline,uint32_t firstGroup,uint32_t groupCount,size_t dataSize,void * pData) const
```

AST · строки 5186–5190

```
5189 Возвращает ::vkGetRayTracingShaderGroupHandlesNV( device, pipeline, firstGroup, groupCount, dataSize, pData )
```

<a id="sym-1943893"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureHandleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5192 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetAccelerationStructureHandleNV(VkDevice device,VkAccelerationStructureNV accelerationStructure,size_t dataSize,void * pData) const
```

AST · строки 5192–5198

```
5197 Возвращает ::vkGetAccelerationStructureHandleNV( device, accelerationStructure, dataSize, pData )
```

<a id="sym-1943894"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteAccelerationStructuresPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5200 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteAccelerationStructuresPropertiesNV(VkCommandBuffer commandBuffer,uint32_t accelerationStructureCount,const VkAccelerationStructureNV * pAccelerationStructures,VkQueryType queryType,VkQueryPool queryPool,uint32_t firstQuery) const
```

AST · строки 5200–5209

```
5207 Возвращает ::vkCmdWriteAccelerationStructuresPropertiesNV( commandBuffer, accelerationStructureCount, pAccelerationStructures, queryType, queryPool, firstQuery )
```

<a id="sym-1943895"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCompileDeferredNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5211 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCompileDeferredNV(VkDevice device,VkPipeline pipeline,uint32_t shader) const
```

AST · строки 5211–5214

```
5213 Возвращает ::vkCompileDeferredNV( device, pipeline, shader )
```

<a id="sym-1943896"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDescriptorSetLayoutSupportKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5218 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDescriptorSetLayoutSupportKHR(VkDevice device,const VkDescriptorSetLayoutCreateInfo * pCreateInfo,VkDescriptorSetLayoutSupport * pSupport) const
```

AST · строки 5218–5223

```
5222 Возвращает ::vkGetDescriptorSetLayoutSupportKHR( device, pCreateInfo, pSupport )
```

<a id="sym-1943897"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5227 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndirectCountKHR(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 5227–5236

```
5235 Возвращает ::vkCmdDrawIndirectCountKHR( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943898"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirectCountKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5238 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawIndexedIndirectCountKHR(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 5238–5247

```
5246 Возвращает ::vkCmdDrawIndexedIndirectCountKHR( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943899"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryHostPointerPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5251 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetMemoryHostPointerPropertiesEXT(VkDevice device,VkExternalMemoryHandleTypeFlagBits handleType,const void * pHostPointer,VkMemoryHostPointerPropertiesEXT * pMemoryHostPointerProperties) const
```

AST · строки 5251–5257

```
5256 Возвращает ::vkGetMemoryHostPointerPropertiesEXT( device, handleType, pHostPointer, pMemoryHostPointerProperties )
```

<a id="sym-1943900"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteBufferMarkerAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5261 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteBufferMarkerAMD(VkCommandBuffer commandBuffer,VkPipelineStageFlagBits pipelineStage,VkBuffer dstBuffer,VkDeviceSize dstOffset,uint32_t marker) const
```

AST · строки 5261–5268

```
5267 Возвращает ::vkCmdWriteBufferMarkerAMD( commandBuffer, pipelineStage, dstBuffer, dstOffset, marker )
```

<a id="sym-1943901"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteBufferMarker2AMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5270 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdWriteBufferMarker2AMD(VkCommandBuffer commandBuffer,VkPipelineStageFlags2 stage,VkBuffer dstBuffer,VkDeviceSize dstOffset,uint32_t marker) const
```

AST · строки 5270–5274

```
5273 Возвращает ::vkCmdWriteBufferMarker2AMD( commandBuffer, stage, dstBuffer, dstOffset, marker )
```

<a id="sym-1943902"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5278 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT(VkPhysicalDevice physicalDevice,uint32_t * pTimeDomainCount,VkTimeDomainKHR * pTimeDomains) const
```

AST · строки 5278–5283

```
5282 Возвращает ::vkGetPhysicalDeviceCalibrateableTimeDomainsEXT( physicalDevice, pTimeDomainCount, pTimeDomains )
```

<a id="sym-1943903"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetCalibratedTimestampsEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5285 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetCalibratedTimestampsEXT(VkDevice device,uint32_t timestampCount,const VkCalibratedTimestampInfoKHR * pTimestampInfos,uint64_t * pTimestamps,uint64_t * pMaxDeviation) const
```

AST · строки 5285–5292

```
5291 Возвращает ::vkGetCalibratedTimestampsEXT( device, timestampCount, pTimestampInfos, pTimestamps, pMaxDeviation )
```

<a id="sym-1943904"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawMeshTasksNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5296 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawMeshTasksNV(VkCommandBuffer commandBuffer,uint32_t taskCount,uint32_t firstTask) const
```

AST · строки 5296–5299

```
5298 Возвращает ::vkCmdDrawMeshTasksNV( commandBuffer, taskCount, firstTask )
```

<a id="sym-1943905"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawMeshTasksIndirectNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5301 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawMeshTasksIndirectNV(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,uint32_t drawCount,uint32_t stride) const
```

AST · строки 5301–5305

```
5304 Возвращает ::vkCmdDrawMeshTasksIndirectNV( commandBuffer, buffer, offset, drawCount, stride )
```

<a id="sym-1943906"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawMeshTasksIndirectCountNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5307 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDrawMeshTasksIndirectCountNV(VkCommandBuffer commandBuffer,VkBuffer buffer,VkDeviceSize offset,VkBuffer countBuffer,VkDeviceSize countBufferOffset,uint32_t maxDrawCount,uint32_t stride) const
```

AST · строки 5307–5316

```
5315 Возвращает ::vkCmdDrawMeshTasksIndirectCountNV( commandBuffer, buffer, offset, countBuffer, countBufferOffset, maxDrawCount, stride )
```

<a id="sym-1943907"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetExclusiveScissorEnableNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5320 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetExclusiveScissorEnableNV(VkCommandBuffer commandBuffer,uint32_t firstExclusiveScissor,uint32_t exclusiveScissorCount,const VkBool32 * pExclusiveScissorEnables) const
```

AST · строки 5320–5326

```
5325 Возвращает ::vkCmdSetExclusiveScissorEnableNV( commandBuffer, firstExclusiveScissor, exclusiveScissorCount, pExclusiveScissorEnables )
```

<a id="sym-1943908"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetExclusiveScissorNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5328 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetExclusiveScissorNV(VkCommandBuffer commandBuffer,uint32_t firstExclusiveScissor,uint32_t exclusiveScissorCount,const VkRect2D * pExclusiveScissors) const
```

AST · строки 5328–5334

```
5333 Возвращает ::vkCmdSetExclusiveScissorNV( commandBuffer, firstExclusiveScissor, exclusiveScissorCount, pExclusiveScissors )
```

<a id="sym-1943909"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCheckpointNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5338 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCheckpointNV(VkCommandBuffer commandBuffer,const void * pCheckpointMarker) const
```

AST · строки 5338–5341

```
5340 Возвращает ::vkCmdSetCheckpointNV( commandBuffer, pCheckpointMarker )
```

<a id="sym-1943910"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetQueueCheckpointDataNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5343 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetQueueCheckpointDataNV(VkQueue queue,uint32_t * pCheckpointDataCount,VkCheckpointDataNV * pCheckpointData) const
```

AST · строки 5343–5346

```
5345 Возвращает ::vkGetQueueCheckpointDataNV( queue, pCheckpointDataCount, pCheckpointData )
```

<a id="sym-1943911"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetQueueCheckpointData2NV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5348 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetQueueCheckpointData2NV(VkQueue queue,uint32_t * pCheckpointDataCount,VkCheckpointData2NV * pCheckpointData) const
```

AST · строки 5348–5351

```
5350 Возвращает ::vkGetQueueCheckpointData2NV( queue, pCheckpointDataCount, pCheckpointData )
```

<a id="sym-1943912"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreCounterValueKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5355 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSemaphoreCounterValueKHR(VkDevice device,VkSemaphore semaphore,uint64_t * pValue) const
```

AST · строки 5355–5358

```
5357 Возвращает ::vkGetSemaphoreCounterValueKHR( device, semaphore, pValue )
```

<a id="sym-1943913"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitSemaphoresKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5360 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitSemaphoresKHR(VkDevice device,const VkSemaphoreWaitInfo * pWaitInfo,uint64_t timeout) const
```

AST · строки 5360–5363

```
5362 Возвращает ::vkWaitSemaphoresKHR( device, pWaitInfo, timeout )
```

<a id="sym-1943914"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSignalSemaphoreKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5365 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSignalSemaphoreKHR(VkDevice device,const VkSemaphoreSignalInfo * pSignalInfo) const
```

AST · строки 5365–5368

```
5367 Возвращает ::vkSignalSemaphoreKHR( device, pSignalInfo )
```

<a id="sym-1943915"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetSwapchainPresentTimingQueueSizeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5372 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetSwapchainPresentTimingQueueSizeEXT(VkDevice device,VkSwapchainKHR swapchain,uint32_t size) const
```

AST · строки 5372–5375

```
5374 Возвращает ::vkSetSwapchainPresentTimingQueueSizeEXT( device, swapchain, size )
```

<a id="sym-1943916"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainTimingPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5377 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainTimingPropertiesEXT(VkDevice device,VkSwapchainKHR swapchain,VkSwapchainTimingPropertiesEXT * pSwapchainTimingProperties,uint64_t * pSwapchainTimingPropertiesCounter) const
```

AST · строки 5377–5383

```
5382 Возвращает ::vkGetSwapchainTimingPropertiesEXT( device, swapchain, pSwapchainTimingProperties, pSwapchainTimingPropertiesCounter )
```

<a id="sym-1943917"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainTimeDomainPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5385 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetSwapchainTimeDomainPropertiesEXT(VkDevice device,VkSwapchainKHR swapchain,VkSwapchainTimeDomainPropertiesEXT * pSwapchainTimeDomainProperties,uint64_t * pTimeDomainsCounter) const
```

AST · строки 5385–5391

```
5390 Возвращает ::vkGetSwapchainTimeDomainPropertiesEXT( device, swapchain, pSwapchainTimeDomainProperties, pTimeDomainsCounter )
```

<a id="sym-1943918"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPastPresentationTimingEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5393 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPastPresentationTimingEXT(VkDevice device,const VkPastPresentationTimingInfoEXT * pPastPresentationTimingInfo,VkPastPresentationTimingPropertiesEXT * pPastPresentationTimingProperties) const
```

AST · строки 5393–5398

```
5397 Возвращает ::vkGetPastPresentationTimingEXT( device, pPastPresentationTimingInfo, pPastPresentationTimingProperties )
```

<a id="sym-1943919"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkInitializePerformanceApiINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5402 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkInitializePerformanceApiINTEL(VkDevice device,const VkInitializePerformanceApiInfoINTEL * pInitializeInfo) const
```

AST · строки 5402–5405

```
5404 Возвращает ::vkInitializePerformanceApiINTEL( device, pInitializeInfo )
```

<a id="sym-1943920"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUninitializePerformanceApiINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5407 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUninitializePerformanceApiINTEL(VkDevice device) const
```

AST · строки 5407–5410

```
5409 Возвращает ::vkUninitializePerformanceApiINTEL( device )
```

<a id="sym-1943921"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPerformanceMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5412 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPerformanceMarkerINTEL(VkCommandBuffer commandBuffer,const VkPerformanceMarkerInfoINTEL * pMarkerInfo) const
```

AST · строки 5412–5415

```
5414 Возвращает ::vkCmdSetPerformanceMarkerINTEL( commandBuffer, pMarkerInfo )
```

<a id="sym-1943922"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPerformanceStreamMarkerINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5417 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPerformanceStreamMarkerINTEL(VkCommandBuffer commandBuffer,const VkPerformanceStreamMarkerInfoINTEL * pMarkerInfo) const
```

AST · строки 5417–5421

```
5420 Возвращает ::vkCmdSetPerformanceStreamMarkerINTEL( commandBuffer, pMarkerInfo )
```

<a id="sym-1943923"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPerformanceOverrideINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5423 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPerformanceOverrideINTEL(VkCommandBuffer commandBuffer,const VkPerformanceOverrideInfoINTEL * pOverrideInfo) const
```

AST · строки 5423–5426

```
5425 Возвращает ::vkCmdSetPerformanceOverrideINTEL( commandBuffer, pOverrideInfo )
```

<a id="sym-1943924"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquirePerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5428 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquirePerformanceConfigurationINTEL(VkDevice device,const VkPerformanceConfigurationAcquireInfoINTEL * pAcquireInfo,VkPerformanceConfigurationINTEL * pConfiguration) const
```

AST · строки 5428–5433

```
5432 Возвращает ::vkAcquirePerformanceConfigurationINTEL( device, pAcquireInfo, pConfiguration )
```

<a id="sym-1943925"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleasePerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5435 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleasePerformanceConfigurationINTEL(VkDevice device,VkPerformanceConfigurationINTEL configuration) const
```

AST · строки 5435–5438

```
5437 Возвращает ::vkReleasePerformanceConfigurationINTEL( device, configuration )
```

<a id="sym-1943926"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueSetPerformanceConfigurationINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5440 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkQueueSetPerformanceConfigurationINTEL(VkQueue queue,VkPerformanceConfigurationINTEL configuration) const
```

AST · строки 5440–5443

```
5442 Возвращает ::vkQueueSetPerformanceConfigurationINTEL( queue, configuration )
```

<a id="sym-1943927"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPerformanceParameterINTEL

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5446 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPerformanceParameterINTEL(VkDevice device,VkPerformanceParameterTypeINTEL parameter,VkPerformanceValueINTEL * pValue) const
```

AST · строки 5446–5449

```
5448 Возвращает ::vkGetPerformanceParameterINTEL( device, parameter, pValue )
```

<a id="sym-1943928"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetLocalDimmingAMD

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5453 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetLocalDimmingAMD(VkDevice device,VkSwapchainKHR swapChain,VkBool32 localDimmingEnable) const
```

AST · строки 5453–5456

```
5455 Возвращает ::vkSetLocalDimmingAMD( device, swapChain, localDimmingEnable )
```

<a id="sym-1943929"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateImagePipeSurfaceFUCHSIA

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5461 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateImagePipeSurfaceFUCHSIA(VkInstance instance,const VkImagePipeSurfaceCreateInfoFUCHSIA * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 5461–5467

```
5466 Возвращает ::vkCreateImagePipeSurfaceFUCHSIA( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943930"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateMetalSurfaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5473 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateMetalSurfaceEXT(VkInstance instance,const VkMetalSurfaceCreateInfoEXT * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 5473–5479

```
5478 Возвращает ::vkCreateMetalSurfaceEXT( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943931"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFragmentShadingRatesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5484 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceFragmentShadingRatesKHR(VkPhysicalDevice physicalDevice,uint32_t * pFragmentShadingRateCount,VkPhysicalDeviceFragmentShadingRateKHR * pFragmentShadingRates) const
```

AST · строки 5484–5489

```
5488 Возвращает ::vkGetPhysicalDeviceFragmentShadingRatesKHR( physicalDevice, pFragmentShadingRateCount, pFragmentShadingRates )
```

<a id="sym-1943932"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetFragmentShadingRateKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5491 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetFragmentShadingRateKHR(VkCommandBuffer commandBuffer,const VkExtent2D * pFragmentSize,const VkFragmentShadingRateCombinerOpKHR combinerOps[2]) const
```

AST · строки 5491–5496

```
5495 Возвращает ::vkCmdSetFragmentShadingRateKHR( commandBuffer, pFragmentSize, combinerOps )
```

<a id="sym-1943933"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingAttachmentLocationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5500 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingAttachmentLocationsKHR(VkCommandBuffer commandBuffer,const VkRenderingAttachmentLocationInfo * pLocationInfo) const
```

AST · строки 5500–5504

```
5503 Возвращает ::vkCmdSetRenderingAttachmentLocationsKHR( commandBuffer, pLocationInfo )
```

<a id="sym-1943934"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingInputAttachmentIndicesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5506 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetRenderingInputAttachmentIndicesKHR(VkCommandBuffer commandBuffer,const VkRenderingInputAttachmentIndexInfo * pInputAttachmentIndexInfo) const
```

AST · строки 5506–5510

```
5509 Возвращает ::vkCmdSetRenderingInputAttachmentIndicesKHR( commandBuffer, pInputAttachmentIndexInfo )
```

<a id="sym-1943935"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferDeviceAddressEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5514 · function

```
VkDeviceAddress VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferDeviceAddressEXT(VkDevice device,const VkBufferDeviceAddressInfo * pInfo) const
```

AST · строки 5514–5517

```
5516 Возвращает ::vkGetBufferDeviceAddressEXT( device, pInfo )
```

<a id="sym-1943936"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceToolPropertiesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5521 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceToolPropertiesEXT(VkPhysicalDevice physicalDevice,uint32_t * pToolCount,VkPhysicalDeviceToolProperties * pToolProperties) const
```

AST · строки 5521–5526

```
5525 Возвращает ::vkGetPhysicalDeviceToolPropertiesEXT( physicalDevice, pToolCount, pToolProperties )
```

<a id="sym-1943937"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitForPresentKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5530 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkWaitForPresentKHR(VkDevice device,VkSwapchainKHR swapchain,uint64_t presentId,uint64_t timeout) const
```

AST · строки 5530–5533

```
5532 Возвращает ::vkWaitForPresentKHR( device, swapchain, presentId, timeout )
```

<a id="sym-1943938"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceCooperativeMatrixPropertiesNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5537 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceCooperativeMatrixPropertiesNV(VkPhysicalDevice physicalDevice,uint32_t * pPropertyCount,VkCooperativeMatrixPropertiesNV * pProperties) const
```

AST · строки 5537–5542

```
5541 Возвращает ::vkGetPhysicalDeviceCooperativeMatrixPropertiesNV( physicalDevice, pPropertyCount, pProperties )
```

<a id="sym-1943939"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5546 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV(VkPhysicalDevice physicalDevice,uint32_t * pCombinationCount,VkFramebufferMixedSamplesCombinationNV * pCombinations) const
```

AST · строки 5546–5550

```
5549 Возвращает ::vkGetPhysicalDeviceSupportedFramebufferMixedSamplesCombinationsNV( physicalDevice, pCombinationCount, pCombinations )
```

<a id="sym-1943940"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfacePresentModes2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5555 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceSurfacePresentModes2EXT(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceSurfaceInfo2KHR * pSurfaceInfo,uint32_t * pPresentModeCount,VkPresentModeKHR * pPresentModes) const
```

AST · строки 5555–5561

```
5560 Возвращает ::vkGetPhysicalDeviceSurfacePresentModes2EXT( physicalDevice, pSurfaceInfo, pPresentModeCount, pPresentModes )
```

<a id="sym-1943941"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireFullScreenExclusiveModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5563 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireFullScreenExclusiveModeEXT(VkDevice device,VkSwapchainKHR swapchain) const
```

AST · строки 5563–5566

```
5565 Возвращает ::vkAcquireFullScreenExclusiveModeEXT( device, swapchain )
```

<a id="sym-1943942"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseFullScreenExclusiveModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5568 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseFullScreenExclusiveModeEXT(VkDevice device,VkSwapchainKHR swapchain) const
```

AST · строки 5568–5571

```
5570 Возвращает ::vkReleaseFullScreenExclusiveModeEXT( device, swapchain )
```

<a id="sym-1943943"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupSurfacePresentModes2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5573 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceGroupSurfacePresentModes2EXT(VkDevice device,const VkPhysicalDeviceSurfaceInfo2KHR * pSurfaceInfo,VkDeviceGroupPresentModeFlagsKHR * pModes) const
```

AST · строки 5573–5578

```
5577 Возвращает ::vkGetDeviceGroupSurfacePresentModes2EXT( device, pSurfaceInfo, pModes )
```

<a id="sym-1943944"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateHeadlessSurfaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5583 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateHeadlessSurfaceEXT(VkInstance instance,const VkHeadlessSurfaceCreateInfoEXT * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkSurfaceKHR * pSurface) const
```

AST · строки 5583–5589

```
5588 Возвращает ::vkCreateHeadlessSurfaceEXT( instance, pCreateInfo, pAllocator, pSurface )
```

<a id="sym-1943945"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferDeviceAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5593 · function

```
VkDeviceAddress VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferDeviceAddressKHR(VkDevice device,const VkBufferDeviceAddressInfo * pInfo) const
```

AST · строки 5593–5596

```
5595 Возвращает ::vkGetBufferDeviceAddressKHR( device, pInfo )
```

<a id="sym-1943946"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferOpaqueCaptureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5598 · function

```
uint64_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetBufferOpaqueCaptureAddressKHR(VkDevice device,const VkBufferDeviceAddressInfo * pInfo) const
```

AST · строки 5598–5601

```
5600 Возвращает ::vkGetBufferOpaqueCaptureAddressKHR( device, pInfo )
```

<a id="sym-1943947"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceMemoryOpaqueCaptureAddressKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5603 · function

```
uint64_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeviceMemoryOpaqueCaptureAddressKHR(VkDevice device,const VkDeviceMemoryOpaqueCaptureAddressInfo * pInfo) const
```

AST · строки 5603–5606

```
5605 Возвращает ::vkGetDeviceMemoryOpaqueCaptureAddressKHR( device, pInfo )
```

<a id="sym-1943948"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetLineStippleEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5610 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetLineStippleEXT(VkCommandBuffer commandBuffer,uint32_t lineStippleFactor,uint16_t lineStipplePattern) const
```

AST · строки 5610–5613

```
5612 Возвращает ::vkCmdSetLineStippleEXT( commandBuffer, lineStippleFactor, lineStipplePattern )
```

<a id="sym-1943949"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetQueryPoolEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5617 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkResetQueryPoolEXT(VkDevice device,VkQueryPool queryPool,uint32_t firstQuery,uint32_t queryCount) const
```

AST · строки 5617–5620

```
5619 Возвращает ::vkResetQueryPoolEXT( device, queryPool, firstQuery, queryCount )
```

<a id="sym-1943950"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCullModeEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5624 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetCullModeEXT(VkCommandBuffer commandBuffer,VkCullModeFlags cullMode) const
```

AST · строки 5624–5627

```
5626 Возвращает ::vkCmdSetCullModeEXT( commandBuffer, cullMode )
```

<a id="sym-1943951"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetFrontFaceEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5629 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetFrontFaceEXT(VkCommandBuffer commandBuffer,VkFrontFace frontFace) const
```

AST · строки 5629–5632

```
5631 Возвращает ::vkCmdSetFrontFaceEXT( commandBuffer, frontFace )
```

<a id="sym-1943952"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPrimitiveTopologyEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5634 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetPrimitiveTopologyEXT(VkCommandBuffer commandBuffer,VkPrimitiveTopology primitiveTopology) const
```

AST · строки 5634–5637

```
5636 Возвращает ::vkCmdSetPrimitiveTopologyEXT( commandBuffer, primitiveTopology )
```

<a id="sym-1943953"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5639 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetViewportWithCountEXT(VkCommandBuffer commandBuffer,uint32_t viewportCount,const VkViewport * pViewports) const
```

AST · строки 5639–5642

```
5641 Возвращает ::vkCmdSetViewportWithCountEXT( commandBuffer, viewportCount, pViewports )
```

<a id="sym-1943954"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetScissorWithCountEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5644 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetScissorWithCountEXT(VkCommandBuffer commandBuffer,uint32_t scissorCount,const VkRect2D * pScissors) const
```

AST · строки 5644–5647

```
5646 Возвращает ::vkCmdSetScissorWithCountEXT( commandBuffer, scissorCount, pScissors )
```

<a id="sym-1943955"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindVertexBuffers2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5649 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindVertexBuffers2EXT(VkCommandBuffer commandBuffer,uint32_t firstBinding,uint32_t bindingCount,const VkBuffer * pBuffers,const VkDeviceSize * pOffsets,const VkDeviceSize * pSizes,const VkDeviceSize * pStrides) const
```

AST · строки 5649–5658

```
5657 Возвращает ::vkCmdBindVertexBuffers2EXT( commandBuffer, firstBinding, bindingCount, pBuffers, pOffsets, pSizes, pStrides )
```

<a id="sym-1943956"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5660 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthTestEnableEXT(VkCommandBuffer commandBuffer,VkBool32 depthTestEnable) const
```

AST · строки 5660–5663

```
5662 Возвращает ::vkCmdSetDepthTestEnableEXT( commandBuffer, depthTestEnable )
```

<a id="sym-1943957"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthWriteEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5665 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthWriteEnableEXT(VkCommandBuffer commandBuffer,VkBool32 depthWriteEnable) const
```

AST · строки 5665–5668

```
5667 Возвращает ::vkCmdSetDepthWriteEnableEXT( commandBuffer, depthWriteEnable )
```

<a id="sym-1943958"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthCompareOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5670 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthCompareOpEXT(VkCommandBuffer commandBuffer,VkCompareOp depthCompareOp) const
```

AST · строки 5670–5673

```
5672 Возвращает ::vkCmdSetDepthCompareOpEXT( commandBuffer, depthCompareOp )
```

<a id="sym-1943959"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBoundsTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5675 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBoundsTestEnableEXT(VkCommandBuffer commandBuffer,VkBool32 depthBoundsTestEnable) const
```

AST · строки 5675–5678

```
5677 Возвращает ::vkCmdSetDepthBoundsTestEnableEXT( commandBuffer, depthBoundsTestEnable )
```

<a id="sym-1943960"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilTestEnableEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5680 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilTestEnableEXT(VkCommandBuffer commandBuffer,VkBool32 stencilTestEnable) const
```

AST · строки 5680–5683

```
5682 Возвращает ::vkCmdSetStencilTestEnableEXT( commandBuffer, stencilTestEnable )
```

<a id="sym-1943961"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilOpEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5685 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetStencilOpEXT(VkCommandBuffer commandBuffer,VkStencilFaceFlags faceMask,VkStencilOp failOp,VkStencilOp passOp,VkStencilOp depthFailOp,VkCompareOp compareOp) const
```

AST · строки 5685–5693

```
5692 Возвращает ::vkCmdSetStencilOpEXT( commandBuffer, faceMask, failOp, passOp, depthFailOp, compareOp )
```

<a id="sym-1943962"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5697 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateDeferredOperationKHR(VkDevice device,const VkAllocationCallbacks * pAllocator,VkDeferredOperationKHR * pDeferredOperation) const
```

AST · строки 5697–5702

```
5701 Возвращает ::vkCreateDeferredOperationKHR( device, pAllocator, pDeferredOperation )
```

<a id="sym-1943963"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDeferredOperationKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5705 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyDeferredOperationKHR(VkDevice device,VkDeferredOperationKHR operation,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5705–5708

```
5707 Возвращает ::vkDestroyDeferredOperationKHR( device, operation, pAllocator )
```

<a id="sym-1943964"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeferredOperationMaxConcurrencyKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5710 · function

```
uint32_t VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeferredOperationMaxConcurrencyKHR(VkDevice device,VkDeferredOperationKHR operation) const
```

AST · строки 5710–5713

```
5712 Возвращает ::vkGetDeferredOperationMaxConcurrencyKHR( device, operation )
```

<a id="sym-1943965"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeferredOperationResultKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5715 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDeferredOperationResultKHR(VkDevice device,VkDeferredOperationKHR operation) const
```

AST · строки 5715–5718

```
5717 Возвращает ::vkGetDeferredOperationResultKHR( device, operation )
```

<a id="sym-1943966"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDeferredOperationJoinKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5720 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDeferredOperationJoinKHR(VkDevice device,VkDeferredOperationKHR operation) const
```

AST · строки 5720–5723

```
5722 Возвращает ::vkDeferredOperationJoinKHR( device, operation )
```

<a id="sym-1943967"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineExecutablePropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5727 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineExecutablePropertiesKHR(VkDevice device,const VkPipelineInfoKHR * pPipelineInfo,uint32_t * pExecutableCount,VkPipelineExecutablePropertiesKHR * pProperties) const
```

AST · строки 5727–5733

```
5732 Возвращает ::vkGetPipelineExecutablePropertiesKHR( device, pPipelineInfo, pExecutableCount, pProperties )
```

<a id="sym-1943968"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineExecutableStatisticsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5735 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineExecutableStatisticsKHR(VkDevice device,const VkPipelineExecutableInfoKHR * pExecutableInfo,uint32_t * pStatisticCount,VkPipelineExecutableStatisticKHR * pStatistics) const
```

AST · строки 5735–5741

```
5740 Возвращает ::vkGetPipelineExecutableStatisticsKHR( device, pExecutableInfo, pStatisticCount, pStatistics )
```

<a id="sym-1943969"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineExecutableInternalRepresentationsKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5744 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPipelineExecutableInternalRepresentationsKHR(VkDevice device,const VkPipelineExecutableInfoKHR * pExecutableInfo,uint32_t * pInternalRepresentationCount,VkPipelineExecutableInternalRepresentationKHR * pInternalRepresentations) const
```

AST · строки 5744–5750

```
5749 Возвращает ::vkGetPipelineExecutableInternalRepresentationsKHR( device, pExecutableInfo, pInternalRepresentationCount, pInternalRepresentations )
```

<a id="sym-1943970"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyMemoryToImageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5754 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyMemoryToImageEXT(VkDevice device,const VkCopyMemoryToImageInfo * pCopyMemoryToImageInfo) const
```

AST · строки 5754–5757

```
5756 Возвращает ::vkCopyMemoryToImageEXT( device, pCopyMemoryToImageInfo )
```

<a id="sym-1943971"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToMemoryEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5759 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToMemoryEXT(VkDevice device,const VkCopyImageToMemoryInfo * pCopyImageToMemoryInfo) const
```

AST · строки 5759–5762

```
5761 Возвращает ::vkCopyImageToMemoryEXT( device, pCopyImageToMemoryInfo )
```

<a id="sym-1943972"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToImageEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5764 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCopyImageToImageEXT(VkDevice device,const VkCopyImageToImageInfo * pCopyImageToImageInfo) const
```

AST · строки 5764–5767

```
5766 Возвращает ::vkCopyImageToImageEXT( device, pCopyImageToImageInfo )
```

<a id="sym-1943973"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTransitionImageLayoutEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5770 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkTransitionImageLayoutEXT(VkDevice device,uint32_t transitionCount,const VkHostImageLayoutTransitionInfo * pTransitions) const
```

AST · строки 5770–5773

```
5772 Возвращает ::vkTransitionImageLayoutEXT( device, transitionCount, pTransitions )
```

<a id="sym-1943974"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSubresourceLayout2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5775 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetImageSubresourceLayout2EXT(VkDevice device,VkImage image,const VkImageSubresource2 * pSubresource,VkSubresourceLayout2 * pLayout) const
```

AST · строки 5775–5781

```
5780 Возвращает ::vkGetImageSubresourceLayout2EXT( device, image, pSubresource, pLayout )
```

<a id="sym-1943975"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMapMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5785 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkMapMemory2KHR(VkDevice device,const VkMemoryMapInfo * pMemoryMapInfo,void ** ppData) const
```

AST · строки 5785–5788

```
5787 Возвращает ::vkMapMemory2KHR( device, pMemoryMapInfo, ppData )
```

<a id="sym-1943976"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnmapMemory2KHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5790 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkUnmapMemory2KHR(VkDevice device,const VkMemoryUnmapInfo * pMemoryUnmapInfo) const
```

AST · строки 5790–5793

```
5792 Возвращает ::vkUnmapMemory2KHR( device, pMemoryUnmapInfo )
```

<a id="sym-1943977"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseSwapchainImagesEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5797 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkReleaseSwapchainImagesEXT(VkDevice device,const VkReleaseSwapchainImagesInfoKHR * pReleaseInfo) const
```

AST · строки 5797–5800

```
5799 Возвращает ::vkReleaseSwapchainImagesEXT( device, pReleaseInfo )
```

<a id="sym-1943978"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetGeneratedCommandsMemoryRequirementsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5804 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetGeneratedCommandsMemoryRequirementsNV(VkDevice device,const VkGeneratedCommandsMemoryRequirementsInfoNV * pInfo,VkMemoryRequirements2 * pMemoryRequirements) const
```

AST · строки 5804–5809

```
5808 Возвращает ::vkGetGeneratedCommandsMemoryRequirementsNV( device, pInfo, pMemoryRequirements )
```

<a id="sym-1943979"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPreprocessGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5811 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdPreprocessGeneratedCommandsNV(VkCommandBuffer commandBuffer,const VkGeneratedCommandsInfoNV * pGeneratedCommandsInfo) const
```

AST · строки 5811–5815

```
5814 Возвращает ::vkCmdPreprocessGeneratedCommandsNV( commandBuffer, pGeneratedCommandsInfo )
```

<a id="sym-1943980"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdExecuteGeneratedCommandsNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5817 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdExecuteGeneratedCommandsNV(VkCommandBuffer commandBuffer,VkBool32 isPreprocessed,const VkGeneratedCommandsInfoNV * pGeneratedCommandsInfo) const
```

AST · строки 5817–5822

```
5821 Возвращает ::vkCmdExecuteGeneratedCommandsNV( commandBuffer, isPreprocessed, pGeneratedCommandsInfo )
```

<a id="sym-1943981"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindPipelineShaderGroupNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5824 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdBindPipelineShaderGroupNV(VkCommandBuffer commandBuffer,VkPipelineBindPoint pipelineBindPoint,VkPipeline pipeline,uint32_t groupIndex) const
```

AST · строки 5824–5830

```
5829 Возвращает ::vkCmdBindPipelineShaderGroupNV( commandBuffer, pipelineBindPoint, pipeline, groupIndex )
```

<a id="sym-1943982"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateIndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5832 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateIndirectCommandsLayoutNV(VkDevice device,const VkIndirectCommandsLayoutCreateInfoNV * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkIndirectCommandsLayoutNV * pIndirectCommandsLayout) const
```

AST · строки 5832–5838

```
5837 Возвращает ::vkCreateIndirectCommandsLayoutNV( device, pCreateInfo, pAllocator, pIndirectCommandsLayout )
```

<a id="sym-1943983"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyIndirectCommandsLayoutNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5840 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyIndirectCommandsLayoutNV(VkDevice device,VkIndirectCommandsLayoutNV indirectCommandsLayout,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5840–5845

```
5844 Возвращает ::vkDestroyIndirectCommandsLayoutNV( device, indirectCommandsLayout, pAllocator )
```

<a id="sym-1943984"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBias2EXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5849 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdSetDepthBias2EXT(VkCommandBuffer commandBuffer,const VkDepthBiasInfoEXT * pDepthBiasInfo) const
```

AST · строки 5849–5852

```
5851 Возвращает ::vkCmdSetDepthBias2EXT( commandBuffer, pDepthBiasInfo )
```

<a id="sym-1943985"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireDrmDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5856 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkAcquireDrmDisplayEXT(VkPhysicalDevice physicalDevice,int32_t drmFd,VkDisplayKHR display) const
```

AST · строки 5856–5859

```
5858 Возвращает ::vkAcquireDrmDisplayEXT( physicalDevice, drmFd, display )
```

<a id="sym-1943986"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDrmDisplayEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5861 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetDrmDisplayEXT(VkPhysicalDevice physicalDevice,int32_t drmFd,uint32_t connectorId,VkDisplayKHR * display) const
```

AST · строки 5861–5864

```
5863 Возвращает ::vkGetDrmDisplayEXT( physicalDevice, drmFd, connectorId, display )
```

<a id="sym-1943987"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePrivateDataSlotEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5868 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreatePrivateDataSlotEXT(VkDevice device,const VkPrivateDataSlotCreateInfo * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkPrivateDataSlot * pPrivateDataSlot) const
```

AST · строки 5868–5874

```
5873 Возвращает ::vkCreatePrivateDataSlotEXT( device, pCreateInfo, pAllocator, pPrivateDataSlot )
```

<a id="sym-1943988"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPrivateDataSlotEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5876 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyPrivateDataSlotEXT(VkDevice device,VkPrivateDataSlot privateDataSlot,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5876–5879

```
5878 Возвращает ::vkDestroyPrivateDataSlotEXT( device, privateDataSlot, pAllocator )
```

<a id="sym-1943989"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetPrivateDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5881 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkSetPrivateDataEXT(VkDevice device,VkObjectType objectType,uint64_t objectHandle,VkPrivateDataSlot privateDataSlot,uint64_t data) const
```

AST · строки 5881–5885

```
5884 Возвращает ::vkSetPrivateDataEXT( device, objectType, objectHandle, privateDataSlot, data )
```

<a id="sym-1943990"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPrivateDataEXT

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5887 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPrivateDataEXT(VkDevice device,VkObjectType objectType,uint64_t objectHandle,VkPrivateDataSlot privateDataSlot,uint64_t * pData) const
```

AST · строки 5887–5891

```
5890 Возвращает ::vkGetPrivateDataEXT( device, objectType, objectHandle, privateDataSlot, pData )
```

<a id="sym-1943991"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5896 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR(VkPhysicalDevice physicalDevice,const VkPhysicalDeviceVideoEncodeQualityLevelInfoKHR * pQualityLevelInfo,VkVideoEncodeQualityLevelPropertiesKHR * pQualityLevelProperties) const
```

AST · строки 5896–5901

```
5900 Возвращает ::vkGetPhysicalDeviceVideoEncodeQualityLevelPropertiesKHR( physicalDevice, pQualityLevelInfo, pQualityLevelProperties )
```

<a id="sym-1943992"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetEncodedVideoSessionParametersKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5903 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetEncodedVideoSessionParametersKHR(VkDevice device,const VkVideoEncodeSessionParametersGetInfoKHR * pVideoSessionParametersInfo,VkVideoEncodeSessionParametersFeedbackInfoKHR * pFeedbackInfo,size_t * pDataSize,void * pData) const
```

AST · строки 5903–5910

```
5909 Возвращает ::vkGetEncodedVideoSessionParametersKHR( device, pVideoSessionParametersInfo, pFeedbackInfo, pDataSize, pData )
```

<a id="sym-1943993"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEncodeVideoKHR

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5912 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdEncodeVideoKHR(VkCommandBuffer commandBuffer,const VkVideoEncodeInfoKHR * pEncodeInfo) const
```

AST · строки 5912–5915

```
5914 Возвращает ::vkCmdEncodeVideoKHR( commandBuffer, pEncodeInfo )
```

<a id="sym-1943994"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5920 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCudaModuleNV(VkDevice device,const VkCudaModuleCreateInfoNV * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkCudaModuleNV * pModule) const
```

AST · строки 5920–5926

```
5925 Возвращает ::vkCreateCudaModuleNV( device, pCreateInfo, pAllocator, pModule )
```

<a id="sym-1943995"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetCudaModuleCacheNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5928 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkGetCudaModuleCacheNV(VkDevice device,VkCudaModuleNV module,size_t * pCacheSize,void * pCacheData) const
```

AST · строки 5928–5931

```
5930 Возвращает ::vkGetCudaModuleCacheNV( device, module, pCacheSize, pCacheData )
```

<a id="sym-1943996"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5933 · function

```
VkResult VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCreateCudaFunctionNV(VkDevice device,const VkCudaFunctionCreateInfoNV * pCreateInfo,const VkAllocationCallbacks * pAllocator,VkCudaFunctionNV * pFunction) const
```

AST · строки 5933–5939

```
5938 Возвращает ::vkCreateCudaFunctionNV( device, pCreateInfo, pAllocator, pFunction )
```

<a id="sym-1943997"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCudaModuleNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5941 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCudaModuleNV(VkDevice device,VkCudaModuleNV module,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5941–5944

```
5943 Возвращает ::vkDestroyCudaModuleNV( device, module, pAllocator )
```

<a id="sym-1943998"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCudaFunctionNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5946 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkDestroyCudaFunctionNV(VkDevice device,VkCudaFunctionNV function,const VkAllocationCallbacks * pAllocator) const
```

AST · строки 5946–5949

```
5948 Возвращает ::vkDestroyCudaFunctionNV( device, function, pAllocator )
```

<a id="sym-1943999"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCudaLaunchKernelNV

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5951 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdCudaLaunchKernelNV(VkCommandBuffer commandBuffer,const VkCudaLaunchInfoNV * pLaunchInfo) const
```

AST · строки 5951–5954

```
5953 Возвращает ::vkCmdCudaLaunchKernelNV( commandBuffer, pLaunchInfo )
```

<a id="sym-1944000"></a>

## VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchTileQCOM

Source/ThirdParty/Vulkan/Include/vulkan/vulkan.hpp, строка 5959 · function

```
void VULKAN_HPP_NAMESPACE::detail::DispatchLoaderStatic::vkCmdDispatchTileQCOM(VkCommandBuffer commandBuffer,const VkDispatchTileInfoQCOM * pDispatchTileInfo) const
```

AST · строки 5959–5962

```
5961 Возвращает ::vkCmdDispatchTileQCOM( commandBuffer, pDispatchTileInfo )
```

