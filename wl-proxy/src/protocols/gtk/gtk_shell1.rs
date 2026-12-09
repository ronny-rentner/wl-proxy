//! gtk specific extensions
//!
//! gtk_shell is a protocol extension providing additional features for
//! clients implementing it.

use crate::protocol_helpers::prelude::*;
use super::super::all_types::*;

/// A gtk_shell1 object.
///
/// See the documentation of [the module][self] for the interface description.
pub struct GtkShell1 {
    core: ObjectCore,
    handler: HandlerHolder<dyn GtkShell1Handler>,
}

struct DefaultHandler;

impl GtkShell1Handler for DefaultHandler { }

impl ConcreteObject for GtkShell1 {
    const XML_VERSION: u32 = 5;
    const INTERFACE: ObjectInterface = ObjectInterface::GtkShell1;
    const INTERFACE_NAME: &str = "gtk_shell1";
}

impl GtkShell1 {
    /// Sets a new handler.
    pub fn set_handler(&self, handler: impl GtkShell1Handler) {
        self.set_boxed_handler(Box::new(handler));
    }

    /// Sets a new, already boxed handler.
    pub fn set_boxed_handler(&self, handler: Box<dyn GtkShell1Handler>) {
        if self.core.state.destroyed.get() {
            return;
        }
        self.handler.set(Some(handler));
    }
}

impl Debug for GtkShell1 {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        f.debug_struct("GtkShell1")
            .field("server_obj_id", &self.core.server_obj_id.get())
            .field("client_id", &self.core.client_id.get())
            .field("client_obj_id", &self.core.client_obj_id.get())
            .finish()
    }
}

impl GtkShell1 {
    /// Since when the capabilities message is available.
    pub const MSG__CAPABILITIES__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `capabilities`:
    #[inline]
    pub fn try_send_capabilities(
        &self,
        capabilities: u32,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            capabilities,
        );
        let core = self.core();
        let client_ref = core.client.borrow();
        let Some(client) = &*client_ref else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoClient));
        };
        let id = core.client_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, client_id: u64, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} <= gtk_shell1#{}.capabilities(capabilities: {})\n", client_id, id, arg0);
                state.log(args);
            }
            log(&self.core.state, client.endpoint.id, id, arg0);
        }
        let endpoint = &client.endpoint;
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, Some(client));
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            0,
            arg0,
        ]);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `capabilities`:
    #[inline]
    pub fn send_capabilities(
        &self,
        capabilities: u32,
    ) {
        let res = self.try_send_capabilities(
            capabilities,
        );
        if let Err(e) = res {
            log_send("gtk_shell1.capabilities", &e);
        }
    }

    /// Since when the get_gtk_surface message is available.
    pub const MSG__GET_GTK_SURFACE__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `gtk_surface`:
    /// - `surface`:
    #[inline]
    pub fn try_send_get_gtk_surface(
        &self,
        gtk_surface: &Rc<GtkSurface1>,
        surface: &Rc<WlSurface>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
            arg1,
        ) = (
            gtk_surface,
            surface,
        );
        let arg0_obj = arg0;
        let arg0 = arg0_obj.core();
        let arg1 = arg1.core();
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        let arg1_id = match arg1.server_obj_id.get() {
            None => return Err(ObjectError(ObjectErrorKind::ArgNoServerId("surface"))),
            Some(id) => id,
        };
        arg0.generate_server_id(arg0_obj.clone())
            .map_err(|e| ObjectError(ObjectErrorKind::GenerateServerId("gtk_surface", e)))?;
        let arg0_id = arg0.server_obj_id.get().unwrap_or(0);
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32, arg1: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_shell1#{}.get_gtk_surface(gtk_surface: gtk_surface1#{}, surface: wl_surface#{})\n", id, arg0, arg1);
                state.log(args);
            }
            log(&self.core.state, id, arg0_id, arg1_id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            0,
            arg0_id,
            arg1_id,
        ]);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `gtk_surface`:
    /// - `surface`:
    #[inline]
    pub fn send_get_gtk_surface(
        &self,
        gtk_surface: &Rc<GtkSurface1>,
        surface: &Rc<WlSurface>,
    ) {
        let res = self.try_send_get_gtk_surface(
            gtk_surface,
            surface,
        );
        if let Err(e) = res {
            log_send("gtk_shell1.get_gtk_surface", &e);
        }
    }

    /// # Arguments
    ///
    /// - `surface`:
    #[inline]
    pub fn new_try_send_get_gtk_surface(
        &self,
        surface: &Rc<WlSurface>,
    ) -> Result<Rc<GtkSurface1>, ObjectError> {
        let gtk_surface = self.core.create_child();
        self.try_send_get_gtk_surface(
            &gtk_surface,
            surface,
        )?;
        Ok(gtk_surface)
    }

    /// # Arguments
    ///
    /// - `surface`:
    #[inline]
    pub fn new_send_get_gtk_surface(
        &self,
        surface: &Rc<WlSurface>,
    ) -> Rc<GtkSurface1> {
        let gtk_surface = self.core.create_child();
        self.send_get_gtk_surface(
            &gtk_surface,
            surface,
        );
        gtk_surface
    }

    /// Since when the set_startup_id message is available.
    pub const MSG__SET_STARTUP_ID__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    pub fn try_send_set_startup_id(
        &self,
        startup_id: Option<&str>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            startup_id,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: Option<&str>) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_shell1#{}.set_startup_id(startup_id: {:?})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            1,
        ]);
        if let Some(arg0) = arg0 {
            fmt.string(arg0);
        } else {
            fmt.words([0]);
        }
        Ok(())
    }

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    pub fn send_set_startup_id(
        &self,
        startup_id: Option<&str>,
    ) {
        let res = self.try_send_set_startup_id(
            startup_id,
        );
        if let Err(e) = res {
            log_send("gtk_shell1.set_startup_id", &e);
        }
    }

    /// Since when the system_bell message is available.
    pub const MSG__SYSTEM_BELL__SINCE: u32 = 1;

    /// # Arguments
    ///
    /// - `surface`:
    #[inline]
    pub fn try_send_system_bell(
        &self,
        surface: Option<&Rc<GtkSurface1>>,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            surface,
        );
        let arg0 = arg0.map(|a| a.core());
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        let arg0_id = match arg0 {
            None => 0,
            Some(arg0) => match arg0.server_obj_id.get() {
                None => return Err(ObjectError(ObjectErrorKind::ArgNoServerId("surface"))),
                Some(id) => id,
            },
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: u32) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_shell1#{}.system_bell(surface: gtk_surface1#{})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0_id);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            2,
            arg0_id,
        ]);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `surface`:
    #[inline]
    pub fn send_system_bell(
        &self,
        surface: Option<&Rc<GtkSurface1>>,
    ) {
        let res = self.try_send_system_bell(
            surface,
        );
        if let Err(e) = res {
            log_send("gtk_shell1.system_bell", &e);
        }
    }

    /// Since when the notify_launch message is available.
    pub const MSG__NOTIFY_LAUNCH__SINCE: u32 = 3;

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    pub fn try_send_notify_launch(
        &self,
        startup_id: &str,
    ) -> Result<(), ObjectError> {
        let (
            arg0,
        ) = (
            startup_id,
        );
        let core = self.core();
        let Some(id) = core.server_obj_id.get() else {
            return Err(ObjectError(ObjectErrorKind::ReceiverNoServerId));
        };
        #[cfg(feature = "logging")]
        if self.core.state.log {
            #[cold]
            fn log(state: &State, id: u32, arg0: &str) {
                let (millis, micros) = time_since_epoch();
                let prefix = &state.log_prefix;
                let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      <= gtk_shell1#{}.notify_launch(startup_id: {:?})\n", id, arg0);
                state.log(args);
            }
            log(&self.core.state, id, arg0);
        }
        let Some(endpoint) = &self.core.state.server else {
            return Ok(());
        };
        if !endpoint.flush_queued.replace(true) {
            self.core.state.add_flushable_endpoint(endpoint, None);
        }
        let mut outgoing_ref = endpoint.outgoing.borrow_mut();
        let outgoing = &mut *outgoing_ref;
        let mut fmt = outgoing.formatter();
        fmt.words([
            id,
            3,
        ]);
        fmt.string(arg0);
        Ok(())
    }

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    pub fn send_notify_launch(
        &self,
        startup_id: &str,
    ) {
        let res = self.try_send_notify_launch(
            startup_id,
        );
        if let Err(e) = res {
            log_send("gtk_shell1.notify_launch", &e);
        }
    }
}

/// A message handler for [`GtkShell1`] proxies.
pub trait GtkShell1Handler: Any {
    /// Event handler for wl_display.delete_id messages deleting the ID of this object.
    ///
    /// The default handler forwards the event to the client, if any.
    #[inline]
    fn delete_id(&mut self, slf: &Rc<GtkShell1>) {
        slf.core.delete_id();
    }

    /// # Arguments
    ///
    /// - `capabilities`:
    #[inline]
    fn handle_capabilities(
        &mut self,
        slf: &Rc<GtkShell1>,
        capabilities: u32,
    ) {
        if !slf.core.forward_to_client.get() {
            return;
        }
        let res = slf.try_send_capabilities(
            capabilities,
        );
        if let Err(e) = res {
            log_forward("gtk_shell1.capabilities", &e);
        }
    }

    /// # Arguments
    ///
    /// - `gtk_surface`:
    /// - `surface`:
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_get_gtk_surface(
        &mut self,
        slf: &Rc<GtkShell1>,
        gtk_surface: &Rc<GtkSurface1>,
        surface: &Rc<WlSurface>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_get_gtk_surface(
            gtk_surface,
            surface,
        );
        if let Err(e) = res {
            log_forward("gtk_shell1.get_gtk_surface", &e);
        }
    }

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    fn handle_set_startup_id(
        &mut self,
        slf: &Rc<GtkShell1>,
        startup_id: Option<&str>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_set_startup_id(
            startup_id,
        );
        if let Err(e) = res {
            log_forward("gtk_shell1.set_startup_id", &e);
        }
    }

    /// # Arguments
    ///
    /// - `surface`:
    ///
    /// All borrowed proxies passed to this function are guaranteed to be
    /// immutable and non-null.
    #[inline]
    fn handle_system_bell(
        &mut self,
        slf: &Rc<GtkShell1>,
        surface: Option<&Rc<GtkSurface1>>,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_system_bell(
            surface,
        );
        if let Err(e) = res {
            log_forward("gtk_shell1.system_bell", &e);
        }
    }

    /// # Arguments
    ///
    /// - `startup_id`:
    #[inline]
    fn handle_notify_launch(
        &mut self,
        slf: &Rc<GtkShell1>,
        startup_id: &str,
    ) {
        if !slf.core.forward_to_server.get() {
            return;
        }
        let res = slf.try_send_notify_launch(
            startup_id,
        );
        if let Err(e) = res {
            log_forward("gtk_shell1.notify_launch", &e);
        }
    }
}

impl ObjectPrivate for GtkShell1 {
    fn new(state: &Rc<State>, version: u32) -> Rc<Self> {
        Rc::<Self>::new_cyclic(|slf| Self {
            core: ObjectCore::new(state, slf.clone(), ObjectInterface::GtkShell1, version),
            handler: Default::default(),
        })
    }

    fn delete_id(self: Rc<Self>) -> Result<(), (ObjectError, Rc<dyn Object>)> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err((ObjectError(ObjectErrorKind::HandlerBorrowed), self));
        };
        if let Some(handler) = &mut *handler {
            handler.delete_id(&self);
        } else {
            self.core.delete_id();
        }
        Ok(())
    }

    fn handle_request(self: Rc<Self>, client: &Rc<Client>, msg: &[u32], fds: &mut VecDeque<Rc<OwnedFd>>) -> Result<(), ObjectError> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err(ObjectError(ObjectErrorKind::HandlerBorrowed));
        };
        let handler = &mut *handler;
        match msg[1] & 0xffff {
            0 => {
                let [
                    arg0,
                    arg1,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 16)));
                };
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32, arg1: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_shell1#{}.get_gtk_surface(gtk_surface: gtk_surface1#{}, surface: wl_surface#{})\n", client_id, id, arg0, arg1);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0, arg1);
                }
                let arg0_id = arg0;
                let arg0 = GtkSurface1::new(&self.core.state, self.core.version);
                arg0.core().set_client_id(client, arg0_id, arg0.clone())
                    .map_err(|e| ObjectError(ObjectErrorKind::SetClientId(arg0_id, "gtk_surface", e)))?;
                let arg1_id = arg1;
                let Some(arg1) = client.endpoint.lookup(arg1_id) else {
                    return Err(ObjectError(ObjectErrorKind::NoClientObject(client.endpoint.id, arg1_id)));
                };
                let Ok(arg1) = (arg1 as Rc<dyn Any>).downcast::<WlSurface>() else {
                    let o = client.endpoint.lookup(arg1_id).unwrap();
                    return Err(ObjectError(ObjectErrorKind::WrongObjectType("surface", o.core().interface, ObjectInterface::WlSurface)));
                };
                let arg0 = &arg0;
                let arg1 = &arg1;
                if let Some(handler) = handler {
                    (**handler).handle_get_gtk_surface(&self, arg0, arg1);
                } else {
                    DefaultHandler.handle_get_gtk_surface(&self, arg0, arg1);
                }
            }
            1 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NullableString>(msg, offset, "startup_id")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: Option<&str>) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_shell1#{}.set_startup_id(startup_id: {:?})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_set_startup_id(&self, arg0);
                } else {
                    DefaultHandler.handle_set_startup_id(&self, arg0);
                }
            }
            2 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_shell1#{}.system_bell(surface: gtk_surface1#{})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                let arg0 = if arg0 == 0 {
                    None
                } else {
                    let arg0_id = arg0;
                    let Some(arg0) = client.endpoint.lookup(arg0_id) else {
                        return Err(ObjectError(ObjectErrorKind::NoClientObject(client.endpoint.id, arg0_id)));
                    };
                    let Ok(arg0) = (arg0 as Rc<dyn Any>).downcast::<GtkSurface1>() else {
                        let o = client.endpoint.lookup(arg0_id).unwrap();
                        return Err(ObjectError(ObjectErrorKind::WrongObjectType("surface", o.core().interface, ObjectInterface::GtkSurface1)));
                    };
                    Some(arg0)
                };
                let arg0 = arg0.as_ref();
                if let Some(handler) = handler {
                    (**handler).handle_system_bell(&self, arg0);
                } else {
                    DefaultHandler.handle_system_bell(&self, arg0);
                }
            }
            3 => {
                let mut offset = 2;
                let arg0;
                (arg0, offset) = parse_string::<NonNullString>(msg, offset, "startup_id")?;
                if offset != msg.len() {
                    return Err(ObjectError(ObjectErrorKind::TrailingBytes));
                }
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, client_id: u64, id: u32, arg0: &str) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}client#{:<4} -> gtk_shell1#{}.notify_launch(startup_id: {:?})\n", client_id, id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, client.endpoint.id, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_notify_launch(&self, arg0);
                } else {
                    DefaultHandler.handle_notify_launch(&self, arg0);
                }
            }
            n => {
                let _ = client;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
        Ok(())
    }

    fn handle_event(self: Rc<Self>, server: &Endpoint, msg: &[u32], fds: &mut VecDeque<Rc<OwnedFd>>) -> Result<(), ObjectError> {
        let Some(mut handler) = self.handler.try_borrow_mut() else {
            return Err(ObjectError(ObjectErrorKind::HandlerBorrowed));
        };
        let handler = &mut *handler;
        match msg[1] & 0xffff {
            0 => {
                let [
                    arg0,
                ] = msg[2..] else {
                    return Err(ObjectError(ObjectErrorKind::WrongMessageSize(msg.len() as u32 * 4, 12)));
                };
                #[cfg(feature = "logging")]
                if self.core.state.log {
                    #[cold]
                    fn log(state: &State, id: u32, arg0: u32) {
                        let (millis, micros) = time_since_epoch();
                        let prefix = &state.log_prefix;
                        let args = format_args!("[{millis:7}.{micros:03}] {prefix}server      -> gtk_shell1#{}.capabilities(capabilities: {})\n", id, arg0);
                        state.log(args);
                    }
                    log(&self.core.state, msg[0], arg0);
                }
                if let Some(handler) = handler {
                    (**handler).handle_capabilities(&self, arg0);
                } else {
                    DefaultHandler.handle_capabilities(&self, arg0);
                }
            }
            n => {
                let _ = server;
                let _ = msg;
                let _ = fds;
                let _ = handler;
                return Err(ObjectError(ObjectErrorKind::UnknownMessageId(n)));
            }
        }
        Ok(())
    }

    fn get_request_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "get_gtk_surface",
            1 => "set_startup_id",
            2 => "system_bell",
            3 => "notify_launch",
            _ => return None,
        };
        Some(name)
    }

    fn get_event_name(&self, id: u32) -> Option<&'static str> {
        let name = match id {
            0 => "capabilities",
            _ => return None,
        };
        Some(name)
    }

    fn create_zombie(&self) -> Rc<dyn Object> {
        let slf = Self::new(&self.core.state, self.core.version);
        slf.core.make_zombie();
        slf
    }
}

impl Object for GtkShell1 {
    fn core(&self) -> &ObjectCore {
        &self.core
    }

    fn unset_handler(&self) {
        self.handler.set(None);
    }

    fn get_handler_any_ref(&self) -> Result<HandlerRef<'_, dyn Any>, HandlerAccessError> {
        let borrowed = self.handler.try_borrow().ok_or(HandlerAccessError::AlreadyBorrowed)?;
        if borrowed.is_none() {
            return Err(HandlerAccessError::NoHandler);
        }
        Ok(HandlerRef::map(borrowed, |handler| &**handler.as_ref().unwrap() as &dyn Any))
    }

    fn get_handler_any_mut(&self) -> Result<HandlerMut<'_, dyn Any>, HandlerAccessError> {
        let borrowed = self.handler.try_borrow_mut().ok_or(HandlerAccessError::AlreadyBorrowed)?;
        if borrowed.is_none() {
            return Err(HandlerAccessError::NoHandler);
        }
        Ok(HandlerMut::map(borrowed, |handler| &mut **handler.as_mut().unwrap() as &mut dyn Any))
    }
}

impl GtkShell1 {
    /// Since when the capability.global_app_menu enum variant is available.
    pub const ENM__CAPABILITY_GLOBAL_APP_MENU__SINCE: u32 = 1;
    /// Since when the capability.global_menu_bar enum variant is available.
    pub const ENM__CAPABILITY_GLOBAL_MENU_BAR__SINCE: u32 = 1;
    /// Since when the capability.desktop_icons enum variant is available.
    pub const ENM__CAPABILITY_DESKTOP_ICONS__SINCE: u32 = 1;
}

#[derive(Copy, Clone, Eq, PartialEq, Ord, PartialOrd, Hash)]
pub struct GtkShell1Capability(pub u32);

impl GtkShell1Capability {
    pub const GLOBAL_APP_MENU: Self = Self(1);

    pub const GLOBAL_MENU_BAR: Self = Self(2);

    pub const DESKTOP_ICONS: Self = Self(3);
}

impl Debug for GtkShell1Capability {
    fn fmt(&self, f: &mut Formatter<'_>) -> std::fmt::Result {
        let name = match *self {
            Self::GLOBAL_APP_MENU => "GLOBAL_APP_MENU",
            Self::GLOBAL_MENU_BAR => "GLOBAL_MENU_BAR",
            Self::DESKTOP_ICONS => "DESKTOP_ICONS",
            _ => return Debug::fmt(&self.0, f),
        };
        f.write_str(name)
    }
}
