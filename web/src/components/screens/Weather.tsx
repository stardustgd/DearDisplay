import { CurrentWeather, Geocoding, DailyTemp } from '@/types'
import Image from 'next/image'
import { formatDate, getWeatherIcon } from '@/lib'
import { getWeatherData } from '@/lib/weather'

type WeatherMainProps = {
  location: Geocoding
  data: CurrentWeather
}

type WeatherFooterProps = {
  data: DailyTemp[]
}

type WeatherCardProps = {
  data: DailyTemp
}

// Main content of the weather component
function WeatherMain({ location, data }: WeatherMainProps) {
  const condition = data.weather[0]

  return (
    <div className="flex flex-row">
      <div className="flex w-1/4 items-center">
        <Image src={getWeatherIcon(condition.icon)} alt={condition.description} width={128} height={128} />
      </div>
      <div className="w-1/2 flex flex-col items-center">
        <h1 className="text-6xl">{Math.round(data.main.temp)}°</h1>
        <h2 className="text-3xl">
          {location.name}, {location.state}
        </h2>
        <h3 className="text-xl">{condition.main}</h3>
      </div>
    </div>
  )
}

// Footer of the weather component, to show weather for the next 5 days
function WeatherFooter({ data }: WeatherFooterProps) {
  return (
    <div className="flex flex-row w-full">
      {data.map((day: DailyTemp, index) => (
        <WeatherCard data={day} key={index} />
      ))}
    </div>
  )
}

function WeatherCard({ data }: WeatherCardProps) {
  const { formattedDate, dayString } = formatDate(data.date)

  return (
    <div className="flex flex-col w-full">
      <div className="flex flex-row">
        <div className="flex w-1/4 items-center">
          <Image src={getWeatherIcon(data.icon)} alt={data.icon} width={128} height={128} />
        </div>
        <div className="w-1/2 flex flex-col items-center">
          <h1 className="text-lg font-bold">{dayString}</h1>
          <h2 className="text-md">{formattedDate}</h2>
        </div>
      </div>
      <div className="flex flex-row gap-2 w-full">
        <h1>
          <b>H:</b> {Math.round(data.max)}°
        </h1>
        <h1>
          <b>L:</b> {Math.round(data.min)}°
        </h1>
      </div>
    </div>
  )
}

export default async function Weather() {
  const { location, currentWeather, forecast } = await getWeatherData()

  return (
    <div className="flex flex-col w-full h-full gap-8 m-6">
      <WeatherMain location={location} data={currentWeather} />
      <WeatherFooter data={forecast} />
    </div>
  )
}
