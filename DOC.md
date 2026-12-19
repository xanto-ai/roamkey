# General Software Architecture

## Events

Each instance of mousehop can emit and receive events, where
an event is either a mouse or keyboard event for now.

The general Architecture is shown in the following flow chart:
```mermaid
graph TD
    A[Wayland Backend] -->|WaylandEvent| D{Input}
    B[X11 Backend] -->|X11Event| D{Input}
    C[Windows Backend] -->|WindowsEvent| D{Input}
    D -->|Abstract Event| E[Emitter]
    E -->|Udp Event| F[Receiver]
    F -->|Abstract Event| G{Dispatcher}
    G -->|Wayland Event| H[Wayland Backend]
    G -->|X11 Event| I[X11 Backend]
    G -->|Windows Event| J[Windows Backend]
```

### Input
The input component is responsible for translating inputs from a given backend
to a standardized format and passing them to the event emitter.

#### macOS 上用远程软件接管本机

跨屏后，远程软件向这台 Mac 注入键鼠事件时，Mousehop 会把识别出的首个事件留在本机，
显示光标，并通过 `AutoRelease` 结束转发、通知对端释放按键。远程指针触边时仍留在本机。
用实体鼠标再次跨屏即可恢复转发。

Mousehop 根据 macOS 提供的事件来源判断，无需配置软件名单。其他进程注入的事件和
未提供进程号的私有事件源都会触发接管，因此自动化工具模拟的输入也会留在本机。
Mousehop 自身回放的鼠标移动仍可触发跨屏返回。

如果远程软件通过虚拟 HID 模拟实体设备，系统可能只提供与本地键鼠相同的来源信息。
这时可先使用 Mousehop 的释放快捷键，默认同时按左 Control、左 Shift、左 Command 和左 Option。

双机复测时，两端各打开一个可编辑的文本窗口，分别用不同远程软件重复以下步骤。

1. 从甲机跨到乙机，不移回。远程控制甲机，单击定位、按住拖选、松开后再移动。
   甲机应停止拖选，乙机的插入点和选区应保持不变。甲机日志应出现一次“外部输入接管本机”。
2. 再次跨屏，先用远程键盘输入文字，再滚动页面并将指针移到边缘。
   确认只有甲机响应。用实体鼠标从两端分别跨屏、输入文字并移回。
3. 在跨屏转发期间按住 Shift 或鼠标左键，断开连接后松开，重新连接。
   检查两端都能正常单击、输入小写字母和再次跨屏。

### Emitter
The event emitter serializes events and sends them over the network
to the correct client.

### Receiver
The receiver receives events over the network and deserializes them into
the standardized event format.

### Dispatcher
The dispatcher component takes events from the event receiver and passes them
to the correct backend corresponding to the type of client.


## Requests

// TODO this currently works differently

Aside from events, requests can be sent via a simple protocol.
For this, a simple tcp server is listening on the same port as the udp
event receiver and accepts requests for connecting to a device or to
request the keymap of a device.

```mermaid
sequenceDiagram
    Alice->>+Bob: Request Connection (secret)
    Bob-->>-Alice: Ack (Keyboard Layout)
```

## Problems
The general Idea is to have a bidirectional connection by default, meaning
any connected device can not only receive events but also send events back.

This way when connecting e.g. a PC to a Laptop, either device can be used
to control the other.

It needs to be ensured, that whenever a device is controlled the controlled
device does not transmit the events back to the original sender.
Otherwise events are multiplied and either one of the instances crashes.

To keep the implementation of input backends simple this needs to be handled
on the server level.

## Device State - Active and Inactive
To solve this problem, each device can be in exactly two states:

Either events are sent or received.

This ensures that
- a) Events can never result in a feedback loop.
- b) As soon as a virtual input enters another client, mousehop will stop receiving events,
which ensures clients can only be controlled directly and not indirectly through other clients.

