/*
 * This Source Code Form is subject to the terms of the Mozilla Public
 * License, v. 2.0. If a copy of the MPL was not distributed with this
 * file, You can obtain one at https://mozilla.org/MPL/2.0/.
 */
//! `NSCalendar` and `NSDateComponents`.

use super::{NSInteger, NSTimeInterval, NSUInteger};
use crate::frameworks::core_foundation::time::CFAbsoluteTimeGetGregorianDate;
use crate::objc::{
    autorelease, id, msg, nil, objc_classes, ClassExports, HostObject, NSZonePtr,
    TrivialHostObject,
};

#[derive(Default)]
struct NSDateComponentsHostObject {
    year: NSInteger,
    month: NSInteger,
    day: NSInteger,
    hour: NSInteger,
    minute: NSInteger,
    second: NSInteger,
}
impl HostObject for NSDateComponentsHostObject {}

pub const CLASSES: ClassExports = objc_classes! {

(env, this, _cmd);

@implementation NSCalendar: NSObject

+ (id)currentCalendar {
    let host_object = Box::new(TrivialHostObject);
    let new = env.objc.alloc_object(this, host_object, &mut env.mem);
    autorelease(env, new)
}

+ (id)autoupdatingCurrentCalendar {
    msg![env; this currentCalendar]
}

- (id)components:(NSUInteger)_unit_flags fromDate:(id)date {
    if date.is_null() {
        return nil;
    }
    let at: NSTimeInterval = msg![env; date timeIntervalSinceReferenceDate];
    let g = CFAbsoluteTimeGetGregorianDate(env, at, nil);
    let host_object = Box::new(NSDateComponentsHostObject {
        year: g.year as NSInteger,
        month: g.month as NSInteger,
        day: g.day as NSInteger,
        hour: g.hours as NSInteger,
        minute: g.minutes as NSInteger,
        second: g.seconds as NSInteger,
    });
    let cls = env.objc.get_known_class("NSDateComponents", &mut env.mem);
    let new = env.objc.alloc_object(cls, host_object, &mut env.mem);
    autorelease(env, new)
}

@end

@implementation NSDateComponents: NSObject

+ (id)allocWithZone:(NSZonePtr)_zone {
    let host_object = Box::<NSDateComponentsHostObject>::default();
    env.objc.alloc_object(this, host_object, &mut env.mem)
}

- (NSInteger)year {
    env.objc.borrow::<NSDateComponentsHostObject>(this).year
}
- (())setYear:(NSInteger)year {
    env.objc.borrow_mut::<NSDateComponentsHostObject>(this).year = year;
}

- (NSInteger)month {
    env.objc.borrow::<NSDateComponentsHostObject>(this).month
}
- (())setMonth:(NSInteger)month {
    env.objc.borrow_mut::<NSDateComponentsHostObject>(this).month = month;
}

- (NSInteger)day {
    env.objc.borrow::<NSDateComponentsHostObject>(this).day
}
- (())setDay:(NSInteger)day {
    env.objc.borrow_mut::<NSDateComponentsHostObject>(this).day = day;
}

- (NSInteger)hour {
    env.objc.borrow::<NSDateComponentsHostObject>(this).hour
}
- (())setHour:(NSInteger)hour {
    env.objc.borrow_mut::<NSDateComponentsHostObject>(this).hour = hour;
}

- (NSInteger)minute {
    env.objc.borrow::<NSDateComponentsHostObject>(this).minute
}
- (())setMinute:(NSInteger)minute {
    env.objc.borrow_mut::<NSDateComponentsHostObject>(this).minute = minute;
}

- (NSInteger)second {
    env.objc.borrow::<NSDateComponentsHostObject>(this).second
}
- (())setSecond:(NSInteger)second {
    env.objc.borrow_mut::<NSDateComponentsHostObject>(this).second = second;
}

@end

};
